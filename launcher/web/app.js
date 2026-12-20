'use strict';

/* Unicorn Overlord — Europe launcher front end.
   Every control here maps to a real launcher endpoint backed by persisted state:
     Validate folder      POST /api/validate      (read-only check against upstream/scripts/game_profiles.py)
     Use this folder      POST /api/game-path     (stores state.json + validates)
     Save / Reset settings POST /api/settings, /api/reset-settings (writes vw.ini)
     Launch / Stop game   POST /api/launch, /api/stop (upstream/run.py -> verified native EU build upstream/out/vwport.exe; fixed shadPS4-edition fallback)
   Polling reads /api/status (identity, probe, run state, settings, controls, log tail). */

const GROUPS = [
  ['display', 'Display'],
  ['upscaling', 'Upscaling'],
  ['controls', 'Controls'],
  ['advanced', 'Advanced'],
];

const $ = (id) => document.getElementById(id);

let settingsRendered = false;
let settingsDirty = false;
let tablesRendered = false;
let infoRendered = false;
let savedGameDir = '';
let savedIdentityOk = false;
let typedMatchesSaved = false;
let pathDirty = false;
let validateBusy = false;
let pollTimer = null;
let lastLogText = null;

function el(tag, attrs = {}, ...children) {
  const node = document.createElement(tag);
  for (const [key, value] of Object.entries(attrs)) {
    if (key === 'class') node.className = value;
    else if (key === 'text') node.textContent = value;
    else if (key.startsWith('on')) node.addEventListener(key.slice(2), value);
    else node.setAttribute(key, value);
  }
  for (const child of children) {
    if (child == null) continue;
    node.append(child instanceof Node ? child : document.createTextNode(String(child)));
  }
  return node;
}

async function api(path, body) {
  const opts = body === undefined
    ? { method: 'GET' }
    : { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) };
  try {
    const res = await fetch(path, opts);
    let data = null;
    try { data = await res.json(); } catch (_) { /* non-JSON */ }
    return { status: res.status, data, error: null };
  } catch (err) {
    return { status: 0, data: null, error: err && err.message ? err.message : String(err) };
  }
}

function setMessage(id, text, cls) {
  const node = $(id);
  node.textContent = text || '';
  node.className = 'hint' + (cls ? ' ' + cls : '');
}

function normalizePath(value) {
  return String(value || '').trim().replace(/^"|"$/g, '').replace(/[\\/]+$/, '').toLowerCase();
}

function typedMatches(current) {
  return normalizePath(current) === normalizePath(savedGameDir) && savedGameDir !== '';
}

/* ---- identity ---------------------------------------------------------------------------- */
function renderIdentity(identity) {
  const lines = $('identity-lines');
  lines.replaceChildren();
  for (const line of identity.lines || []) {
    lines.append(el('li', { text: line, class: identity.ok ? 'ok' : 'err' }));
  }

  const meta = $('identity-meta');
  meta.replaceChildren();
  const rows = [
    ['Title ID', identity.title_id, false],
    ['Region', identity.region, false],
    ['App version', identity.app_ver, false],
    ['Content ID', identity.content_id, false],
    ['SFO version', identity.sfo_version, false],
    ['Eboot SHA-256', identity.eboot_sha256, true],
  ];
  for (const [label, value, mono] of rows) {
    if (!value) continue;
    meta.append(el('div', {}, el('dt', { text: label }), el('dd', { text: value, class: mono ? 'sha' : '' })));
  }

  const summary = $('identity-summary');
  if (identity.ok) {
    summary.textContent = identity.summary || 'Unicorn Overlord · Europe · CUSA35792';
  } else if (identity.title_id) {
    summary.textContent = `Detected ${identity.title_id} — not the listed Europe v01.05 build`;
  } else {
    summary.textContent = 'Europe · CUSA35792 — choose and validate the extracted game folder';
  }

  const badge = $('build-badge');
  if (identity.ok) {
    badge.textContent = 'Verified build';
    badge.className = 'badge ok';
  } else if (identity.title_id) {
    badge.textContent = 'Unsupported build';
    badge.className = 'badge err';
  } else {
    badge.textContent = 'Not validated';
    badge.className = 'badge';
  }
}

/* ---- settings ---------------------------------------------------------------------------- */
function markSettingsDirty() {
  settingsDirty = true;
  setMessage('settings-message', 'Unsaved changes — click Save settings to write them to vw.ini.', '');
}

function renderSchema(schema, settings) {
  window.__schema = schema || window.__schema || [];
  const root = $('settings-groups');
  root.replaceChildren();
  for (const [groupKey, groupLabel] of GROUPS) {
    const items = (schema || []).filter((item) => item.group === groupKey);
    if (!items.length) continue;
    const box = el('div', { class: 'group', role: 'group', 'aria-label': groupLabel },
      el('p', { class: 'group-title', text: groupLabel }));
    for (const item of items) {
      const value = settings[item.key];
      const tag = item.live
        ? el('span', { class: 'badge-tag live', text: 'live' })
        : el('span', { class: 'badge-tag', text: 'restart' });
      const label = el('div', {},
        el('div', { class: 'setting-label' }, el('span', { text: item.label }), tag),
        el('div', { class: 'setting-help', text: item.help || '' }));
      let control;
      if (item.kind === 'bool') {
        const input = el('input', {
          type: 'checkbox', id: `set-${item.key}`, 'data-key': item.key,
          'aria-label': item.label,
          onchange: markSettingsDirty,
        });
        input.checked = value === '1';
        control = el('div', { class: 'setting-control' }, input);
      } else if (item.kind === 'choice') {
        const select = el('select', {
          id: `set-${item.key}`, 'data-key': item.key,
          'aria-label': item.label,
          onchange: markSettingsDirty,
        });
        for (const [optValue, optLabel] of item.options) {
          const option = el('option', { value: optValue, text: optLabel });
          if (String(optValue) === String(value)) option.selected = true;
          select.append(option);
        }
        control = el('div', { class: 'setting-control' }, select);
      } else if (item.kind === 'range') {
        const step = item.step || 1;
        const number = el('input', {
          type: 'number', min: item.min, max: item.max, step,
          id: `set-${item.key}`, 'data-key': item.key,
          'aria-label': `${item.label} value`,
          oninput: markSettingsDirty,
        });
        number.value = value;
        const slider = el('input', {
          type: 'range', min: item.min, max: item.max, step,
          'aria-label': `${item.label} slider`,
          oninput: markSettingsDirty,
        });
        slider.value = value;
        const readout = el('span', { class: 'range-value', text: `${value}${item.unit || ''}`, 'aria-hidden': 'true' });
        slider.addEventListener('input', () => {
          number.value = slider.value;
          readout.textContent = `${slider.value}${item.unit || ''}`;
        });
        number.addEventListener('input', () => {
          slider.value = number.value;
          readout.textContent = `${number.value}${item.unit || ''}`;
        });
        control = el('div', { class: 'setting-control' }, slider, number, readout);
      } else {
        control = el('div', { class: 'setting-control' }, String(value ?? ''));
      }
      box.append(el('div', { class: 'setting' }, label, control));
    }
    root.append(box);
  }
}

function collectSettings() {
  const out = {};
  for (const input of $('settings-groups').querySelectorAll('[data-key]')) {
    const key = input.getAttribute('data-key');
    if (input.type === 'checkbox') out[key] = input.checked ? '1' : '0';
    else out[key] = input.value;
  }
  return out;
}

/* ---- controls + unavailable lists ---------------------------------------------------------- */
function renderReferenceTables(status) {
  const kb = $('keyboard-table');
  kb.replaceChildren();
  for (const [action, keys] of status.keyboard_defaults || []) {
    kb.append(el('tr', {}, el('td', { text: action }), el('td', { text: keys })));
  }
  const gp = $('gamepad-table');
  gp.replaceChildren();
  for (const [action, keys] of status.gamepad_defaults || []) {
    gp.append(el('tr', {}, el('td', { text: action }), el('td', { text: keys })));
  }
}

function renderUnavailable(status) {
  const list = $('unavailable-list');
  list.replaceChildren();
  for (const item of status.unavailable || []) {
    list.append(el('li', {}, el('strong', { text: item.label + ' — ' }), item.detail));
  }
  $('fsr-note').textContent = status.fsr_note || '';
}

/* ---- log --------------------------------------------------------------------------------- */
function renderLog(log) {
  const source = log && log.source ? log.source : '';
  const lines = (log && log.lines) || [];
  $('log-source').textContent = source ? `${source} · ${lines.length} lines` : 'No run log yet';
  $('log-source').title = source || '';
  const pre = $('log-tail');
  const text = lines.join('\n');
  if (text === lastLogText) return;
  const first = lastLogText === null;
  const nearBottom = pre.scrollHeight - pre.scrollTop - pre.clientHeight < 48;
  lastLogText = text;
  pre.textContent = text;
  if (text && (nearBottom || first)) pre.scrollTop = pre.scrollHeight;
}

/* ---- launch button ----------------------------------------------------------------------- */
function updateLaunchButton(running) {
  const identityOkForUi = typedMatchesSaved && savedIdentityOk;
  const btn = $('btn-launch');
  btn.disabled = !!running || !identityOkForUi;
  btn.title = identityOkForUi ? '' : 'Click “Use this folder” on a validated CUSA35792 folder first.';
}

/* ---- status ------------------------------------------------------------------------------ */
function renderStatus(status) {
  savedGameDir = status.game_dir || '';
  savedIdentityOk = !!(status.identity && status.identity.ok);
  const input = $('game-dir');
  if (!pathDirty) {
    if (document.activeElement !== input) input.value = savedGameDir;
    typedMatchesSaved = typedMatches(input.value);
    renderIdentity(status.identity || { lines: [] });
  } else {
    typedMatchesSaved = typedMatches(input.value);
  }

  const probe = status.probe || {};
  const pill = $('probe-pill');
  if (probe.found) {
    const label = probe.label || 'native EU build';
    if (/native/i.test(label) && /verified/i.test(label)) pill.textContent = 'native · EU hooks verified';
    else if (/white-dome fix/i.test(label)) pill.textContent = 'shadPS4 · white-dome fix';
    else if (/packaged/i.test(label)) pill.textContent = 'shadPS4 · packaged';
    else pill.textContent = /native/i.test(label) ? 'native EU build' : 'shadPS4 edition';
    pill.title = label;
  } else {
    const label = probe.label || '';
    pill.textContent = /native/i.test(label) ? 'native executable missing' : 'shadPS4 executable missing';
    pill.title = labelToText(label);
  }
  $('probe-line').textContent = probe.found
    ? `Launches ${probe.path} — ${probe.label}`
    : (probe.label || '');

  const statePill = $('state-pill');
  statePill.classList.remove('running', 'stopped');
  if (status.running) {
    statePill.textContent = `Running · PID ${status.pid}`;
    statePill.classList.add('running');
  } else if (status.exit_code != null) {
    statePill.textContent = `Stopped · exit ${status.exit_code}`;
    statePill.classList.add('stopped');
  } else {
    statePill.textContent = 'Ready';
  }

  const runStatus = $('run-status');
  runStatus.classList.remove('running', 'stopped');
  if (status.running) {
    runStatus.textContent = `Running · PID ${status.pid} · ${status.elapsed}s`;
    runStatus.classList.add('running');
  } else if (status.exit_code != null) {
    runStatus.textContent = `Last exit code ${status.exit_code}`;
    runStatus.classList.add('stopped');
  } else {
    runStatus.textContent = 'Not running';
  }

  $('btn-stop').disabled = !status.running;
  updateLaunchButton(status.running);
  $('config-path').textContent = status.config_path || 'vw.ini';

  if (!settingsRendered) {
    renderSchema(status.schema || [], status.settings || {});
    settingsRendered = true;
  }
  if (!tablesRendered) {
    renderReferenceTables(status);
    tablesRendered = true;
  }
  if (!infoRendered) {
    renderUnavailable(status);
    infoRendered = true;
  }
  renderLog(status.logs || {});
}

function labelToText(label) {
  return label || 'native EU build executable not found';
}

async function refresh() {
  const { data, error } = await api('/api/status');
  if (data) {
    renderStatus(data);
    document.documentElement.dataset.ready = '1';
    return !!data.running;
  }
  const pill = $('state-pill');
  pill.textContent = error ? 'Launcher offline' : 'No response';
  pill.classList.remove('running', 'stopped');
  return false;
}

function schedulePoll(running) {
  if (pollTimer) clearTimeout(pollTimer);
  pollTimer = setTimeout(async () => {
    const nowRunning = await refresh();
    schedulePoll(nowRunning);
  }, running ? 1200 : 4000);
}

/* ---- actions ----------------------------------------------------------------------------- */
function wire() {
  $('game-dir').addEventListener('input', () => {
    pathDirty = true;
    typedMatchesSaved = typedMatches($('game-dir').value);
    if (!typedMatchesSaved) {
      const badge = $('build-badge');
      badge.textContent = 'Not validated';
      badge.className = 'badge';
    }
    updateLaunchButton($('state-pill').classList.contains('running'));
  });
  $('game-dir').addEventListener('keydown', (event) => {
    if (event.key === 'Enter') {
      event.preventDefault();
      $('btn-validate').click();
    }
  });

  $('btn-validate').addEventListener('click', async () => {
    if (validateBusy) return;
    validateBusy = true;
    const btn = $('btn-validate');
    btn.disabled = true;
    const original = btn.textContent;
    btn.textContent = 'Checking…';
    setMessage('launch-message', 'Checking the folder against the listed Europe build…');
    const { data, error } = await api('/api/validate', { path: $('game-dir').value });
    btn.disabled = false;
    btn.textContent = original;
    validateBusy = false;
    if (!data) {
      setMessage('launch-message', 'Validation request failed: ' + (error || 'no response'), 'err');
      return;
    }
    renderIdentity(data.identity || { lines: [] });
    typedMatchesSaved = typedMatches($('game-dir').value);
    updateLaunchButton($('state-pill').classList.contains('running'));
    if (data.ok) {
      setMessage('launch-message',
        typedMatchesSaved
          ? 'Folder matches the listed Europe build (CUSA35792 v01.05).'
          : 'Folder matches the listed Europe build. Click “Use this folder” to save it for launching.',
        'ok');
    } else {
      setMessage('launch-message', 'This folder cannot be used: ' + ((data.identity && data.identity.lines) || []).join(' '), 'err');
    }
  });

  $('btn-save-path').addEventListener('click', async () => {
    setMessage('launch-message', 'Saving the game folder…');
    const { data, error } = await api('/api/game-path', { path: $('game-dir').value });
    if (data && data.status) {
      if (data.ok) pathDirty = false;
      savedGameDir = data.status.game_dir || '';
      savedIdentityOk = !!(data.identity && data.identity.ok);
      typedMatchesSaved = typedMatches($('game-dir').value);
      if (document.activeElement === $('game-dir')) $('game-dir').blur();
      renderStatus(data.status);
    }
    if (!data) {
      setMessage('launch-message', 'Could not save the folder: ' + (error || 'no response'), 'err');
    } else if (data.ok) {
      setMessage('launch-message', 'Game folder saved and validated. You can launch the game now.', 'ok');
    } else {
      setMessage('launch-message', 'Folder saved, but it is not the listed Europe build: ' +
        ((data.identity && data.identity.lines) || []).join(' '), 'err');
    }
  });

  $('btn-save-settings').addEventListener('click', async () => {
    const { data, error } = await api('/api/settings', { settings: collectSettings() });
    if (!data) {
      setMessage('settings-message', 'Could not save settings: ' + (error || 'no response'), 'err');
      return;
    }
    if (data.ok) {
      settingsDirty = false;
      renderSchema(window.__schema || [], data.settings);
      setMessage('settings-message', 'Saved to vw.ini. Live options apply on the next frame; restart options apply at next launch.', 'ok');
    } else {
      const details = Object.entries(data.errors || {}).map(([k, v]) => `${k}: ${v}`).join('; ');
      setMessage('settings-message', 'Could not save: ' + (details || 'unknown error'), 'err');
    }
  });

  $('btn-reset').addEventListener('click', async () => {
    const { data, error } = await api('/api/reset-settings', {});
    if (data && data.settings) {
      settingsDirty = false;
      renderSchema(window.__schema || [], data.settings);
      setMessage('settings-message', 'Settings reset to defaults and saved to vw.ini.', 'ok');
    } else {
      setMessage('settings-message', 'Could not reset settings: ' + (error || 'no response'), 'err');
    }
  });

  $('btn-launch').addEventListener('click', async () => {
    const btn = $('btn-launch');
    btn.disabled = true;
    setMessage('launch-message', 'Starting the game…');
    const { data, error } = await api('/api/launch', {});
    if (data && data.ok) {
      setMessage('launch-message', `Started PID ${data.pid}. Log: ${data.log}`, 'ok');
      const running = await refresh();
      schedulePoll(running || true);
    } else {
      setMessage('launch-message', 'Launch failed: ' + ((data && data.error) || error || 'no response'), 'err');
      const running = await refresh();
      updateLaunchButton(running);
    }
  });

  $('btn-stop').addEventListener('click', async () => {
    const btn = $('btn-stop');
    btn.disabled = true;
    setMessage('launch-message', 'Stopping the game…');
    const { data, error } = await api('/api/stop', {});
    if (data && data.ok) {
      setMessage('launch-message', `Game stopped (PID ${data.stopped}).`, 'ok');
    } else {
      setMessage('launch-message', 'Stop failed: ' + ((data && data.error) || error || 'no response'), 'err');
    }
    await refresh();
    schedulePoll(false);
  });
}

async function boot() {
  wire();
  const running = await refresh();
  schedulePoll(running);
}

boot();
