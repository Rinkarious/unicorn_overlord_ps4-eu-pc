// Backend state, EU validation, settings (vw.ini), renderer probes, launch/stop and logs.
use crate::extract;
use crate::json::{self, Json};
use crate::sha256::sha256_hex;
use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

pub const EU_TITLE_ID: &str = "CUSA35792";
pub const EU_EBOOT_SHA: &str = "ddb096891afa19a92f58b4ce4acb63cda7e6b7c71390a24ef214bb4cfbe2d02f";
pub const EU_EBOOT_BYTES: u64 = 23_387_464;

pub struct Setting {
    pub key: &'static str,
    pub group: &'static str,
    pub label: &'static str,
    pub kind: &'static str,
    pub default: &'static str,
    pub options: &'static [(&'static str, &'static str)],
    pub min: i32,
    pub max: i32,
    pub unit: &'static str,
    pub live: bool,
    pub help: &'static str,
}

pub fn schema() -> Vec<Setting> {
    vec![
        Setting { key: "display_mode", group: "display", label: "Display mode", kind: "choice", default: "windowed",
            options: &[("windowed", "Windowed"), ("borderless", "Borderless"), ("fullscreen", "Fullscreen")],
            min: 0, max: 0, unit: "", live: true, help: "Applies on the next frame." },
        Setting { key: "window_size", group: "display", label: "Window size (windowed)", kind: "choice", default: "auto",
            options: &[("auto", "Fit screen"), ("720p", "720p"), ("900p", "900p"), ("1080p", "1080p"), ("1440p", "1440p"), ("4K", "4K")],
            min: 0, max: 0, unit: "", live: true, help: "The window height in Windowed mode; Fit screen uses the largest window that fits." },
        Setting { key: "vsync", group: "display", label: "VSync", kind: "bool", default: "1", options: &[], min: 0, max: 0, unit: "", live: true,
            help: "On: present with the display refresh (FIFO)." },
        Setting { key: "fps_limit", group: "display", label: "FPS limit", kind: "choice", default: "0",
            options: &[("0", "Off (60)"), ("50", "50"), ("45", "45"), ("40", "40"), ("30", "30")],
            min: 0, max: 0, unit: "", live: true, help: "Fewer frames for less GPU work; the game keeps its normal speed." },
        Setting { key: "fsr1", group: "upscaling", label: "FSR 1 upscaling", kind: "bool", default: "0", options: &[], min: 0, max: 0, unit: "", live: true,
            help: "AMD FidelityFX Super Resolution 1: runs only when the window is larger than the game's rendered image." },
        Setting { key: "rcas", group: "upscaling", label: "RCAS sharpening", kind: "bool", default: "1", options: &[], min: 0, max: 0, unit: "", live: true,
            help: "FidelityFX RCAS sharpening (runs with FSR 1 when upscaling, alone at the same size)." },
        Setting { key: "rcas_strength", group: "upscaling", label: "RCAS strength", kind: "range", default: "75", options: &[], min: 0, max: 100, unit: "%", live: true,
            help: "0 is the sharpest, 100 the softest." },
        Setting { key: "anime4k", group: "upscaling", label: "Anime4K line-art upscaler", kind: "choice", default: "0",
            options: &[("0", "Off"), ("1", "Fast"), ("2", "Quality")], min: 0, max: 0, unit: "", live: true,
            help: "Redraws line art sharper before FSR 1; costs GPU time per frame." },
        Setting { key: "show_fps", group: "advanced", label: "FPS overlay", kind: "bool", default: "0", options: &[], min: 0, max: 0, unit: "", live: true,
            help: "Performance overlay on the game window." },
        Setting { key: "frames_queued", group: "advanced", label: "Frames queued ahead", kind: "choice", default: "1",
            options: &[("1", "1"), ("2", "2"), ("0", "Unbounded")], min: 0, max: 0, unit: "", live: false,
            help: "Frames the GPU command thread may queue ahead. Read at start." },
        Setting { key: "deferred_readback", group: "advanced", label: "Deferred image readback", kind: "bool", default: "1", options: &[], min: 0, max: 0, unit: "", live: false,
            help: "Reads guest image readbacks later instead of stalling. Read at start." },
        Setting { key: "stale_readback", group: "advanced", label: "Stale readback", kind: "bool", default: "1", options: &[], min: 0, max: 0, unit: "", live: false,
            help: "Readbacks may use the last completed copy. Read at start." },
        Setting { key: "stick_dead_zone", group: "controls", label: "Stick dead zone", kind: "range", default: "15", options: &[], min: 0, max: 40, unit: "%", live: true,
            help: "Ignores stick travel near the centre so resting sticks do not drift." },
        Setting { key: "renderer", group: "display", label: "Renderer", kind: "choice", default: "native",
            options: &[("native", "Native (EU hooks verified)"), ("shadps4", "shadPS4 fallback (white-dome fix)")],
            min: 0, max: 0, unit: "", live: false, help: "Native is the verified native EU build; shadPS4 fallback starts the fixed shadPS4-edition executable. Read at launch: restart to apply." },
        Setting { key: "render_resolution", group: "display", label: "Render resolution", kind: "choice", default: "720p",
            options: &[("native", "Native (1080p)"), ("720p", "720p"), ("900p", "900p"), ("1800p", "1800p"), ("4K", "4K")],
            min: 0, max: 0, unit: "", live: false, help: "Native renderer only: the size the game is drawn at (native is 1080p; higher supersamples). Read at launch." },
        Setting { key: "aspect_ratio", group: "display", label: "Aspect ratio", kind: "choice", default: "16:9",
            options: &[("16:9", "16:9"), ("21:9", "21:9 (ultrawide, experimental)"), ("32:9", "32:9 (super ultrawide, experimental)"), ("16:10", "16:10 (Steam Deck)")],
            min: 0, max: 0, unit: "", live: false, help: "Native renderer only: 21:9 and 32:9 are experimental ultrawide ratios; 16:10 is for Steam Deck / WUXGA. Read at launch." },
        Setting { key: "button_icons", group: "controls", label: "Button icons", kind: "choice", default: "",
            options: &[("", "Auto (last active device)"), ("playstation", "PlayStation"), ("xbox", "Xbox"), ("nintendo", "Nintendo")],
            min: 0, max: 0, unit: "", live: true, help: "Controller prompt icons in game. Auto follows the last active input device; keyboard/mouse shows the game's Xbox-letter fallback plus the in-game keyboard icon bar." },
        Setting { key: "keyboard_hud", group: "controls", label: "Keyboard icon bar", kind: "bool", default: "1", options: &[], min: 0, max: 0, unit: "", live: true,
            help: "In-game keycap prompt bar while keyboard/mouse is the active input, with icons for Confirm, Back, Options, Touchpad and map controls. F2 toggles it in game." },
    ]
}

pub fn find_setting(key: &str) -> Option<Setting> { schema().into_iter().find(|s| s.key == key) }

pub fn normalize(key: &str, value: &str) -> Result<String, String> {
    let s = find_setting(key).ok_or_else(|| format!("unknown setting '{}'", key))?;
    let v = value.trim();
    match s.kind {
        "bool" => match v { "1" | "on" | "true" | "True" => Ok("1".into()), "0" | "off" | "false" | "False" => Ok("0".into()), _ => Err(format!("{}: expected on or off", key)) },
        "choice" => {
            let mut ok = false;
            for (ov, _) in s.options { if *ov == v { ok = true; } }
            if !ok {
                let names: Vec<&str> = s.options.iter().map(|o| o.0).collect();
                return Err(format!("{}: expected one of {}", key, names.join(", ")));
            }
            Ok(v.to_string())
        }
        "range" => {
            let n: i32 = v.parse().map_err(|_| format!("{}: expected a whole number", key))?;
            if n < s.min || n > s.max { return Err(format!("{}: expected {} to {}", key, s.min, s.max)); }
            Ok(n.to_string())
        }
        _ => Err(format!("{}: unsupported setting kind", key)),
    }
}

pub fn default_settings() -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    for s in schema() { m.insert(s.key.to_string(), normalize(s.key, s.default).unwrap_or_default()); }
    m
}

pub fn read_ini(path: &Path) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    if let Ok(text) = fs::read_to_string(path) {
        for line in text.lines() {
            if let Some(eq) = line.find('=') {
                if !line.trim_start().starts_with('#') {
                    m.insert(line[..eq].trim().to_string(), line[eq+1..].trim().to_string());
                }
            }
        }
    }
    m
}

pub fn write_ini(path: &Path, updates: &BTreeMap<String, String>) -> std::io::Result<()> {
    if let Some(p) = path.parent() { fs::create_dir_all(p)?; }
    let mut lines: Vec<String> = match fs::read_to_string(path) {
        Ok(t) => t.lines().map(|l| l.to_string()).collect(),
        Err(_) => vec!["# vw.ini - Unicorn Overlord EU PC port (native runtime, shadPS4 fallback), managed by the EU launcher".into()],
    };
    let mut done: Vec<String> = Vec::new();
    let mut out: Vec<String> = Vec::new();
    for line in lines.drain(..) {
        let key = if !line.trim_start().starts_with('#') { line.find('=').map(|i| line[..i].trim().to_string()) } else { None };
        if let Some(k) = key {
            if let Some(v) = updates.get(&k) {
                if !done.contains(&k) { out.push(format!("{}={}", k, v)); done.push(k); }
                continue;
            }
        }
        out.push(line);
    }
    for (k, v) in updates { if !done.contains(k) { out.push(format!("{}={}", k, v)); } }
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, out.join("\n") + "\n")?;
    fs::rename(tmp, path)
}

pub fn current_settings(ini: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for s in schema() {
        let raw = ini.get(s.key).map(|x| x.as_str()).unwrap_or(s.default);
        let v = normalize(s.key, raw).unwrap_or_else(|_| normalize(s.key, s.default).unwrap_or_default());
        out.insert(s.key.to_string(), v);
    }
    out
}

pub fn apply_settings(path: &Path, updates: &BTreeMap<String, String>) -> Result<BTreeMap<String, String>, BTreeMap<String, String>> {
    if updates.is_empty() { let mut e = BTreeMap::new(); e.insert("settings".into(), "nothing to save".into()); return Err(e); }
    let mut norm = BTreeMap::new();
    let mut errors = BTreeMap::new();
    for (k, v) in updates {
        match normalize(k, v) { Ok(n) => { norm.insert(k.clone(), n); }, Err(e) => { errors.insert(k.clone(), e); } }
    }
    if !errors.is_empty() { return Err(errors); }
    write_ini(path, &norm).map_err(|e| { let mut m = BTreeMap::new(); m.insert("settings".into(), e.to_string()); m })?;
    Ok(current_settings(&read_ini(path)))
}

pub fn parse_sfo(data: &[u8]) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    if data.len() < 20 || &data[0..4] != b"\x00PSF" { return out; }
    let u32le = |o: usize| -> u32 { u32::from_le_bytes([data[o], data[o+1], data[o+2], data[o+3]]) };
    let key_off = u32le(8) as usize;
    let data_off = u32le(12) as usize;
    let count = u32le(16) as usize;
    for i in 0..count {
        let e = 20 + i * 16;
        if e + 16 > data.len() { break; }
        let kname = u16::from_le_bytes([data[e], data[e+1]]) as usize;
        let fmt = u16::from_le_bytes([data[e+2], data[e+3]]) as usize;
        let len = u32le(e+4) as usize;
        let doff = u32le(e+12) as usize;
        let ks = key_off + kname;
        let ds = data_off + doff;
        if ks >= data.len() || ds + len > data.len() { continue; }
        let kend = data[ks..].iter().position(|&c| c == 0).map(|p| ks + p).unwrap_or(data.len());
        let key = String::from_utf8_lossy(&data[ks..kend]).to_string();
        if (fmt & 0x0f00) == 0x0200 {
            let dend = data[ds..ds+len].iter().position(|&c| c == 0).map(|p| ds + p).unwrap_or(ds + len);
            out.insert(key, String::from_utf8_lossy(&data[ds..dend]).trim().to_string());
        } else if (fmt & 0x0f00) == 0x0400 && len >= 4 {
            out.insert(key, u32::from_le_bytes([data[ds], data[ds+1], data[ds+2], data[ds+3]]).to_string());
        }
    }
    out
}

fn o(pairs: Vec<(&str, Json)>) -> Json {
    let mut m = BTreeMap::new();
    for (k, v) in pairs { m.insert(k.to_string(), v); }
    Json::Obj(m)
}
fn arr(v: Vec<Json>) -> Json { Json::Arr(v) }

fn sha256_file(path: &Path) -> Option<(u64, String)> {
    let mut f = fs::File::open(path).ok()?;
    let mut buf = Vec::new();
    f.read_to_end(&mut buf).ok()?;
    Some((buf.len() as u64, sha256_hex(&buf)))
}

pub struct App {
    pub root: PathBuf,
    pub state_dir: PathBuf,
    pub config_path: PathBuf,
    pub state_path: PathBuf,
    pub run_dir: PathBuf,
    pub logs_dir: PathBuf,
    pub probe_override: Option<String>,
    pub game_dir: Mutex<String>,
    pub child: Mutex<Option<Child>>,
    pub exit_code: Mutex<Option<i32>>,
    pub launched_at: Mutex<Option<u64>>,
    pub launch_log: Mutex<Option<String>>,
    pub settings_lock: Mutex<()>,
    pub identity_cache: Mutex<Option<(String, Json)>>,
    pub extract: Arc<extract::ExtractHandle>,
}

impl App {
    pub fn new(root: PathBuf, state_dir: PathBuf, probe_override: Option<String>) -> App {
        fs::create_dir_all(&state_dir).ok();
        let config_path = state_dir.join("vw.ini");
        let state_path = state_dir.join("state.json");
        let mut game = String::new();
        if let Ok(text) = fs::read_to_string(&state_path) {
            if let Ok(j) = json::parse(&text) { if let Some(g) = j.get("game_dir").and_then(|x| x.as_str()) { game = g.to_string(); } }
        }
        if game.is_empty() {
            let guess = root.join("dump").join("CUSA35792-base");
            if guess.join("sce_sys").join("param.sfo").is_file() { game = guess.to_string_lossy().to_string(); }
        }
        if !config_path.is_file() { write_ini(&config_path, &default_settings()).ok(); }
        App {
            run_dir: state_dir.join("run"),
            logs_dir: state_dir.join("logs"),
            root, state_dir, config_path, state_path, probe_override,
            game_dir: Mutex::new(game), child: Mutex::new(None), exit_code: Mutex::new(None),
            launched_at: Mutex::new(None), launch_log: Mutex::new(None),
            settings_lock: Mutex::new(()), identity_cache: Mutex::new(None),
            extract: Arc::new(extract::ExtractHandle::new()),
        }
    }

    pub fn upstream_dir(&self) -> PathBuf { self.root.join("upstream") }

    pub fn save_state(&self) {
        let game = self.game_dir.lock().unwrap().clone();
        fs::create_dir_all(&self.state_dir).ok();
        let tmp = self.state_path.with_extension("tmp");
        fs::write(&tmp, o(vec![("game_dir", Json::str(&game))]).stringify()).ok();
        fs::rename(tmp, &self.state_path).ok();
    }

    pub fn settings(&self) -> BTreeMap<String, String> { current_settings(&read_ini(&self.config_path)) }

    pub fn save_settings(&self, updates: &BTreeMap<String, String>) -> Json {
        let _guard = self.settings_lock.lock().unwrap();
        match apply_settings(&self.config_path, updates) {
            Ok(cur) => o(vec![("ok", Json::Bool(true)), ("settings", settings_to_json(&cur)), ("errors", o(vec![]))]),
            Err(errors) => {
                let mut em = BTreeMap::new();
                for (k, v) in errors { em.insert(k, Json::Str(v)); }
                o(vec![("ok", Json::Bool(false)), ("settings", settings_to_json(&self.settings())), ("errors", Json::Obj(em))])
            }
        }
    }

    pub fn reset_settings(&self) -> Json {
        let _guard = self.settings_lock.lock().unwrap();
        write_ini(&self.config_path, &default_settings()).ok();
        o(vec![("ok", Json::Bool(true)), ("settings", settings_to_json(&self.settings())), ("errors", o(vec![]))])
    }

    pub fn capabilities_json(title_id: &str) -> Json {
        if title_id != EU_TITLE_ID {
            return if title_id == "CUSA36381" { o(vec![("renderer", Json::str("native")), ("hooks", Json::str("none"))]) } else { o(vec![]) };
        }
        let mut m = BTreeMap::new();
        for (k, v) in [("render_resolution", true), ("aspect_ratio", true), ("options_rows", true), ("button_icons", true),
                       ("exit_game_menu", true), ("mouse_cursor", true), ("text_language", false), ("gameplay_patches", true)] {
            m.insert(k.to_string(), Json::Bool(v));
        }
        m.insert("renderer".into(), Json::str("native"));
        m.insert("hooks".into(), Json::str("verified"));
        Json::Obj(m)
    }

    pub fn validate_game(&self, raw_path: &str) -> Json {
        let path_text = raw_path.trim().trim_matches('"');
        let mut result = BTreeMap::new();
        result.insert("path".into(), Json::str(path_text));
        result.insert("ok".into(), Json::Bool(false));
        result.insert("title_id".into(), Json::Null);
        result.insert("region".into(), Json::Null);
        result.insert("app_ver".into(), Json::Null);
        result.insert("content_id".into(), Json::Null);
        result.insert("sfo_version".into(), Json::Null);
        result.insert("eboot_bytes".into(), Json::Null);
        result.insert("eboot_sha256".into(), Json::Null);
        let mut lines: Vec<Json> = Vec::new();
        if path_text.is_empty() {
            lines.push(Json::str("Choose the folder that holds your Unicorn Overlord Europe dump (the one with eboot.bin, sce_module, sce_sys and Unicorn.CPK)."));
            result.insert("lines".into(), arr(lines)); result.insert("capabilities".into(), Json::Null);
            result.insert("summary".into(), Json::str(""));
            return Json::Obj(result);
        }
        let game = PathBuf::from(path_text);
        if !game.is_dir() {
            lines.push(Json::Str(format!("Folder not found: {}", path_text)));
            result.insert("lines".into(), arr(lines)); result.insert("capabilities".into(), Json::Null);
            result.insert("summary".into(), Json::str(""));
            return Json::Obj(result);
        }
        let sfo = fs::read(game.join("sce_sys").join("param.sfo")).ok().map(|d| parse_sfo(&d)).unwrap_or_default();
        let title_id = sfo.get("TITLE_ID").cloned();
        let app_ver = sfo.get("APP_VER").cloned();
        let content_id = sfo.get("CONTENT_ID").cloned();
        let sfo_version = sfo.get("VERSION").cloned();
        let (eboot_bytes, eboot_sha) = sha256_file(&game.join("eboot.bin")).map(|(a, b)| (Some(a), Some(b))).unwrap_or((None, None));
        result.insert("title_id".into(), title_id.as_deref().map(Json::str).unwrap_or(Json::Null));
        result.insert("app_ver".into(), app_ver.as_deref().map(Json::str).unwrap_or(Json::Null));
        result.insert("content_id".into(), content_id.as_deref().map(Json::str).unwrap_or(Json::Null));
        result.insert("sfo_version".into(), sfo_version.as_deref().map(Json::str).unwrap_or(Json::Null));
        result.insert("eboot_bytes".into(), eboot_bytes.map(|n| Json::Num(n as f64)).unwrap_or(Json::Null));
        result.insert("eboot_sha256".into(), eboot_sha.as_deref().map(Json::str).unwrap_or(Json::Null));
        match title_id.as_deref() {
            None => {
                lines.push(Json::str("No readable sce_sys/param.sfo (TITLE_ID) in this folder. Pick the folder that contains eboot.bin, sce_module and sce_sys."));
                result.insert("capabilities".into(), Json::Null);
            }
            Some(tid) if tid != EU_TITLE_ID => {
                let who = if tid == "CUSA36381" { format!("{} (another build)", tid) } else { tid.to_string() };
                lines.push(Json::Str(format!("This is {}. This launcher is for the Europe build CUSA35792 (v01.05).", who)));
                let caps = Self::capabilities_json(tid);
                let caps_nonempty = matches!(&caps, Json::Obj(m) if !m.is_empty());
                lines.push(Json::Str(format!("Build {} is not started by this launcher{}.", tid, if caps_nonempty { "; it has its own path in the upstream port" } else { "" })));
                result.insert("capabilities".into(), caps);
            }
            Some(_) => {
                let mut ok = true;
                let eboot_bytes_s = EU_EBOOT_BYTES.to_string();
                let checks: [(&str, &str, Option<String>); 5] = [
                    ("CONTENT_ID", "EP0177-CUSA35792_00-UNICORNOVERLORD0", content_id.clone()),
                    ("APP_VER", "01.05", app_ver.clone()),
                    ("VERSION", "01.00", sfo_version.clone()),
                    ("eboot.bin bytes", eboot_bytes_s.as_str(), eboot_bytes.map(|n| n.to_string())),
                    ("eboot.bin SHA-256", EU_EBOOT_SHA, eboot_sha.clone()),
                ];
                let mut mismatch: Vec<Json> = Vec::new();
                for (label, expected, found) in checks {
                    if found.as_deref() != Some(expected) {
                        ok = false;
                        mismatch.push(Json::Str(format!("{}: expected {}, found {}", label, expected, found.unwrap_or_else(|| "None".into()))));
                    }
                }
                if ok {
                    lines.push(Json::Str(format!("CUSA35792 01.05: matches the listed build (eboot.bin SHA-256 {})", eboot_sha.unwrap_or_default())));
                } else {
                    lines.push(Json::Str("CUSA35792 01.05: NOT the build this port was checked against".into()));
                    lines.extend(mismatch);
                }
                result.insert("ok".into(), Json::Bool(ok));
                result.insert("region".into(), Json::str("Europe"));
                result.insert("capabilities".into(), Self::capabilities_json(EU_TITLE_ID));
                result.insert("summary".into(), Json::str(if ok { "Unicorn Overlord · Europe · CUSA35792 · v01.05" } else { "" }));
            }
        }
        result.insert("lines".into(), arr(lines));
        Json::Obj(result)
    }

    /// Cached identity check for polling: keyed by path plus eboot/SFO size and mtime.
    /// `force` bypasses the cache for explicit Validate and launch re-validation.
    pub fn validate_game_cached(&self, raw_path: &str, force: bool) -> Json {
        let path_text = raw_path.trim().trim_matches('"');
        let game = PathBuf::from(path_text);
        let stamp = |p: PathBuf| -> String {
            match fs::metadata(&p) {
                Ok(m) => {
                    let mt = m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_nanos()).unwrap_or(0);
                    format!("{}:{}", m.len(), mt)
                }
                Err(_) => "missing".into(),
            }
        };
        let key = format!("{}\u{1f}{}\u{1f}{}", path_text, stamp(game.join("eboot.bin")), stamp(game.join("sce_sys").join("param.sfo")));
        if !force {
            if let Ok(cache) = self.identity_cache.lock() {
                if let Some((k, j)) = cache.as_ref() {
                    if *k == key { return j.clone(); }
                }
            }
        }
        let ident = self.validate_game(path_text);
        if let Ok(mut cache) = self.identity_cache.lock() { *cache = Some((key, ident.clone())); }
        ident
    }

    pub fn set_game_dir(&self, path: &str) -> Json {
        let text = path.trim().trim_matches('"').to_string();
        *self.game_dir.lock().unwrap() = text.clone();
        self.save_state();
        self.validate_game_cached(&text, true)
    }

    pub fn shadps4_probe(&self) -> (Option<PathBuf>, String, bool) {
        let mut cands: Vec<PathBuf> = Vec::new();
        if let Some(p) = &self.probe_override { cands.push(PathBuf::from(p)); }
        cands.push(self.root.join("reference").join("uo-shadps4-edition").join("out").join("vwport.exe"));
        cands.push(self.root.join("tools").join("prebuilt").join("app").join("Unicorn Overlord PC").join("_internal").join("runtime").join("bin").join("shadps4").join("vwport.exe"));
        cands.push(self.upstream_dir().join("bin").join("shadps4").join("vwport.exe"));
        cands.push(self.upstream_dir().join("out").join("shadps4").join("vwport.exe"));
        for c in cands {
            if c.is_file() {
                let refout = self.root.join("reference").join("uo-shadps4-edition").join("out");
                let built = c.starts_with(&refout);
                let label = if built { "shadPS4 edition (built from reference/uo-shadps4-edition, white-dome fix)" }
                    else if c.to_string_lossy().contains("prebuilt") { "shadPS4 edition (packaged upstream v1.8.0 release)" }
                    else { "shadPS4 edition" };
                return (Some(c), label.to_string(), true);
            }
        }
        (None, "shadPS4 edition executable not found (expected reference/uo-shadps4-edition/out/vwport.exe)".into(), false)
    }

    pub fn probe_info(&self) -> Json {
        let renderer = self.settings().get("renderer").cloned().unwrap_or_else(|| "native".into());
        if renderer == "shadps4" {
            let (p, label, found) = self.shadps4_probe();
            return o(vec![("path", p.map(|x| Json::Str(x.to_string_lossy().to_string())).unwrap_or(Json::Null)), ("found", Json::Bool(found)), ("label", Json::Str(label))]);
        }
        let native = self.upstream_dir().join("out").join("vwport.exe");
        if native.is_file() {
            let (_, _, fb) = self.shadps4_probe();
            let label = if fb { "native EU build (verified code hooks; shadPS4 fallback available)" } else { "native EU build (verified code hooks)" };
            o(vec![("path", Json::Str(native.to_string_lossy().to_string())), ("found", Json::Bool(true)), ("label", Json::str(label))])
        } else {
            o(vec![("path", Json::Null), ("found", Json::Bool(false)),
                ("label", Json::str("native EU build not found (expected upstream/out/vwport.exe); select the shadPS4 fallback (renderer=shadps4) in Settings to use the fallback executable"))])
        }
    }

    pub fn runner_path(&self) -> PathBuf {
        if let Ok(p) = std::env::var("UO_RUNNER") { let pb = PathBuf::from(p); if pb.is_file() { return pb; } }
        let p = self.root.join("runner").join("uo-runner.exe");
        if p.is_file() { return p; }
        self.root.join("uo-runner.exe")
    }

    pub fn is_running(&self) -> bool {
        let mut guard = self.child.lock().unwrap();
        if let Some(ch) = guard.as_mut() {
            match ch.try_wait() {
                Ok(Some(status)) => { *self.exit_code.lock().unwrap() = Some(status.code().unwrap_or(1)); *guard = None; false }
                Ok(None) => true,
                Err(_) => false,
            }
        } else { false }
    }

    #[allow(dead_code)]
    pub fn extract_status_json(&self) -> Json {
        let orbis = extract::find_orbis(&self.root);
        let default_out = extract::suggest_output_dir(&self.state_dir).to_string_lossy().to_string();
        extract::status_json(&self.extract, &default_out, orbis.as_deref())
    }

    /// Validate the inputs synchronously, reserve the extraction slot, then run in the background.
    pub fn begin_extract(self: &Arc<Self>, base_pkg: &str, update_pkg: &str, output_dir: &str) -> Json {
        if self.is_running() {
            return o(vec![("ok", Json::Bool(false)), ("error", Json::str("Stop the game before extracting packages.")), ("extract", self.extract_status_json())]);
        }
        if self.extract.is_running() {
            return o(vec![("ok", Json::Bool(false)), ("error", Json::str("An extraction is already running.")), ("extract", self.extract_status_json())]);
        }
        let plan = match extract::preflight(&self.root, &self.state_dir, base_pkg, update_pkg, output_dir) {
            Ok(p) => p,
            Err(e) => return o(vec![("ok", Json::Bool(false)), ("error", Json::Str(e.message())), ("extract", self.extract_status_json())]),
        };
        let out_str = plan.out.to_string_lossy().to_string();
        if !self.extract.try_begin(&out_str) {
            return o(vec![("ok", Json::Bool(false)), ("error", Json::str("An extraction is already running.")), ("extract", self.extract_status_json())]);
        }
        let app = self.clone();
        let base = base_pkg.to_string();
        let update = update_pkg.to_string();
        let out_raw = output_dir.to_string();
        thread::spawn(move || { let _ = extract::run_job_worker(app, base, update, out_raw, false); });
        o(vec![("ok", Json::Bool(true)), ("extract", self.extract_status_json())])
    }

    pub fn cancel_extract(&self) -> Json {
        if self.extract.request_cancel() {
            o(vec![("ok", Json::Bool(true)), ("extract", self.extract_status_json())])
        } else {
            o(vec![("ok", Json::Bool(false)), ("error", Json::str("No extraction is running.")), ("extract", self.extract_status_json())])
        }
    }

    pub fn launch(&self) -> Json {
        if self.extract.is_running() {
            return o(vec![("ok", Json::Bool(false)), ("error", Json::str("PKG extraction is still running. Wait for it to finish before launching the game."))]);
        }
        if self.is_running() { return o(vec![("ok", Json::Bool(false)), ("error", Json::str("The game is already running."))]); }
        let game_path = self.game_dir.lock().unwrap().clone();
        let ident = self.validate_game_cached(&game_path, true);
        let ok = matches!(ident.get("ok"), Some(Json::Bool(true)));
        if !ok {
            let lines: Vec<String> = match ident.get("lines") { Some(Json::Arr(a)) => a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect(), _ => vec![] };
            return o(vec![("ok", Json::Bool(false)), ("error", Json::Str(format!("The game folder is not the listed CUSA35792 v01.05 build: {}", lines.join(" "))))]);
        }
        let settings = self.settings();
        let renderer = if settings.get("renderer").map(|s| s == "shadps4").unwrap_or(false) { "shadps4" } else { "native" };
        let probe = self.probe_info();
        let found = matches!(probe.get("found"), Some(Json::Bool(true)));
        let probe_path = probe.get("path").and_then(|x| x.as_str()).unwrap_or("").to_string();
        if !found {
            let msg = probe.get("label").and_then(|x| x.as_str()).unwrap_or("runtime missing").to_string();
            return o(vec![("ok", Json::Bool(false)), ("error", Json::Str(msg))]);
        }
        let runner = self.runner_path();
        if !runner.is_file() {
            return o(vec![("ok", Json::Bool(false)), ("error", Json::Str(format!("Bundled runner not found: expected {}", runner.display())))]);
        }
        fs::create_dir_all(&self.run_dir).ok();
        fs::create_dir_all(&self.logs_dir).ok();
        let stamp = format!("{}", SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs());
        let log_path = self.logs_dir.join(format!("launch-{}.log", stamp));
        let log_file = match fs::File::create(&log_path) { Ok(f) => f, Err(e) => return o(vec![("ok", Json::Bool(false)), ("error", Json::Str(format!("Could not create log: {}", e)))]) };
        let log_err = log_file.try_clone().ok();
        let mut cmd = Command::new(&runner);
        cmd.current_dir(&self.root);
        cmd.stdin(Stdio::null()).stdout(Stdio::from(log_file));
        if let Some(e) = log_err { cmd.stderr(Stdio::from(e)); }
        for (k, _) in std::env::vars() { if k.starts_with("VW_") { cmd.env_remove(k); } }
        cmd.env("VW_GAME_DIR", &game_path);
        cmd.env("VW_DATA_DIR", &self.run_dir);
        cmd.env("VW_CONFIG", &self.config_path);
        cmd.env("VW_RENDERER", renderer);
        cmd.env("VW_PROBE", &probe_path);
        let probe_exe = PathBuf::from(&probe_path);
        let bundled = probe_exe.parent().map(|p| p.join("SDL3.dll").is_file()).unwrap_or(false);
        let msys = PathBuf::from(r"C:\msys64\clang64\bin");
        if !bundled && msys.is_dir() {
            let old = std::env::var("PATH").unwrap_or_default();
            if !old.to_lowercase().contains(r"c:\msys64\clang64\bin") {
                cmd.env("PATH", format!("{};{}", msys.display(), old));
            }
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000);
        }
        match cmd.spawn() {
            Ok(child) => {
                let pid = child.id();
                *self.child.lock().unwrap() = Some(child);
                *self.exit_code.lock().unwrap() = None;
                *self.launched_at.lock().unwrap() = Some(SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs());
                *self.launch_log.lock().unwrap() = Some(log_path.to_string_lossy().to_string());
                o(vec![("ok", Json::Bool(true)), ("pid", Json::Num(pid as f64)), ("log", Json::Str(log_path.to_string_lossy().to_string()))])
            }
            Err(e) => o(vec![("ok", Json::Bool(false)), ("error", Json::Str(format!("Could not start the game: {}", e)))]),
        }
    }

    pub fn stop(&self) -> Json {
        let mut guard = self.child.lock().unwrap();
        let Some(ch) = guard.as_mut() else { return o(vec![("ok", Json::Bool(false)), ("error", Json::str("The game is not running."))]); };
        let pid = ch.id();
        // Reap first to close the PID-reuse window before asking taskkill to end the tree.
        if let Ok(Some(status)) = ch.try_wait() {
            *self.exit_code.lock().unwrap() = Some(status.code().unwrap_or(0));
            *guard = None;
            return o(vec![("ok", Json::Bool(true)), ("stopped", Json::Num(pid as f64))]);
        }
        #[cfg(windows)]
        {
            let mut cmd = Command::new(crate::windows_exe(r"System32\taskkill.exe", "taskkill"));
            cmd.args(["/T", "/F", "/PID", &pid.to_string()]);
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000);
            let _ = cmd.output();
        }
        let status = ch.wait().ok();
        *self.exit_code.lock().unwrap() = Some(status.and_then(|s| s.code()).unwrap_or(1));
        *guard = None;
        o(vec![("ok", Json::Bool(true)), ("stopped", Json::Num(pid as f64))])
    }

    pub fn current_log(&self) -> (Option<String>, Vec<String>) {
        let mut candidates: Vec<PathBuf> = Vec::new();
        if let Some(p) = self.launch_log.lock().unwrap().clone() { candidates.push(PathBuf::from(p)); }
        if let Ok(rd) = fs::read_dir(&self.logs_dir) {
            let mut logs: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.file_name().map(|n| n.to_string_lossy().starts_with("launch-")).unwrap_or(false)).collect();
            logs.sort(); logs.reverse();
            for l in logs { if !candidates.contains(&l) { candidates.push(l); } }
        }
        candidates.push(self.run_dir.join("last_run.log"));
        candidates.push(self.run_dir.join("logs").join("last_run.log"));
        for c in candidates {
            if let Ok(mut f) = fs::File::open(&c) {
                if let Ok(md) = f.metadata() {
                    if md.len() == 0 { continue; }
                    let max = 96 * 1024u64;
                    let start = md.len().saturating_sub(max);
                    let _ = f.seek(SeekFrom::Start(start));
                    let mut buf = Vec::new();
                    let _ = f.read_to_end(&mut buf);
                    let text = String::from_utf8_lossy(&buf);
                    let mut lines: Vec<String> = text.lines().map(|s| s.to_string()).collect();
                    if lines.len() > 160 { lines = lines[lines.len()-160..].to_vec(); }
                    return (Some(c.to_string_lossy().to_string()), lines);
                }
            }
        }
        (None, Vec::new())
    }

    #[allow(dead_code)]
    pub fn status(&self) -> Json {
        let running = self.is_running();
        let game = self.game_dir.lock().unwrap().clone();
        let identity = self.validate_game_cached(&game, false);
        let settings = self.settings();
        let mut defaults = BTreeMap::new();
        for (k, v) in default_settings() { defaults.insert(k, Json::Str(v)); }
        let (log_source, log_lines) = self.current_log();
        let elapsed = if running { self.launched_at.lock().unwrap().map(|t| SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs().saturating_sub(t)).unwrap_or(0) } else { 0 };
        let pid = self.child.lock().unwrap().as_ref().map(|c| c.id()).unwrap_or(0);
        o(vec![
            ("title", Json::str("Unicorn Overlord")), ("title_id", Json::str(EU_TITLE_ID)),
            ("root", Json::Str(self.root.to_string_lossy().to_string())),
            ("upstream", Json::Str(self.upstream_dir().to_string_lossy().to_string())),
            ("state_dir", Json::Str(self.state_dir.to_string_lossy().to_string())),
            ("config_path", Json::Str(self.config_path.to_string_lossy().to_string())),
            ("game_dir", Json::Str(game)), ("identity", identity), ("probe", self.probe_info()),
            ("running", Json::Bool(running)), ("pid", if running { Json::Num(pid as f64) } else { Json::Null }),
            ("exit_code", self.exit_code.lock().unwrap().map(|c| Json::Num(c as f64)).unwrap_or(Json::Null)),
            ("elapsed", Json::Num(elapsed as f64)), ("settings", settings_to_json(&settings)),
            ("schema", schema_json()), ("defaults", Json::Obj(defaults)),
            ("extract", self.extract_status_json()),
            ("unavailable", unavailable_json()), ("fsr_note", Json::str(fsr_note())),
            ("keyboard_defaults", pairs_json(KEYBOARD_DEFAULTS)), ("gamepad_defaults", pairs_json(GAMEPAD_DEFAULTS)),
            ("logs", o(vec![("source", log_source.map(Json::Str).unwrap_or(Json::Null)), ("lines", arr(log_lines.into_iter().map(Json::Str).collect()))])),
        ])
    }
}

#[allow(dead_code)]
fn settings_to_json(m: &BTreeMap<String, String>) -> Json {
    let mut out = BTreeMap::new();
    for (k, v) in m { out.insert(k.clone(), Json::Str(v.clone())); }
    Json::Obj(out)
}
#[allow(dead_code)]
fn pairs_json(rows: &[(&str, &str)]) -> Json {
    arr(rows.iter().map(|(a, b)| arr(vec![Json::str(a), Json::str(b)])).collect())
}
#[allow(dead_code)]
fn schema_json() -> Json {
    arr(schema().into_iter().map(|s| {
        let mut m = BTreeMap::new();
        m.insert("key".into(), Json::str(s.key));
        m.insert("group".into(), Json::str(s.group));
        m.insert("label".into(), Json::str(s.label));
        m.insert("kind".into(), Json::str(s.kind));
        m.insert("default".into(), Json::str(&normalize(s.key, s.default).unwrap_or_default()));
        m.insert("options".into(), arr(s.options.iter().map(|(v, l)| arr(vec![Json::str(v), Json::str(l)])).collect()));
        m.insert("live".into(), Json::Bool(s.live));
        m.insert("help".into(), Json::str(s.help));
        if s.kind == "range" { m.insert("min".into(), Json::Num(s.min as f64)); m.insert("max".into(), Json::Num(s.max as f64)); m.insert("unit".into(), Json::str(s.unit)); }
        Json::Obj(m)
    }).collect())
}
#[allow(dead_code)]
fn unavailable_json() -> Json {
    arr(vec![
        o(vec![("label", Json::str("Text language switch")), ("detail", Json::str("The EU dump ships English, French, Italian, German and Spanish text only; the Japanese and Chinese text-language slots are CUSA36381-specific."))]),
        o(vec![("label", Json::str("Direct generic menu hover / hit-testing")), ("detail", Json::str("No reliable generic UI hit-test hook was established; menus use pointer-directed D-pad navigation, while the battle map uses the game's native glove cursor with direct placement."))]),
    ])
}
#[allow(dead_code)]
pub fn fsr_note() -> &'static str {
    "FSR 3.1 frame generation is not offered: this 2D sprite renderer has no per-pixel motion vectors, depth buffer, camera jitter or separate UI/reactive mask, and the presenter cannot supply FSR 3's swapchain/UI-composition inputs. Spatial FSR 1 upscaling + RCAS remain the supported path; fake frame duplication is not used."
}
pub const KEYBOARD_DEFAULTS: &[(&str, &str)] = &[
    ("Move (left stick)", "W A S D"), ("Battle map camera (right stick)", "Arrow keys"),
    ("Menus", "W A S D / arrow keys / mouse (virtual left stick) / wheel"),
    ("Cross - confirm", "Space or left click"), ("Circle - cancel", "Left Shift or right click"),
    ("Square", "E"), ("Triangle", "Q"), ("L1 / R1", "1 / 3"), ("L2 / R2", "R / F"), ("L3 / R3", "Z / C"),
    ("D-pad", "I J K L"), ("Options", "Enter"), ("Touchpad", "Tab (left) / Backspace (right)"),
    ("In-game key icons", "F2 toggles the keycap bar - F1 shows the full legend"),
];
pub const GAMEPAD_DEFAULTS: &[(&str, &str)] = &[
    ("Cross / Circle / Square / Triangle", "A / B / X / Y on Xbox · Cross / Circle / Square / Triangle on DualShock 4"),
    ("L1 / R1", "LB / RB on Xbox · L1 / R1 on DualShock 4"),
    ("L3 / R3", "Stick clicks"), ("Options", "Menu on Xbox · Options on DualShock 4"),
    ("Touchpad", "Back on Xbox · Share / touchpad on DualShock 4"), ("D-pad", "D-pad"),
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_roundtrip_and_validation() {
        let dir = std::env::temp_dir().join(format!("uo-launcher-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let app = App::new(PathBuf::from(r"C:\nonexistent"), dir.clone(), None);
        assert_eq!(app.settings().len(), 18);
        assert_eq!(app.settings().get("renderer").unwrap(), "native");
        assert!(normalize("button_icons", "").is_ok());
        assert_eq!(normalize("keyboard_hud", "1").unwrap(), "1");
        assert!(normalize("renderer", "bogus").is_err());
        assert!(normalize("rcas_strength", "101").is_err());
        let mut up = BTreeMap::new();
        up.insert("renderer".into(), "shadps4".into());
        up.insert("button_icons".into(), "".into());
        let r = app.save_settings(&up);
        assert_eq!(r.get("ok"), Some(&Json::Bool(true)));
        let mut bad = BTreeMap::new(); bad.insert("renderer".into(), "nope".into());
        assert_eq!(app.save_settings(&bad).get("ok"), Some(&Json::Bool(false)));
        assert_eq!(app.settings().get("renderer").unwrap(), "shadps4");
        app.reset_settings();
        assert_eq!(app.settings().get("renderer").unwrap(), "native");
        let _ = fs::remove_dir_all(&dir);
    }
    #[test]
    fn sfo_parser_reads_strings() {
        let mut d = Vec::new();
        d.extend_from_slice(b"\x00PSF");
        d.extend_from_slice(&0x101u32.to_le_bytes());
        d.extend_from_slice(&40u32.to_le_bytes()); // key table
        d.extend_from_slice(&56u32.to_le_bytes()); // data table
        d.extend_from_slice(&1u32.to_le_bytes());  // entries
        d.extend_from_slice(&0u16.to_le_bytes()); d.extend_from_slice(&0x0204u16.to_le_bytes());
        d.extend_from_slice(&10u32.to_le_bytes()); d.extend_from_slice(&10u32.to_le_bytes()); d.extend_from_slice(&0u32.to_le_bytes());
        d.extend_from_slice(&[0u8; 4]);
        d.extend_from_slice(b"TITLE_ID\0\0\0\0\0\0\0\0");
        d.extend_from_slice(b"CUSA35792\0");
        let m = parse_sfo(&d);
        assert_eq!(m.get("TITLE_ID").map(|s| s.as_str()), Some("CUSA35792"));
    }
}
