// Real-browser UI QA for the Unicorn Overlord Europe launcher.
// Drives Microsoft Edge (headless, CDP over the built-in WebSocket) through the actual DOM:
// responsive screenshots, keyboard focus order, validation, settings persistence, launch/stop.
//
// Usage (launcher server must already be running on the URL):
//   node launcher/tests/ui_smoke.mjs <workspace-root> <url> <state-dir>
//
// No dependencies beyond Node 22+ (global WebSocket + fetch) and Edge/Chrome.

import { spawn } from 'node:child_process';
import { mkdirSync, writeFileSync, rmSync, existsSync, readdirSync, readFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import os from 'node:os';

const ROOT = resolve(process.argv[2] || process.cwd());
const BASE_URL = process.argv[3] || 'http://127.0.0.1:8765/';
const STATE_DIR = resolve(process.argv[4] || join(ROOT, 'logs', 'ui-qa-state'));
const OUT = join(ROOT, 'logs', 'ui-qa');
const REPORT = join(ROOT, 'logs', 'ui-qa.txt');
const DEBUG_PORT = 9333;
const EDGE_CANDIDATES = [
  join(process.env['ProgramFiles(x86)'] || 'C:\\Program Files (x86)', 'Microsoft', 'Edge', 'Application', 'msedge.exe'),
  join(process.env.ProgramFiles || 'C:\\Program Files', 'Microsoft', 'Edge', 'Application', 'msedge.exe'),
  join(process.env.LOCALAPPDATA || '', 'Microsoft', 'Edge', 'Application', 'msedge.exe'),
  join(process.env.ProgramFiles || 'C:\\Program Files', 'Google', 'Chrome', 'Application', 'chrome.exe'),
];
const EDGE = EDGE_CANDIDATES.find((p) => existsSync(p));

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const report = [];
let failures = 0;
function log(line = '') {
  report.push(line);
  console.log(line);
}
function check(name, ok, detail = '') {
  if (!ok) failures += 1;
  log(`${ok ? 'PASS' : 'FAIL'}  ${name}${detail ? ' — ' + detail : ''}`);
  return ok;
}

class CDP {
  constructor(url) {
    this.id = 0;
    this.pending = new Map();
    this.handlers = new Map();
    this.ws = new WebSocket(url);
    this.opened = new Promise((resolveOpen, rejectOpen) => {
      this.ws.addEventListener('open', resolveOpen);
      this.ws.addEventListener('error', (e) => rejectOpen(new Error('CDP websocket error: ' + (e.message || 'open failed'))));
    });
    this.ws.addEventListener('message', (event) => {
      const msg = JSON.parse(String(event.data));
      if (msg.id && this.pending.has(msg.id)) {
        const { resolve: res, reject: rej } = this.pending.get(msg.id);
        this.pending.delete(msg.id);
        if (msg.error) rej(new Error(`${msg.error.message} (${msg.error.code})`));
        else res(msg.result);
      } else if (msg.method && this.handlers.has(msg.method)) {
        for (const fn of this.handlers.get(msg.method)) fn(msg.params);
      }
    });
  }
  static async connect(url) {
    const client = new CDP(url);
    await client.opened;
    return client;
  }
  on(method, fn) {
    if (!this.handlers.has(method)) this.handlers.set(method, []);
    this.handlers.get(method).push(fn);
  }
  send(method, params = {}) {
    const id = ++this.id;
    return new Promise((resolveSend, rejectSend) => {
      this.pending.set(id, { resolve: resolveSend, reject: rejectSend });
      this.ws.send(JSON.stringify({ id, method, params }));
    });
  }
  close() {
    try { this.ws.close(); } catch (_) { /* ignore */ }
  }
}

async function waitForHttp(url, timeoutMs, label) {
  const started = Date.now();
  while (Date.now() - started < timeoutMs) {
    try {
      const res = await fetch(url);
      if (res.ok) return res;
    } catch (_) { /* retry */ }
    await sleep(200);
  }
  throw new Error(`timed out waiting for ${label || url}`);
}

function findEdgeProfile() {
  return join(os.tmpdir(), `uo-edge-qa-${Date.now()}`);
}

async function main() {
  mkdirSync(OUT, { recursive: true });
  log('Unicorn Overlord EU launcher — real-browser UI QA');
  log(`time: ${new Date().toISOString()}`);
  log(`root: ${ROOT}`);
  log(`url: ${BASE_URL}`);
  log(`state dir: ${STATE_DIR}`);
  log(`browser: ${EDGE || 'NOT FOUND'}`);
  if (!EDGE) throw new Error('Edge/Chrome not found');

  const profile = findEdgeProfile();
  const browser = spawn(EDGE, [
    '--headless=new',
    `--remote-debugging-port=${DEBUG_PORT}`,
    `--user-data-dir=${profile}`,
    '--no-first-run',
    '--no-default-browser-check',
    '--disable-extensions',
    '--disable-background-networking',
    '--force-device-scale-factor=1',
    '--window-size=1440,900',
    'about:blank',
  ], { stdio: 'ignore' });

  let cdp = null;
  const pageErrors = [];
  const pageConsoleErrors = [];
  const networkUrls = new Set();

  const evaluate = async (expression) => {
    const res = await cdp.send('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true });
    if (res.exceptionDetails) {
      const text = res.exceptionDetails.exception?.description || res.exceptionDetails.text || 'evaluate failed';
      throw new Error(`page evaluate failed: ${text}\nexpr: ${expression.slice(0, 200)}`);
    }
    return res.result.value;
  };

  const waitForPage = async (expression, timeoutMs = 20000, label = expression) => {
    const started = Date.now();
    while (Date.now() - started < timeoutMs) {
      try {
        if (await evaluate(`Boolean(${expression})`)) return true;
      } catch (_) { /* page still navigating */ }
      await sleep(150);
    }
    throw new Error(`timed out waiting for page condition: ${label}`);
  };

  const setViewport = async (width, height) => {
    await cdp.send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false });
    await sleep(250);
  };

  const screenshot = async (name, full = true) => {
    await evaluate('window.scrollTo(0, 0); true');
    await sleep(120);
    const opts = { format: 'png', fromSurface: true };
    if (full) {
      const metrics = await cdp.send('Page.getLayoutMetrics');
      const size = metrics.cssContentSize;
      opts.captureBeyondViewport = true;
      opts.clip = { x: 0, y: 0, width: Math.ceil(size.width), height: Math.ceil(size.height), scale: 1 };
    }
    const { data } = await cdp.send('Page.captureScreenshot', opts);
    const path = join(OUT, name);
    writeFileSync(path, Buffer.from(data, 'base64'));
    log(`  screenshot: ${path}`);
    return path;
  };

  const click = async (selector) => {
    const info = await evaluate(`(() => {
      const el = document.querySelector(${JSON.stringify(selector)});
      if (!el) return { error: 'not found' };
      el.scrollIntoView({ block: 'center', inline: 'center' });
      const r = el.getBoundingClientRect();
      const x = r.left + r.width / 2, y = r.top + r.height / 2;
      const hit = document.elementFromPoint(x, y);
      return { x, y, w: r.width, h: r.height, disabled: Boolean(el.disabled),
               hitSelf: hit === el || (hit && (el.contains(hit) || hit.contains(el))),
               hit: hit ? (hit.tagName + (hit.id ? '#' + hit.id : '')) : null };
    })()`);
    if (info.error) throw new Error(`click(${selector}): ${info.error}`);
    if (info.disabled) throw new Error(`click(${selector}): element is disabled`);
    if (!info.hitSelf) throw new Error(`click(${selector}): covered by ${info.hit}`);
    await cdp.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: info.x, y: info.y });
    await cdp.send('Input.dispatchMouseEvent', { type: 'mousePressed', x: info.x, y: info.y, button: 'left', buttons: 1, clickCount: 1 });
    await cdp.send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: info.x, y: info.y, button: 'left', buttons: 0, clickCount: 1 });
    await sleep(90);
    return info;
  };

  const typeInto = async (selector, text) => {
    const ok = await evaluate(`(() => { const el = document.querySelector(${JSON.stringify(selector)}); if (!el) return false; el.focus(); el.select(); return true; })()`);
    if (!ok) throw new Error(`typeInto(${selector}): not found`);
    if (text) await cdp.send('Input.insertText', { text });
    else await cdp.send('Input.dispatchKeyEvent', { type: 'keyDown', key: 'Delete', code: 'Delete', windowsVirtualKeyCode: 46 });
    await sleep(80);
  };

  const pressKey = async (key, code, vk, modifiers = 0) => {
    await cdp.send('Input.dispatchKeyEvent', { type: 'rawKeyDown', key, code, windowsVirtualKeyCode: vk, modifiers });
    await cdp.send('Input.dispatchKeyEvent', { type: 'keyUp', key, code, windowsVirtualKeyCode: vk, modifiers });
    await sleep(70);
  };
  const pressTab = () => pressKey('Tab', 'Tab', 9);

  try {
    await waitForHttp(`http://127.0.0.1:${DEBUG_PORT}/json/version`, 15000, 'Edge DevTools endpoint');
    const targets = await (await fetch(`http://127.0.0.1:${DEBUG_PORT}/json/list`)).json();
    const target = targets.find((t) => t.type === 'page');
    if (!target) throw new Error('no page target in Edge');
    cdp = await CDP.connect(target.webSocketDebuggerUrl);
    await cdp.send('Page.enable');
    await cdp.send('Runtime.enable');
    await cdp.send('Log.enable');
    await cdp.send('Network.enable');
    cdp.on('Runtime.exceptionThrown', (p) => pageErrors.push(p.exceptionDetails?.exception?.description || p.exceptionDetails?.text || 'exception'));
    cdp.on('Runtime.consoleAPICalled', (p) => {
      if (p.type === 'error') pageConsoleErrors.push((p.args || []).map((a) => a.value ?? a.description ?? '').join(' '));
    });
    cdp.on('Log.entryAdded', (p) => {
      if (p.entry && p.entry.level === 'error') pageConsoleErrors.push(`${p.entry.source}: ${p.entry.text}`);
    });
    cdp.on('Network.requestWillBeSent', (p) => { if (p.request?.url) networkUrls.add(p.request.url); });

    log('');
    log('== 1. Desktop load (1440x900) ==');
    await setViewport(1440, 900);
    await cdp.send('Page.navigate', { url: BASE_URL });
    await waitForPage(`document.readyState === 'complete'`, 15000, 'document complete');
    await waitForPage(`document.documentElement.dataset.ready === '1'`, 20000, 'launcher status rendered');
    await sleep(350);

    const initial = await evaluate(`(() => ({
      summary: document.getElementById('identity-summary').textContent.trim(),
      probe: document.getElementById('probe-pill').textContent.trim(),
      probeTitle: document.getElementById('probe-pill').title,
      state: document.getElementById('state-pill').textContent.trim(),
      badge: document.getElementById('build-badge').textContent.trim(),
      groups: document.querySelectorAll('#settings-groups .group').length,
      settings: document.querySelectorAll('#settings-groups [data-key]').length,
      unavailable: document.querySelectorAll('#unavailable-list li').length,
      kbRows: document.querySelectorAll('#keyboard-table tr').length,
      gpRows: document.querySelectorAll('#gamepad-table tr').length,
      launchDisabled: document.getElementById('btn-launch').disabled,
      stopDisabled: document.getElementById('btn-stop').disabled,
      overflow: document.documentElement.scrollWidth - window.innerWidth,
      config: document.getElementById('config-path').textContent.trim(),
      launchHint: document.getElementById('launch-hint').textContent.trim(),
      title: document.title,
    }))()`);
    log('  ' + JSON.stringify(initial));
    check('title is the launcher page', initial.title.includes('Unicorn Overlord'), initial.title);
    check('hero identity summary names Europe / CUSA35792', /CUSA35792/.test(initial.summary) && /Europe/i.test(initial.summary), initial.summary);
    check('probe pill identifies the verified native EU build', /native/i.test(initial.probe) && /verified/i.test(initial.probe) && /native EU build/i.test(initial.probeTitle), `${initial.probe} [${initial.probeTitle}]`);
    check('initial run state is Ready', initial.state === 'Ready', initial.state);
    check('build badge shows Verified build for the default dump', initial.badge === 'Verified build', initial.badge);
    check('4 settings groups and 17 persisted setting controls', initial.groups === 4 && initial.settings === 17, `${initial.groups}/${initial.settings}`);
    check('2 Europe build limits and control tables rendered', initial.unavailable === 2 && initial.kbRows === 13 && initial.gpRows === 6,
      `${initial.unavailable}/${initial.kbRows}/${initial.gpRows}`);
    check('launch hint names the native EU build under upstream/out with shadPS4 fallback in Settings',
      /native EU build/i.test(initial.launchHint) && /upstream\/out\//.test(initial.launchHint) && /shadPS4/i.test(initial.launchHint) && /Settings/i.test(initial.launchHint), initial.launchHint);
    check('launch enabled and stop disabled while idle', initial.launchDisabled === false && initial.stopDisabled === true,
      `launch.disabled=${initial.launchDisabled} stop.disabled=${initial.stopDisabled}`);
    check('config path is displayed', initial.config.length > 3, initial.config);
    check('no horizontal overflow at 1440', initial.overflow <= 0, `overshoot=${initial.overflow}`);
    await screenshot('01-desktop-1440x900-full.png', true);
    await screenshot('01-desktop-1440x900-viewport.png', false);

    log('');
    log('== 2. Self-contained assets + accessible names ==');
    const a11y = await evaluate(`(() => {
      const resources = performance.getEntriesByType('resource').map((e) => e.name);
      const items = [...document.querySelectorAll('button, input, select, a[href], [tabindex]')];
      const unnamed = [];
      for (const el of items) {
        if (el.closest('[hidden]')) continue;
        let name = (el.getAttribute('aria-label') || '').trim();
        if (!name && el.getAttribute('aria-labelledby')) {
          name = el.getAttribute('aria-labelledby').split(/\\s+/).map((id) => (document.getElementById(id)?.textContent || '').trim()).join(' ');
        }
        if (!name && el.id) { const lab = document.querySelector('label[for="' + el.id + '"]'); if (lab) name = lab.textContent.trim(); }
        if (!name && ['BUTTON', 'A'].includes(el.tagName)) name = el.textContent.trim();
        if (!name) unnamed.push(el.tagName + (el.id ? '#' + el.id : '') + (el.getAttribute('data-key') ? '[data-key=' + el.getAttribute('data-key') + ']' : ''));
      }
      return { resources, interactive: items.length, unnamed,
               lang: document.documentElement.lang, skip: Boolean(document.querySelector('.skip-link')),
               h1: document.querySelectorAll('h1').length,
               imgs: [...document.images].map((i) => i.src) };
    })()`);
    log(`  interactive elements: ${a11y.interactive}; resources: ${JSON.stringify(a11y.resources)}`);
    const remoteResources = a11y.resources.filter((u) => !u.startsWith(new URL(BASE_URL).origin));
    check('all page resources come from the local launcher origin (no CDN/fonts)', remoteResources.length === 0, remoteResources.join(', '));
    check('every interactive element has an accessible name', a11y.unnamed.length === 0, a11y.unnamed.join(', '));
    check('document language, single h1, skip link present', a11y.lang === 'en' && a11y.h1 === 1 && a11y.skip, `${a11y.lang}/${a11y.h1}/${a11y.skip}`);
    check('no external images (self-contained crest/ornament)', a11y.imgs.length === 0, a11y.imgs.join(', '));

    log('');
    log('== 3. Keyboard focus traversal ==');
    await evaluate('window.scrollTo(0, 0); document.activeElement && document.activeElement.blur(); true');
    const tabStops = [];
    for (let i = 0; i < 9; i += 1) {
      await pressTab();
      const stop = await evaluate(`(() => {
        const el = document.activeElement;
        if (!el || el === document.body) return null;
        const cs = getComputedStyle(el);
        return { tag: el.tagName, id: el.id, cls: el.className, text: (el.textContent || el.getAttribute('aria-label') || '').trim().slice(0, 40),
                 outlineStyle: cs.outlineStyle, outlineWidth: cs.outlineWidth };
      })()`);
      tabStops.push(stop);
    }
    log('  tab order: ' + tabStops.map((s) => s ? `${s.tag}${s.id ? '#' + s.id : s.cls ? '.' + String(s.cls).split(' ')[0] : ''}` : 'BODY').join(' -> '));
    const visibleRing = tabStops.filter((s) => s && s.outlineStyle !== 'none' && parseFloat(s.outlineWidth) >= 2).length;
    check('Tab reaches the skip link first', tabStops[0] && String(tabStops[0].cls).includes('skip-link'), tabStops[0] ? tabStops[0].cls : 'none');
    check('Tab visits the folder field and the main action buttons', tabStops.slice(1, 7).some((s) => s && s.id === 'game-dir') &&
      tabStops.slice(1, 7).some((s) => s && s.id === 'btn-launch') && tabStops.slice(1, 7).some((s) => s && s.id === 'btn-save-settings'),
      tabStops.map((s) => s && s.id).join(','));
    check('keyboard focus shows a visible outline ring', visibleRing >= 6, `${visibleRing}/9 stops with >=2px outline`);
    check('disabled Stop button is skipped by Tab', !tabStops.some((s) => s && s.id === 'btn-stop'), 'btn-stop not focused');

    log('');
    log('== 4. Responsive layouts ==');
    for (const [name, w, h] of [['02-tablet-1024x768', 1024, 768], ['03-mobile-390x844', 390, 844]]) {
      await setViewport(w, h);
      const m = await evaluate(`(() => {
        const els = [...document.querySelectorAll('main *')].filter((e) => e.getClientRects().length);
        let worstRight = 0, worstEl = '';
        for (const e of els) { const r = e.getBoundingClientRect(); if (r.right > worstRight) { worstRight = r.right; worstEl = e.tagName + (e.id ? '#' + e.id : ''); } }
        const cards = [...document.querySelectorAll('main > .card')].map((c) => Math.round(c.getBoundingClientRect().width));
        const cols = getComputedStyle(document.getElementById('game-card')).gridColumnEnd;
        const settingsCols = getComputedStyle(document.getElementById('settings-groups')).gridTemplateColumns.split(' ').length;
        return { scrollWidth: document.documentElement.scrollWidth, innerWidth: window.innerWidth,
                 docOverflow: document.documentElement.scrollWidth - window.innerWidth,
                 worstRight: Math.round(worstRight), worstEl, cards, settingsCols };
      })()`);
      log(`  ${name}: ${JSON.stringify(m)}`);
      check(`${w}px layout has no horizontal overflow`, m.docOverflow <= 0 && m.worstRight <= w + 1, `docOverflow=${m.docOverflow} worstRight=${m.worstRight} (${m.worstEl})`);
      check(`${w}px cards fit inside the viewport`, m.cards.every((c) => c <= w), m.cards.join(','));
      if (w === 390) check('settings collapse to one column on mobile', m.settingsCols === 1, `columns=${m.settingsCols}`);
      await screenshot(`${name}-full.png`, true);
      await screenshot(`${name}-viewport.png`, false);
    }
    await setViewport(1440, 900);
    await sleep(300);

    log('');
    log('== 5. Folder validation + Use this folder through the UI ==');
    const invalidDir = join(ROOT, 'no-such-game-folder');
    await typeInto('#game-dir', invalidDir);
    let launchDisabled = await evaluate(`document.getElementById('btn-launch').disabled`);
    check('editing the path to a different folder disables Launch until saved', launchDisabled === true, `disabled=${launchDisabled}`);
    await click('#btn-validate');
    await waitForPage(`document.getElementById('launch-message').textContent.includes('cannot be used') || document.getElementById('launch-message').textContent.includes('Folder not found')`, 8000, 'invalid folder validation message');
    const invalidState = await evaluate(`(() => ({
      message: document.getElementById('launch-message').textContent.trim(),
      lines: [...document.querySelectorAll('#identity-lines li')].map((li) => li.textContent.trim()),
      badge: document.getElementById('build-badge').textContent.trim(),
      launchDisabled: document.getElementById('btn-launch').disabled,
      btnText: document.getElementById('btn-validate').textContent.trim(),
    }))()`);
    log('  invalid: ' + JSON.stringify(invalidState));
    check('invalid folder shows an error line and keeps Launch disabled', invalidState.lines.some((l) => /not found/i.test(l)) && invalidState.launchDisabled === true && invalidState.btnText === 'Validate folder',
      invalidState.message.slice(0, 120));
    check('badge changes to Not validated for the bad folder', invalidState.badge === 'Not validated', invalidState.badge);
    await screenshot('04-desktop-invalid-folder-full.png', true);

    await click('#btn-save-path');
    await waitForPage(`document.getElementById('launch-message').textContent.includes('not the listed Europe build')`, 8000, 'invalid save message');
    const savedInvalid = await (await fetch(new URL('/api/status', BASE_URL))).json();
    check('Use this folder persists the folder and refuses to enable Launch when invalid',
      savedInvalid.game_dir.toLowerCase().endsWith('no-such-game-folder') && savedInvalid.identity.ok === false &&
      (await evaluate(`document.getElementById('btn-launch').disabled`)) === true, `game_dir=${savedInvalid.game_dir}`);

    const validDir = join(ROOT, 'dump', 'CUSA35792-base');
    await typeInto('#game-dir', validDir);
    await click('#btn-validate');
    await waitForPage(`document.getElementById('launch-message').textContent.includes('matches the listed Europe build')`, 8000, 'valid folder validation message');
    const validState = await evaluate(`(() => ({
      message: document.getElementById('launch-message').textContent.trim(),
      lines: [...document.querySelectorAll('#identity-lines li')].map((li) => li.textContent.trim()),
      badge: document.getElementById('build-badge').textContent.trim(),
      launchDisabled: document.getElementById('btn-launch').disabled,
      meta: [...document.querySelectorAll('#identity-meta div')].map((d) => d.querySelector('dt').textContent + '=' + d.querySelector('dd').textContent),
    }))()`);
    log('  valid: ' + JSON.stringify(validState));
    check('valid CUSA35792 folder shows verified identity + SHA-256 meta', /CUSA35792/.test(validState.meta.join(' ')) &&
      validState.meta.some((m) => /Eboot SHA-256=ddb09689/i.test(m)) && validState.lines.length > 0, validState.meta.join(' | ').slice(0, 180));
    await screenshot('05-desktop-validated-folder-full.png', true);

    await click('#btn-save-path');
    await waitForPage(`document.getElementById('launch-message').textContent.includes('saved and validated')`, 8000, 'valid save message');
    const savedValid = await (await fetch(new URL('/api/status', BASE_URL))).json();
    const stateJson = JSON.parse(readFileSync(join(STATE_DIR, 'state.json'), 'utf8'));
    const launchEnabled = await evaluate(`document.getElementById('btn-launch').disabled === false`);
    check('Use this folder saves valid dump to state.json and enables Launch', savedValid.identity.ok === true && launchEnabled &&
      pathEquals(stateJson.game_dir, validDir), `state.json game_dir=${stateJson.game_dir}`);
    await screenshot('06-desktop-folder-saved-full.png', true);

    log('');
    log('== 6. Settings persistence through the UI ==');
    const before = await (await fetch(new URL('/api/status', BASE_URL))).json();
    check('default vsync is on before edits', before.settings.vsync === '1', before.settings.vsync);
    await click('#set-vsync');
    const dirty = await evaluate(`(() => ({ checked: document.getElementById('set-vsync').checked,
      msg: document.getElementById('settings-message').textContent.trim() }))()`);
    check('toggling VSync marks unsaved changes', dirty.checked === false && /Unsaved changes/i.test(dirty.msg), JSON.stringify(dirty));
    await evaluate(`(() => { const s = document.getElementById('set-fps_limit'); s.value = '30'; s.dispatchEvent(new Event('change', { bubbles: true })); return s.value; })()`);
    await evaluate(`(() => { const r = document.querySelector('input[type=range][aria-label="RCAS strength slider"]'); r.focus(); return true; })()`);
    for (let i = 0; i < 5; i += 1) await pressKey('ArrowLeft', 'ArrowLeft', 37);
    const rangeState = await evaluate(`(() => ({ slider: document.querySelector('input[type=range][aria-label="RCAS strength slider"]').value,
      number: document.getElementById('set-rcas_strength').value,
      readout: document.querySelector('#set-rcas_strength').parentElement.querySelector('.range-value').textContent }))()`);
    check('keyboard arrows on RCAS slider sync the number field and readout', rangeState.slider === '70' && rangeState.number === '70' && rangeState.readout === '70%', JSON.stringify(rangeState));
    check('polling does not overwrite unsaved setting edits', (await (await fetch(new URL('/api/status', BASE_URL))).json()).settings.vsync === '1');
    await click('#btn-save-settings');
    await waitForPage(`document.getElementById('settings-message').textContent.includes('Saved to vw.ini')`, 8000, 'settings saved message');
    const afterSave = await (await fetch(new URL('/api/status', BASE_URL))).json();
    const iniText = readFileSync(join(STATE_DIR, 'vw.ini'), 'utf8');
    check('Save settings persists vsync=0, fps_limit=30, rcas_strength=70 to vw.ini',
      afterSave.settings.vsync === '0' && afterSave.settings.fps_limit === '30' && afterSave.settings.rcas_strength === '70' &&
      /vsync=0/.test(iniText) && /fps_limit=30/.test(iniText) && /rcas_strength=70/.test(iniText),
      Object.entries(afterSave.settings).map(([k, v]) => `${k}=${v}`).join(' '));
    await screenshot('07-desktop-settings-saved-full.png', true);

    await click('#btn-reset');
    await waitForPage(`document.getElementById('settings-message').textContent.includes('reset to defaults')`, 8000, 'settings reset message');
    const afterReset = await (await fetch(new URL('/api/status', BASE_URL))).json();
    const resetUi = await evaluate(`(() => ({ vsync: document.getElementById('set-vsync').checked,
      fps: document.getElementById('set-fps_limit').value, rcas: document.getElementById('set-rcas_strength').value }))()`);
    check('Reset to defaults restores and saves vsync=1, fps_limit=0, rcas_strength=75 and updates the UI',
      afterReset.settings.vsync === '1' && afterReset.settings.fps_limit === '0' && afterReset.settings.rcas_strength === '75' &&
      resetUi.vsync === true && resetUi.fps === '0' && resetUi.rcas === '75', JSON.stringify(resetUi));
    await screenshot('08-desktop-settings-reset-full.png', true);

    log('');
    log('== 7. Launch, live log and Stop through the UI ==');
    await click('#btn-launch');
    await waitForPage(`document.getElementById('state-pill').classList.contains('running')`, 25000, 'running state pill');
    await waitForPage(`document.getElementById('run-status').textContent.includes('Running')`, 10000, 'running status text');
    await waitForPage(`document.getElementById('log-tail').textContent.length > 0`, 25000, 'first log lines');
    log('  launch log streaming; waiting 14s for startup to progress…');
    await sleep(14000);
    const running = await evaluate(`(() => ({
      statePill: document.getElementById('state-pill').textContent.trim(),
      runStatus: document.getElementById('run-status').textContent.trim(),
      launchMsg: document.getElementById('launch-message').textContent.trim(),
      launchDisabled: document.getElementById('btn-launch').disabled,
      stopDisabled: document.getElementById('btn-stop').disabled,
      logSource: document.getElementById('log-source').textContent.trim(),
      logChars: document.getElementById('log-tail').textContent.length,
      logLines: document.getElementById('log-tail').textContent.split('\\n').length,
      logTail: document.getElementById('log-tail').textContent.split('\\n').slice(-4).join(' | '),
    }))()`);
    log('  running: ' + JSON.stringify(running));
    check('Launch starts the game: state pill/run status update, Launch disabled, Stop enabled',
      running.statePill.startsWith('Running · PID') && /Running · PID .* · \d/s.test(running.runStatus) &&
      running.launchDisabled === true && running.stopDisabled === false, `${running.statePill}; ${running.runStatus}`);
    check('launcher message reports the started PID and log path', /Started PID \d+/.test(running.launchMsg) && /\.log/i.test(running.launchMsg), running.launchMsg);
    check('live log is streamed into the newest run log panel', running.logChars > 200 && /lines$/.test(running.logSource) && /launch-|last_run\.log/.test(running.logSource),
      `${running.logSource}; ${running.logChars} chars / ${running.logLines} lines`);
    await screenshot('09-desktop-running-full.png', true);

    const logDir = join(STATE_DIR, 'logs');
    const launchLogs = existsSync(logDir) ? readdirSync(logDir).filter((f) => f.startsWith('launch-')).map((f) => join(logDir, f)) : [];
    let fullLog = '';
    if (launchLogs.length) {
      launchLogs.sort();
      fullLog = readFileSync(launchLogs[launchLogs.length - 1], 'utf8');
    }
    const markerNative = /Renderer: native\b/i.test(fullLog) || /upstream[\\/]+out[\\/]+vwport\.exe/i.test(fullLog);
    const markerHle = /160 HLE symbols/.test(fullLog);
    const markerOptions = /Options: 11 PC rows added/.test(fullLog);
    const markerExit = /Exit Game: added/.test(fullLog);
    const markerSettings = /Settings: .*vw\.ini/.test(fullLog);
    log(`  launch log: ${launchLogs.length} file(s), ${fullLog.length} chars; native=${markerNative} hle160=${markerHle} options=${markerOptions} exit=${markerExit} settings=${markerSettings}`);
    check('launch log shows the verified native EU build (upstream/out/vwport.exe) was the renderer', markerNative, launchLogs.join(', '));
    check('launch log shows the native runtime initialized (160 HLE symbols, 11 PC Options rows, Exit Game, vw.ini loaded)',
      markerHle && markerOptions && markerExit && markerSettings,
      `hle160=${markerHle} options=${markerOptions} exit=${markerExit} settings=${markerSettings}`);

    await click('#btn-stop');
    await waitForPage(`!document.getElementById('state-pill').classList.contains('running')`, 30000, 'stopped state pill');
    await waitForPage(`document.getElementById('run-status').textContent.includes('exit code') || document.getElementById('run-status').textContent.includes('Not running')`, 10000, 'stopped status text');
    const stopped = await evaluate(`(() => ({
      statePill: document.getElementById('state-pill').textContent.trim(),
      runStatus: document.getElementById('run-status').textContent.trim(),
      launchMsg: document.getElementById('launch-message').textContent.trim(),
      launchDisabled: document.getElementById('btn-launch').disabled,
      stopDisabled: document.getElementById('btn-stop').disabled,
    }))()`);
    log('  stopped: ' + JSON.stringify(stopped));
    const apiAfterStop = await (await fetch(new URL('/api/status', BASE_URL))).json();
    check('Stop ends the run: status shows stopped, Launch re-enabled, Stop disabled',
      stopped.launchDisabled === false && stopped.stopDisabled === true && apiAfterStop.running === false && apiAfterStop.exit_code != null,
      `${stopped.statePill}; ${stopped.runStatus}; api exit=${apiAfterStop.exit_code}`);
    check('Stop message names the stopped PID', /Game stopped \(PID \d+\)/.test(stopped.launchMsg), stopped.launchMsg);
    await screenshot('10-desktop-stopped-full.png', true);

    log('');
    log('== 8. Error hygiene ==');
    check('no uncaught page exceptions', pageErrors.length === 0, pageErrors.join(' | '));
    check('no console errors', pageConsoleErrors.length === 0, pageConsoleErrors.join(' | '));
    const remoteNet = [...networkUrls].filter((u) => !u.startsWith(new URL(BASE_URL).origin));
    check('browser made no requests outside the local launcher origin', remoteNet.length === 0, remoteNet.join(', '));
  } catch (err) {
    failures += 1;
    log(`FATAL  ${err && err.stack ? err.stack : err}`);
  } finally {
    try { if (cdp) { await Promise.race([cdp.send('Browser.close'), sleep(1000)]); cdp.close(); } } catch (_) { /* ignore */ }
    try { browser.kill(); } catch (_) { /* ignore */ }
    await sleep(500);
    try { rmSync(profile, { recursive: true, force: true }); } catch (_) { /* ignore */ }
    log('');
    log(`UI QA result: ${failures === 0 ? 'ALL CHECKS PASSED' : failures + ' FAILURE(S)'}`);
    log(`finished: ${new Date().toISOString()}`);
    writeFileSync(REPORT, report.join('\n') + '\n', 'utf8');
    process.exit(failures === 0 ? 0 : 1);
  }
}

function pathEquals(a, b) {
  const norm = (v) => String(v || '').trim().replace(/[\\/]+$/, '').replace(/\//g, '\\').toLowerCase();
  return norm(a) === norm(b);
}

main().catch((err) => {
  console.error(err);
  writeFileSync(REPORT, report.join('\n') + `\nFATAL ${err && err.stack ? err.stack : err}\n`, 'utf8');
  process.exit(1);
});
