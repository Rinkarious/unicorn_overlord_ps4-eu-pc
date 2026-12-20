// PKG extraction and update-merge job support for the Europe launcher.
// Uses the bundled Orbis CLI (third_party/orbis in development, tools/orbis in release).
use crate::app::App;
use crate::json::Json;
use std::collections::BTreeMap;
use std::env;
use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const EU_CONTENT_ID: &str = "EP0177-CUSA35792_00-UNICORNOVERLORD0";
const PKG_MAGIC: [u8; 4] = [0x7f, b'C', b'N', b'T'];

#[derive(Clone)]
pub struct ExtractState {
    pub state: String,
    pub phase: String,
    pub message: String,
    pub output_dir: String,
    pub log_path: String,
    pub log_lines: Vec<String>,
    pub started_at: Option<u64>,
    pub finished_at: Option<u64>,
    pub cancel_requested: bool,
}

impl Default for ExtractState {
    fn default() -> Self {
        ExtractState {
            state: "idle".into(),
            phase: String::new(),
            message: String::new(),
            output_dir: String::new(),
            log_path: String::new(),
            log_lines: Vec::new(),
            started_at: None,
            finished_at: None,
            cancel_requested: false,
        }
    }
}

pub struct ExtractHandle {
    state: Mutex<ExtractState>,
    pid: Mutex<Option<u32>>,
    running: AtomicBool,
    cancel: AtomicBool,
}

impl ExtractHandle {
    pub fn new() -> Self {
        ExtractHandle {
            state: Mutex::new(ExtractState::default()),
            pid: Mutex::new(None),
            running: AtomicBool::new(false),
            cancel: AtomicBool::new(false),
        }
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    pub fn snapshot(&self) -> ExtractState {
        self.state.lock().map(|s| s.clone()).unwrap_or_default()
    }

    /// Reserve the single extraction slot. The caller must run `run_job_worker`
    /// (or `run_extract_job`) so the slot is released again.
    pub fn try_begin(&self, output_dir: &str) -> bool {
        if self.running.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst).is_err() {
            return false;
        }
        self.cancel.store(false, Ordering::SeqCst);
        if let Ok(mut p) = self.pid.lock() { *p = None; }
        if let Ok(mut s) = self.state.lock() {
            *s = ExtractState {
                state: "running".into(),
                phase: "Starting extraction".into(),
                message: "Preparing the extraction job…".into(),
                output_dir: output_dir.to_string(),
                ..ExtractState::default()
            };
        }
        true
    }

    pub fn request_cancel(&self) -> bool {
        if !self.is_running() {
            return false;
        }
        self.cancel.store(true, Ordering::SeqCst);
        if let Ok(mut s) = self.state.lock() {
            s.cancel_requested = true;
            s.message = "Cancelling extraction and cleaning up partial files…".into();
        }
        true
    }

    fn set_log_path(&self, path: &str) {
        if let Ok(mut s) = self.state.lock() {
            s.log_path = path.to_string();
        }
    }

    fn set_phase(&self, phase: &str, message: &str) {
        if let Ok(mut s) = self.state.lock() {
            s.phase = phase.to_string();
            s.message = message.to_string();
        }
    }

    fn finish(&self, state: &str, message: String) {
        if let Ok(mut s) = self.state.lock() {
            s.state = state.to_string();
            s.message = message;
            s.finished_at = Some(now_unix());
            s.cancel_requested = false;
        }
        if let Ok(mut p) = self.pid.lock() { *p = None; }
        self.cancel.store(false, Ordering::SeqCst);
        self.running.store(false, Ordering::SeqCst);
    }
}

#[derive(Debug, Clone)]
pub enum ExtractError {
    WrongBase(String),
    WrongUpdate(String),
    Cancelled,
    Other(String),
}

impl ExtractError {
    pub fn message(&self) -> String {
        match self {
            ExtractError::WrongBase(m) | ExtractError::WrongUpdate(m) | ExtractError::Other(m) => m.clone(),
            ExtractError::Cancelled => "Extraction cancelled.".into(),
        }
    }
    pub fn input_id(&self) -> Option<&'static str> {
        match self {
            ExtractError::WrongBase(_) => Some("game"),
            ExtractError::WrongUpdate(_) => Some("update"),
            _ => None,
        }
    }
}

fn now_unix() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}

fn system_exe(rel: &str, fallback: &str) -> PathBuf {
    let base = env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    let p = PathBuf::from(base).join(rel);
    if p.is_file() { p } else { PathBuf::from(fallback) }
}

fn spawn_flags(cmd: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    {
        let _ = cmd;
    }
}

fn kill_tree(pid: u32) {
    #[cfg(windows)]
    {
        let mut cmd = Command::new(system_exe(r"System32\taskkill.exe", "taskkill"));
        cmd.args(["/T", "/F", "/PID", &pid.to_string()]);
        spawn_flags(&mut cmd);
        let _ = cmd.output();
    }
    #[cfg(not(windows))]
    {
        let _ = Command::new("kill").args(["-TERM", &pid.to_string()]).status();
    }
}

pub fn find_orbis(root: &Path) -> Option<PathBuf> {
    if let Ok(p) = env::var("UO_ORBIS") {
        let pb = PathBuf::from(p);
        if pb.is_file() {
            return Some(pb);
        }
    }
    for rel in [
        "third_party/orbis/orbis.exe",
        "third_party/orbis/orbis",
        "tools/orbis/orbis.exe",
        "tools/orbis/cli/orbis-cli-0.6.0-x86_64-pc-windows-msvc/orbis.exe",
        "runner/orbis.exe",
    ] {
        let p = root.join(rel);
        if p.is_file() {
            return Some(p);
        }
    }
    let name = if cfg!(windows) { "orbis.exe" } else { "orbis" };
    if let Ok(path) = env::var("PATH") {
        for dir in env::split_paths(&path) {
            let p = dir.join(name);
            if p.is_file() {
                return Some(p);
            }
        }
    }
    None
}

/// Fixed default used by RecompLauncher / `--prepare-from-pkg`.
pub fn default_output_dir(state_dir: &Path) -> PathBuf {
    state_dir.join("game").join("CUSA35792-base")
}

/// First free `<state>/game/CUSA35792-base[-N]` folder for the interactive launcher.
pub fn suggest_output_dir(state_dir: &Path) -> PathBuf {
    let base = state_dir.join("game");
    let first = base.join("CUSA35792-base");
    if !first.exists() {
        return first;
    }
    if first.is_dir() {
        let empty = fs::read_dir(&first).map(|mut r| r.next().is_none()).unwrap_or(false);
        if empty {
            return first;
        }
    }
    for n in 2..1000 {
        let p = base.join(format!("CUSA35792-base-{}", n));
        if !p.exists() {
            return p;
        }
    }
    base.join("CUSA35792-base-new")
}

fn resolve_path(root: &Path, raw: &str) -> PathBuf {
    let text = raw.trim().trim_matches('"').trim();
    let p = PathBuf::from(text);
    if p.is_absolute() { p } else { root.join(p) }
}

fn rollback_dir_for(out: &Path) -> Option<PathBuf> {
    let name = out.file_name()?.to_string_lossy();
    Some(out.parent()?.join(format!(".{}.orbis-install", name)))
}

fn check_pkg(path: &Path, role: &str, wrong: fn(String) -> ExtractError) -> Result<(), ExtractError> {
    if !path.is_file() {
        return Err(wrong(format!("{} PKG not found: {}", role, path.display())));
    }
    let mut f = File::open(path).map_err(|e| wrong(format!("Could not open the {} PKG {}: {}", role, path.display(), e)))?;
    let mut magic = [0u8; 4];
    f.read_exact(&mut magic)
        .map_err(|_| wrong(format!("The {} file is not a PS4 PKG (too short): {}", role, path.display())))?;
    if magic != PKG_MAGIC {
        return Err(wrong(format!("The {} file is not a PS4 PKG (unexpected header): {}", role, path.display())));
    }
    Ok(())
}

fn validate_output(out: &Path) -> Result<(), ExtractError> {
    if out.as_os_str().is_empty() || out.file_name().is_none() {
        return Err(ExtractError::Other("Choose a folder name for the extracted dump (it cannot be a drive root).".into()));
    }
    if out.exists() {
        if !out.is_dir() {
            return Err(ExtractError::Other(format!("The output path exists and is not a folder: {}", out.display())));
        }
        let non_empty = fs::read_dir(out).map(|mut r| r.next().is_some()).unwrap_or(false);
        if non_empty {
            return Err(ExtractError::Other(format!(
                "The output folder already exists and is not empty: {}. Choose a new output folder (or delete the incomplete folder first).",
                out.display()
            )));
        }
    }
    if let Some(parent) = out.parent() {
        if parent.exists() && !parent.is_dir() {
            return Err(ExtractError::Other(format!("The output parent path is not a folder: {}", parent.display())));
        }
    }
    if let Some(rb) = rollback_dir_for(out) {
        if rb.exists() {
            return Err(ExtractError::Other(format!(
                "A rollback folder from an earlier extraction exists at {}. Choose a different output folder.",
                rb.display()
            )));
        }
    }
    Ok(())
}

#[derive(Debug)]
pub struct Plan {
    pub orbis: PathBuf,
    pub base: PathBuf,
    pub update: PathBuf,
    pub out: PathBuf,
    pub created: bool,
}

pub fn resolve_output(root: &Path, state_dir: &Path, raw: &str) -> PathBuf {
    if raw.trim().trim_matches('"').trim().is_empty() {
        default_output_dir(state_dir)
    } else {
        resolve_path(root, raw)
    }
}

/// Read-only validation used before starting a job and by the CLI / HTTP preflight.
pub fn preflight(root: &Path, state_dir: &Path, base_raw: &str, update_raw: &str, out_raw: &str) -> Result<Plan, ExtractError> {
    let orbis = find_orbis(root).ok_or_else(|| ExtractError::Other(
        "Bundled Orbis CLI not found (expected third_party\\orbis\\orbis.exe in the repo or tools\\orbis\\orbis.exe in the portable release).".into(),
    ))?;
    if base_raw.trim().trim_matches('"').trim().is_empty() {
        return Err(ExtractError::WrongBase("Choose your base game PKG (Unicorn Overlord Europe CUSA35792 v1.00).".into()));
    }
    if update_raw.trim().trim_matches('"').trim().is_empty() {
        return Err(ExtractError::WrongUpdate("Choose your update PKG (Unicorn Overlord Europe CUSA35792 v1.05).".into()));
    }
    let base = resolve_path(root, base_raw);
    check_pkg(&base, "base game", ExtractError::WrongBase)?;
    let update = resolve_path(root, update_raw);
    check_pkg(&update, "update", ExtractError::WrongUpdate)?;
    let same = match (base.canonicalize(), update.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => base == update,
    };
    if same {
        return Err(ExtractError::WrongUpdate("The base game PKG and update PKG must be two different files.".into()));
    }
    let out = resolve_output(root, state_dir, out_raw);
    validate_output(&out)?;
    let created = true; // output was absent or empty (validated above)
    Ok(Plan { orbis, base, update, out, created })
}

fn push_line(handle: &Arc<ExtractHandle>, log: &Arc<Mutex<File>>, raw: &str) {
    let clean = raw.trim();
    if clean.is_empty() {
        return;
    }
    let mut short: String = clean.chars().take(400).collect();
    if clean.chars().count() > 400 {
        short.push_str("...");
    }
    if let Ok(mut f) = log.lock() {
        let _ = writeln!(f, "{}", short);
        let _ = f.flush();
    }
    if let Ok(mut s) = handle.state.lock() {
        if s.log_lines.last().map(|x| x == &short).unwrap_or(false) {
            return;
        }
        s.log_lines.push(short);
        if s.log_lines.len() > 80 {
            let drop_n = s.log_lines.len() - 80;
            s.log_lines.drain(0..drop_n);
        }
    }
}

fn spawn_reader<R: Read + Send + 'static>(reader: R, handle: Arc<ExtractHandle>, log: Arc<Mutex<File>>) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        let mut br = BufReader::new(reader);
        let mut buf = Vec::new();
        loop {
            buf.clear();
            match br.read_until(b'\n', &mut buf) {
                Ok(0) | Err(_) => break,
                Ok(_) => {
                    let text = String::from_utf8_lossy(&buf);
                    for piece in text.split(['\r', '\n']) {
                        if !piece.trim().is_empty() {
                            push_line(&handle, &log, piece);
                        }
                    }
                }
            }
        }
    })
}

enum StepFail {
    Cancelled,
    Spawn(String),
}

fn run_orbis_step(
    handle: &Arc<ExtractHandle>,
    orbis: &Path,
    args: &[OsString],
    cwd: &Path,
    log: &Arc<Mutex<File>>,
) -> Result<i32, StepFail> {
    let mut cmd = Command::new(orbis);
    cmd.args(args)
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    spawn_flags(&mut cmd);
    let mut child = cmd.spawn().map_err(|e| StepFail::Spawn(format!("Could not start Orbis ({}): {}", orbis.display(), e)))?;
    let pid = child.id();
    if let Ok(mut p) = handle.pid.lock() { *p = Some(pid); }
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let j_out = stdout.map(|r| spawn_reader(r, handle.clone(), log.clone()));
    let j_err = stderr.map(|r| spawn_reader(r, handle.clone(), log.clone()));

    let mut cancelled = false;
    let exit_code = loop {
        if handle.cancel.load(Ordering::SeqCst) && !cancelled {
            cancelled = true;
            kill_tree(pid);
        }
        match child.try_wait() {
            Ok(Some(status)) => break status.code().unwrap_or(1),
            Ok(None) => thread::sleep(Duration::from_millis(80)),
            Err(e) => {
                push_line(handle, log, &format!("Orbis wait error: {}", e));
                kill_tree(pid);
                let _ = child.wait();
                break 1;
            }
        }
    };
    if let Some(j) = j_out { let _ = j.join(); }
    if let Some(j) = j_err { let _ = j.join(); }
    if let Ok(mut p) = handle.pid.lock() { *p = None; }
    if cancelled {
        return Err(StepFail::Cancelled);
    }
    Ok(exit_code)
}

fn cli_progress(cli: bool, fraction: f64, text: &str) {
    if cli {
        let p = if fraction >= 0.999 { "1".to_string() } else { format!("{:.2}", fraction) };
        println!("progress {} {}", p, text);
        let _ = std::io::stdout().flush();
    }
}

fn cleanup_partial(handle: &Arc<ExtractHandle>, log: &Arc<Mutex<File>>, out: &Path) {
    if out.exists() {
        match fs::remove_dir_all(out) {
            Ok(_) => push_line(handle, log, &format!("Removed partial output folder {}", out.display())),
            Err(e) => push_line(handle, log, &format!("Warning: could not remove partial output folder {}: {}", out.display(), e)),
        }
    }
    if let Some(rb) = rollback_dir_for(out) {
        if rb.exists() {
            match fs::remove_dir_all(&rb) {
                Ok(_) => push_line(handle, log, &format!("Removed rollback folder {}", rb.display())),
                Err(e) => push_line(handle, log, &format!("Warning: could not remove rollback folder {}: {}", rb.display(), e)),
            }
        }
    }
}

fn run_extract_job(
    app: Arc<App>,
    handle: Arc<ExtractHandle>,
    base_raw: String,
    update_raw: String,
    out_raw: String,
    cli: bool,
) -> Result<PathBuf, ExtractError> {
    let job_id = now_unix();
    fs::create_dir_all(&app.logs_dir).ok();
    let log_path = app.logs_dir.join(format!("extract-{}.log", job_id));
    let log_file = OpenOptions::new().create(true).append(true).open(&log_path)
        .map_err(|e| ExtractError::Other(format!("Could not create extraction log {}: {}", log_path.display(), e)))?;
    let log = Arc::new(Mutex::new(log_file));
    handle.set_log_path(&log_path.to_string_lossy());

    let plan = preflight(&app.root, &app.state_dir, &base_raw, &update_raw, &out_raw)?;
    handle.set_phase("Checking package files", "Validating the base and update PKG files…");
    cli_progress(cli, 0.02, "Validating package files");
    push_line(&handle, &log, &format!("Orbis CLI: {}", plan.orbis.display()));
    push_line(&handle, &log, &format!("Base game PKG: {}", plan.base.display()));
    push_line(&handle, &log, &format!("Update PKG: {}", plan.update.display()));
    push_line(&handle, &log, &format!("Output folder: {}", plan.out.display()));

    let cleanup = |handle: &Arc<ExtractHandle>, log: &Arc<Mutex<File>>, out: &Path| {
        if plan.created {
            cleanup_partial(handle, log, out);
        }
    };

    let result: Result<PathBuf, ExtractError> = (|| {
        if let Some(parent) = plan.out.parent() {
            fs::create_dir_all(parent).map_err(|e| ExtractError::Other(format!(
                "Could not create output parent folder {}: {}", parent.display(), e
            )))?;
        }
        // Materialize an existing empty directory so Orbis writes into it; absent output is created by Orbis.
        if plan.out.is_dir() {
            // already exists and is empty
        }

        // 1. Extract the base game PKG. Exit code 3 means some optional entry (e.g. license.info) was skipped.
        handle.set_phase("Extracting base game PKG (v1.00)", "Extracting the base game package with Orbis; this can take a few minutes and needs about 7 GB of free space.");
        cli_progress(cli, 0.05, "Extracting base game PKG (v1.00)");
        push_line(&handle, &log, "=== Extract base game PKG ===");
        let args: Vec<OsString> = vec![
            OsString::from("extract"),
            plan.base.as_os_str().to_os_string(),
            OsString::from("--output"),
            plan.out.as_os_str().to_os_string(),
        ];
        let code = match run_orbis_step(&handle, &plan.orbis, &args, &app.root, &log) {
            Ok(c) => c,
            Err(StepFail::Cancelled) => return Err(ExtractError::Cancelled),
            Err(StepFail::Spawn(m)) => return Err(ExtractError::WrongBase(m)),
        };
        if code != 0 && code != 3 {
            return Err(ExtractError::WrongBase(format!(
                "Base PKG extraction failed (Orbis exit code {}). Make sure the base file is the complete Europe CUSA35792 v1.00 PKG.",
                code
            )));
        }
        if code == 3 {
            push_line(&handle, &log, "Orbis skipped an optional entry (normal for sce_sys/license.info); continuing.");
        }
        let sfo_path = plan.out.join("sce_sys").join("param.sfo");
        let sfo_bytes = fs::read(&sfo_path).map_err(|_| ExtractError::WrongBase(
            "The base PKG extracted, but the expected sce_sys/param.sfo is missing. The package may be incomplete or not a PS4 game package.".into()
        ))?;
        let sfo = crate::app::parse_sfo(&sfo_bytes);
        let tid = sfo.get("TITLE_ID").cloned().unwrap_or_default();
        let cid = sfo.get("CONTENT_ID").cloned().unwrap_or_default();
        let ver = sfo.get("APP_VER").cloned().unwrap_or_default();
        if tid != crate::app::EU_TITLE_ID || cid != EU_CONTENT_ID {
            return Err(ExtractError::WrongBase(format!(
                "The base PKG is not Unicorn Overlord Europe (CUSA35792). Found TITLE_ID '{}' and CONTENT_ID '{}'. Choose your own Europe v1.00 base game PKG.",
                if tid.is_empty() { "unknown" } else { &tid }, if cid.is_empty() { "unknown" } else { &cid }
            )));
        }
        if ver != "01.00" {
            return Err(ExtractError::WrongBase(format!(
                "That file is CUSA35792 version {}, not the base game v1.00. Select the base game PKG here and the v1.05 file as the update PKG.",
                if ver.is_empty() { "unknown" } else { &ver }
            )));
        }
        push_line(&handle, &log, "Base game extracted: CUSA35792 v01.00.");

        // 2. Verify/merge the update. Only a full-file cumulative update matching the base is accepted by Orbis.
        handle.set_phase("Merging update PKG (v1.05)", "Installing and merging the update package into the extracted base folder…");
        cli_progress(cli, 0.78, "Merging update PKG (v1.05)");
        push_line(&handle, &log, "=== Merge update PKG ===");
        let up_args: Vec<OsString> = vec![
            OsString::from("install"),
            plan.update.as_os_str().to_os_string(),
            OsString::from("--base"),
            plan.out.as_os_str().to_os_string(),
            OsString::from("--merge"),
        ];
        let up_code = match run_orbis_step(&handle, &plan.orbis, &up_args, &app.root, &log) {
            Ok(c) => c,
            Err(StepFail::Cancelled) => return Err(ExtractError::Cancelled),
            Err(StepFail::Spawn(m)) => return Err(ExtractError::WrongUpdate(m)),
        };
        if up_code != 0 {
            return Err(ExtractError::WrongUpdate(format!(
                "Update PKG merge failed (Orbis exit code {}). Make sure the update is the matching Europe CUSA35792 v1.05 package.",
                up_code
            )));
        }

        // 3. Check the merged folder against the exact supported Europe build before keeping it.
        handle.set_phase("Validating merged Europe dump", "Checking the merged eboot and metadata against the verified Europe v01.05 build…");
        cli_progress(cli, 0.96, "Validating merged Europe v01.05 dump");
        let out_str = plan.out.to_string_lossy().to_string();
        let ident = app.validate_game(&out_str);
        if !matches!(ident.get("ok"), Some(Json::Bool(true))) {
            let mut details: Vec<String> = Vec::new();
            if let Some(Json::Arr(lines)) = ident.get("lines") {
                for l in lines {
                    if let Some(s) = l.as_str() { details.push(s.to_string()); }
                }
            }
            return Err(ExtractError::WrongUpdate(format!(
                "The update did not produce the verified Europe CUSA35792 v01.05 build: {}",
                if details.is_empty() { "validation failed".into() } else { details.join(" ") }
            )));
        }
        push_line(&handle, &log, "Merged dump validated: CUSA35792 v01.05 (eboot SHA-256 matches the supported build).");
        Ok(plan.out.clone())
    })();

    match result {
        Ok(path) => {
            let out_str = path.to_string_lossy().to_string();
            let _ = app.set_game_dir(&out_str);
            push_line(&handle, &log, &format!("Ready: {}", out_str));
            cli_progress(cli, 1.0, "Europe v01.05 dump is ready");
            Ok(path)
        }
        Err(e) => {
            if !matches!(e, ExtractError::Cancelled) && plan.created && plan.out.exists() {
                push_line(&handle, &log, "Extraction failed; removing partial output folder.");
            }
            cleanup(&handle, &log, &plan.out);
            Err(e)
        }
    }
}

/// Runs a previously reserved (try_begin) extraction job and always releases the slot.
pub fn run_job_worker(app: Arc<App>, base_raw: String, update_raw: String, out_raw: String, cli: bool) -> Result<PathBuf, ExtractError> {
    let handle = app.extract.clone();
    let result = run_extract_job(app.clone(), handle.clone(), base_raw, update_raw, out_raw, cli);
    match &result {
        Ok(path) => {
            let msg = format!("Extracted, merged and validated. Ready to launch: {}", path.display());
            handle.finish("succeeded", msg);
        }
        Err(ExtractError::Cancelled) => {
            handle.finish("cancelled", "Extraction cancelled; partial output was removed.".into());
        }
        Err(e) => {
            handle.finish("failed", e.message());
        }
    }
    result
}

/// Synchronous prepare entry point for `--prepare-from-pkg` (RecompLauncher / CLI).
pub fn prepare_cli(app: Arc<App>, base_raw: &str, update_raw: &str, out_raw: &str) -> Result<PathBuf, ExtractError> {
    let out = resolve_output(&app.root, &app.state_dir, out_raw);
    let out_str = out.to_string_lossy().to_string();
    let is_default = out == default_output_dir(&app.state_dir);
    if out.is_dir() {
        // Idempotent re-run: the default setup is already the verified Europe build.
        let ident = app.validate_game(&out_str);
        if matches!(ident.get("ok"), Some(Json::Bool(true))) {
            app.set_game_dir(&out_str);
            println!("progress 1 Already built");
            return Ok(out);
        }
        if is_default {
            // A cancelled prepare (the launcher ends the process tree) can leave a partial dump.
            // Clean only our own default output folder, never a custom user path.
            let _ = fs::remove_dir_all(&out);
            if let Some(rb) = rollback_dir_for(&out) {
                if rb.exists() { let _ = fs::remove_dir_all(rb); }
            }
        } else {
            return Err(ExtractError::Other(format!(
                "The output folder already exists and is not the verified Europe v01.05 dump: {}. Remove it or choose another output folder.",
                out.display()
            )));
        }
    } else if is_default {
        if let Some(rb) = rollback_dir_for(&out) {
            if rb.exists() { let _ = fs::remove_dir_all(rb); }
        }
    }
    preflight(&app.root, &app.state_dir, base_raw, update_raw, &out_str)?;
    if !app.extract.try_begin(&out_str) {
        return Err(ExtractError::Other("Another extraction is already running.".into()));
    }
    run_job_worker(app, base_raw.to_string(), update_raw.to_string(), out_str, true)
}

pub fn status_json(handle: &ExtractHandle, default_output: &str, orbis: Option<&Path>) -> Json {
    let s = handle.snapshot();
    let mut m = BTreeMap::new();
    m.insert("running".into(), Json::Bool(handle.is_running()));
    m.insert("state".into(), Json::Str(s.state));
    m.insert("phase".into(), Json::Str(s.phase));
    m.insert("message".into(), Json::Str(s.message));
    m.insert("output_dir".into(), Json::Str(s.output_dir));
    m.insert("log_path".into(), Json::Str(s.log_path));
    m.insert("log_lines".into(), Json::Arr(s.log_lines.into_iter().map(Json::Str).collect()));
    m.insert("started_at".into(), s.started_at.map(|n| Json::Num(n as f64)).unwrap_or(Json::Null));
    m.insert("finished_at".into(), s.finished_at.map(|n| Json::Num(n as f64)).unwrap_or(Json::Null));
    m.insert("cancel_requested".into(), Json::Bool(s.cancel_requested));
    m.insert("orbis_found".into(), Json::Bool(orbis.is_some()));
    m.insert("orbis_path".into(), orbis.map(|p| Json::Str(p.to_string_lossy().to_string())).unwrap_or(Json::Null));
    m.insert("default_output".into(), Json::Str(default_output.to_string()));
    Json::Obj(m)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let d = env::temp_dir().join(format!("uo-extract-test-{}-{}", tag, std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn fake_pkg(path: &Path, magic: [u8; 4], body: &[u8]) {
        let mut v = magic.to_vec();
        v.extend_from_slice(body);
        fs::write(path, v).unwrap();
    }

    #[test]
    fn preflight_accepts_two_pkgs_and_free_output() {
        let root = temp_dir("ok");
        let base = root.join("base.pkg");
        let update = root.join("update.pkg");
        fake_pkg(&base, PKG_MAGIC, b"base");
        fake_pkg(&update, PKG_MAGIC, b"update");
        let orbis = root.join("third_party").join("orbis");
        fs::create_dir_all(&orbis).unwrap();
        fs::write(orbis.join("orbis.exe"), b"stub").unwrap();
        let state = root.join("state");
        let out = state.join("game").join("CUSA35792-base");
        let plan = preflight(&root, &state, base.to_str().unwrap(), update.to_str().unwrap(), "").unwrap();
        assert_eq!(plan.out, out);
        assert_eq!(plan.base, base);
        assert_eq!(plan.update, update);
        assert!(plan.created);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn preflight_rejects_bad_magic_same_file_and_nonempty_output() {
        let root = temp_dir("bad");
        let orbis = root.join("third_party").join("orbis");
        fs::create_dir_all(&orbis).unwrap();
        fs::write(orbis.join("orbis.exe"), b"stub").unwrap();
        let base = root.join("base.pkg");
        let update = root.join("update.pkg");
        let bad = root.join("bad.pkg");
        fake_pkg(&base, PKG_MAGIC, b"base");
        fake_pkg(&update, PKG_MAGIC, b"update");
        fs::write(&bad, b"not a pkg").unwrap();
        let state = root.join("state");
        let e = preflight(&root, &state, bad.to_str().unwrap(), update.to_str().unwrap(), "").unwrap_err();
        assert!(matches!(e, ExtractError::WrongBase(_)));
        let e = preflight(&root, &state, base.to_str().unwrap(), bad.to_str().unwrap(), "").unwrap_err();
        assert!(matches!(e, ExtractError::WrongUpdate(_)));
        let e = preflight(&root, &state, base.to_str().unwrap(), base.to_str().unwrap(), "").unwrap_err();
        assert!(matches!(e, ExtractError::WrongUpdate(_)));
        let out = root.join("out");
        fs::create_dir_all(&out).unwrap();
        fs::write(out.join("leftover.txt"), b"x").unwrap();
        let e = preflight(&root, &state, base.to_str().unwrap(), update.to_str().unwrap(), out.to_str().unwrap()).unwrap_err();
        assert!(matches!(e, ExtractError::Other(_)));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn suggest_output_avoids_existing_folder() {
        let state = temp_dir("suggest").join("state");
        fs::create_dir_all(state.join("game").join("CUSA35792-base")).unwrap();
        fs::write(state.join("game").join("CUSA35792-base").join("eboot.bin"), b"x").unwrap();
        let p = suggest_output_dir(&state);
        assert_eq!(p.file_name().unwrap().to_string_lossy(), "CUSA35792-base-2");
        let _ = fs::remove_dir_all(state.parent().unwrap());
    }

    #[test]
    fn handle_cancel_and_slot_are_exclusive() {
        let h = ExtractHandle::new();
        assert!(h.try_begin("x"));
        assert!(!h.try_begin("y"));
        assert!(h.is_running());
        assert!(h.request_cancel());
        assert!(h.snapshot().cancel_requested);
        h.finish("cancelled", "stopped".into());
        assert!(!h.is_running());
        assert!(!h.request_cancel());
        assert!(h.try_begin("z"));
        h.finish("failed", "err".into());
    }
}
