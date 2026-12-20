// Unicorn Overlord Europe (CUSA35792) launcher — pure-Rust backend + embedded heraldic web UI.
mod app;
mod json;
mod sha256;

use app::App;
use json::Json;
use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const INDEX: &str = include_str!("../../launcher/web/index.html");
const STYLE: &str = include_str!("../../launcher/web/style.css");
const APPJS: &str = include_str!("../../launcher/web/app.js");

struct Args {
    port: u16,
    no_open: bool,
    game: Option<String>,
    state_dir: Option<String>,
    probe: Option<String>,
    root: Option<String>,
    serve_seconds: f64,
    autolaunch: bool,
}

fn parse_args() -> Args {
    let mut a = Args { port: 0, no_open: false, game: None, state_dir: None, probe: None, root: None, serve_seconds: 0.0, autolaunch: false };
    let av: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < av.len() {
        let next = |i: &mut usize| -> String { *i += 1; av.get(*i).cloned().unwrap_or_default() };
        match av[i].as_str() {
            "--port" => a.port = next(&mut i).parse().unwrap_or(0),
            "--no-open" => a.no_open = true,
            "--game" => a.game = Some(next(&mut i)),
            "--state-dir" | "--data-dir" => a.state_dir = Some(next(&mut i)),
            "--probe" => a.probe = Some(next(&mut i)),
            "--root" => a.root = Some(next(&mut i)),
            "--serve-seconds" => a.serve_seconds = next(&mut i).parse().unwrap_or(0.0),
            "--autolaunch" => a.autolaunch = true,
            "--help" | "-h" => {
                println!("Unicorn Overlord EU launcher (Rust)\nUsage: uo-eu-launcher.exe [--port N] [--no-open] [--game DIR] [--state-dir DIR] [--probe EXE] [--root DIR] [--serve-seconds S] [--autolaunch]");
                std::process::exit(0);
            }
            _ => {}
        }
        i += 1;
    }
    a
}

fn detect_root(explicit: &Option<String>) -> PathBuf {
    if let Some(r) = explicit { return PathBuf::from(r); }
    let exe = std::env::current_exe().ok();
    if let Some(exe) = &exe {
        if let Some(dir) = exe.parent() {
            if dir.join("upstream").join("out").join("vwport.exe").is_file() || dir.join("runner").join("uo-runner.exe").is_file() || dir.join("reference").is_dir() {
                return dir.to_path_buf();
            }
            if let Ok(cwd) = std::env::current_dir() {
                if cwd.join("upstream").join("out").join("vwport.exe").is_file() { return cwd; }
            }
            // development: launcher-rs/target/release/uo-eu-launcher.exe -> workspace root
            let mut p = dir.to_path_buf();
            for _ in 0..5 { if p.join("upstream").join("out").join("vwport.exe").is_file() { return p; } if !p.pop() { break; } }
            return dir.to_path_buf();
        }
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

fn detect_state_dir(explicit: &Option<String>, root: &PathBuf) -> PathBuf {
    if let Some(d) = explicit { return PathBuf::from(d); }
    if let Ok(d) = std::env::var("RECOMPLAUNCHER_DATA") { if !d.is_empty() { return PathBuf::from(d); } }
    root.join("launcher").join("data")
}

fn json_response(stream: &mut TcpStream, code: u16, body: &str, ctype: &str) {
    let reason = match code { 200 => "OK", 400 => "Bad Request", 403 => "Forbidden", 404 => "Not Found", 409 => "Conflict", 413 => "Payload Too Large", _ => "Error" };
    let head = format!("HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n", code, reason, ctype, body.len());
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body.as_bytes());
}

const MAX_BODY: usize = 64 * 1024;

fn read_request(stream: &mut TcpStream) -> Option<(String, String, Vec<u8>, BTreeMap<String, String>)> {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 4096];
    loop {
        match stream.read(&mut tmp) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&tmp[..n]);
                if buf.windows(4).any(|w| w == b"\r\n\r\n") { break; }
                if buf.len() > 256 * 1024 { break; }
            }
            Err(_) => break,
        }
    }
    let text = String::from_utf8_lossy(&buf).to_string();
    let (head, rest) = text.split_once("\r\n\r\n")?;
    let mut lines = head.lines();
    let req = lines.next()?.split_whitespace().collect::<Vec<_>>();
    if req.len() < 2 { return None; }
    let method = req[0].to_string();
    let path = req[1].split('?').next().unwrap_or("/").to_string();
    let mut clen = 0usize;
    let mut headers: BTreeMap<String, String> = BTreeMap::new();
    for l in lines {
        if let Some((k, v)) = l.split_once(':') {
            let key = k.trim().to_ascii_lowercase();
            let val = v.trim().to_string();
            if key == "content-length" { clen = val.parse().unwrap_or(0); }
            headers.insert(key, val);
        }
    }
    // Bound the request body: all launcher JSON payloads are well under 2 KB.
    clen = clen.min(MAX_BODY);
    let mut body = rest.as_bytes().to_vec();
    while body.len() < clen {
        match stream.read(&mut tmp) {
            Ok(0) => break,
            Ok(n) => body.extend_from_slice(&tmp[..n]),
            Err(_) => break,
        }
    }
    if body.len() > clen { body.truncate(clen); }
    Some((method, path, body, headers))
}

fn parse_map(body: &[u8]) -> Option<BTreeMap<String, String>> {
    let text = std::str::from_utf8(body).ok()?;
    let j = json::parse(text).ok()?;
    let mut out = BTreeMap::new();
    if let Json::Obj(m) = j {
        let src = match m.get("settings") { Some(Json::Obj(s)) => s.clone(), _ => m };
        for (k, v) in src {
            let s = match v {
                Json::Str(s) => s,
                Json::Bool(b) => if b { "1".into() } else { "0".into() },
                Json::Num(n) => if n.fract() == 0.0 { format!("{}", n as i64) } else { format!("{}", n) },
                _ => continue,
            };
            out.insert(k, s);
        }
    }
    Some(out)
}

fn body_path(body: &[u8]) -> String {
    if let Ok(text) = std::str::from_utf8(body) {
        if let Ok(j) = json::parse(text) {
            if let Some(p) = j.get("path").and_then(|x| x.as_str()) { return p.to_string(); }
        }
    }
    String::new()
}

fn windows_exe(rel: &str, fallback: &str) -> PathBuf {
    let base = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    let p = PathBuf::from(base).join(rel);
    if p.is_file() { p } else { PathBuf::from(fallback) }
}

fn pick_folder(initial: &str) -> String {
    let script = format!(
        "Add-Type -AssemblyName System.Windows.Forms; $d = New-Object System.Windows.Forms.FolderBrowserDialog; $d.Description = 'Unicorn Overlord Europe (CUSA35792) dump folder'; if (Test-Path -LiteralPath '{}') {{ $d.SelectedPath = '{}' }}; $r = $d.ShowDialog(); if ($r -eq [System.Windows.Forms.DialogResult]::OK) {{ [Console]::Out.Write($d.SelectedPath) }}",
        initial.replace('\'', "''"), initial.replace('\'', "''"));
    let mut cmd = Command::new(windows_exe(r"System32\WindowsPowerShell\v1.0\powershell.exe", "powershell.exe"));
    cmd.args(["-NoProfile", "-STA", "-Command", &script]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    match cmd.output() {
        Ok(o) if o.status.success() => {
            let p = String::from_utf8_lossy(&o.stdout).trim().to_string();
            if p.is_empty() { "{\"ok\":false,\"path\":\"\"}".into() }
            else { let mut m = BTreeMap::new(); m.insert("ok".into(), Json::Bool(true)); m.insert("path".into(), Json::Str(p)); m.insert("error".into(), Json::Null); Json::Obj(m).stringify() }
        }
        Ok(o) => {
            let msg = String::from_utf8_lossy(&o.stderr).trim().to_string();
            let mut m = BTreeMap::new(); m.insert("ok".into(), Json::Bool(false)); m.insert("path".into(), Json::str("")); m.insert("error".into(), Json::Str(format!("Folder dialog unavailable: {}", msg))); Json::Obj(m).stringify()
        }
        Err(e) => format!("{{\"ok\":false,\"path\":\"\",\"error\":\"Folder dialog unavailable: {}\"}}", e.to_string().replace('"', "'")),
    }
}

fn handle(app: &Arc<App>, mut stream: TcpStream, port: u16) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let Some((method, path, body, headers)) = read_request(&mut stream) else { return; };
    // Only accept requests addressed to this local loopback origin (blocks DNS rebinding/remote Host).
    let allowed_hosts = [format!("127.0.0.1:{}", port), format!("localhost:{}", port)];
    let host_ok = headers.get("host").map(|h| { let h = h.trim().to_ascii_lowercase(); allowed_hosts.iter().any(|a| *a == h) }).unwrap_or(false);
    if !host_ok {
        json_response(&mut stream, 403, "{\"ok\":false,\"error\":\"forbidden host\"}", "application/json; charset=utf-8");
        return;
    }
    if method == "POST" {
        let origins = [format!("http://127.0.0.1:{}", port), format!("http://localhost:{}", port)];
        let origin_ok = match headers.get("origin") {
            None => true,
            Some(o) => origins.iter().any(|a| a == o.trim()),
        };
        let referer_ok = match headers.get("referer") {
            None => true,
            Some(r) => origins.iter().any(|a| r.trim() == a || r.trim().starts_with(&format!("{}/", a))),
        };
        if !origin_ok || !referer_ok {
            json_response(&mut stream, 403, "{\"ok\":false,\"error\":\"forbidden origin\"}", "application/json; charset=utf-8");
            return;
        }
    }
    if method == "GET" || method == "HEAD" {
        match path.as_str() {
            "/" | "/index.html" => { json_response(&mut stream, 200, INDEX, "text/html; charset=utf-8"); return; }
            "/style.css" => { json_response(&mut stream, 200, STYLE, "text/css; charset=utf-8"); return; }
            "/app.js" => { json_response(&mut stream, 200, APPJS, "text/javascript; charset=utf-8"); return; }
            "/api/status" => { json_response(&mut stream, 200, &app.status().stringify(), "application/json; charset=utf-8"); return; }
            "/api/logs" => {
                let (src, lines) = app.current_log();
                let mut m = BTreeMap::new();
                m.insert("ok".into(), Json::Bool(true));
                m.insert("source".into(), src.map(Json::Str).unwrap_or(Json::Null));
                m.insert("lines".into(), Json::Arr(lines.into_iter().map(Json::Str).collect()));
                json_response(&mut stream, 200, &Json::Obj(m).stringify(), "application/json; charset=utf-8"); return;
            }
            "/media/hero" | "/media/hero.png" => {
                if let Ok(bytes) = fs::read(app.root.join("docs").join("evidence").join("eu-boot-04-title.png")) {
                    let head = format!("HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n", bytes.len());
                    let _ = stream.write_all(head.as_bytes()); let _ = stream.write_all(&bytes); return;
                }
                json_response(&mut stream, 404, "{\"ok\":false,\"error\":\"no screenshot\"}", "application/json; charset=utf-8"); return;
            }
            _ => { json_response(&mut stream, 404, "{\"ok\":false,\"error\":\"not found\"}", "application/json; charset=utf-8"); return; }
        }
    }
    if method == "POST" {
        let need_body = !matches!(path.as_str(), "/api/reset-settings" | "/api/pick-folder");
        let parsed = if need_body { parse_map(&body) } else { Some(BTreeMap::new()) };
        if need_body && parsed.is_none() { json_response(&mut stream, 400, "{\"ok\":false,\"error\":\"invalid JSON body\"}", "application/json; charset=utf-8"); return; }
        match path.as_str() {
            "/api/validate" => {
                let ident = app.validate_game_cached(&body_path(&body), true);
                let ok = matches!(ident.get("ok"), Some(Json::Bool(true)));
                let mut m = BTreeMap::new(); m.insert("ok".into(), Json::Bool(ok)); m.insert("identity".into(), ident);
                json_response(&mut stream, 200, &Json::Obj(m).stringify(), "application/json; charset=utf-8");
            }
            "/api/game-path" => {
                let ident = app.set_game_dir(&body_path(&body));
                let ok = matches!(ident.get("ok"), Some(Json::Bool(true)));
                let mut m = BTreeMap::new(); m.insert("ok".into(), Json::Bool(ok)); m.insert("identity".into(), ident); m.insert("status".into(), app.status());
                json_response(&mut stream, 200, &Json::Obj(m).stringify(), "application/json; charset=utf-8");
            }
            "/api/pick-folder" => {
                let game = app.game_dir.lock().unwrap().clone();
                json_response(&mut stream, 200, &pick_folder(&game), "application/json; charset=utf-8");
            }
            "/api/settings" => {
                let map = parse_map(&body).unwrap_or_default();
                let res = app.save_settings(&map);
                let ok = matches!(res.get("ok"), Some(Json::Bool(true)));
                json_response(&mut stream, if ok { 200 } else { 400 }, &res.stringify(), "application/json; charset=utf-8");
            }
            "/api/reset-settings" => { json_response(&mut stream, 200, &app.reset_settings().stringify(), "application/json; charset=utf-8"); }
            "/api/launch" => {
                let res = app.launch();
                let ok = matches!(res.get("ok"), Some(Json::Bool(true)));
                json_response(&mut stream, if ok { 200 } else { 409 }, &res.stringify(), "application/json; charset=utf-8");
            }
            "/api/stop" => {
                let res = app.stop();
                let ok = matches!(res.get("ok"), Some(Json::Bool(true)));
                json_response(&mut stream, if ok { 200 } else { 409 }, &res.stringify(), "application/json; charset=utf-8");
            }
            _ => { json_response(&mut stream, 404, "{\"ok\":false,\"error\":\"not found\"}", "application/json; charset=utf-8"); }
        }
        return;
    }
    json_response(&mut stream, 404, "{\"ok\":false,\"error\":\"not found\"}", "application/json; charset=utf-8");
}

fn open_window(url: &str) {
    let bases = [std::env::var("ProgramFiles(x86)").unwrap_or_else(|_| r"C:\Program Files (x86)".into()),
                 std::env::var("ProgramFiles").unwrap_or_else(|_| r"C:\Program Files".into()),
                 std::env::var("LocalAppData").unwrap_or_default()];
    for base in bases {
        if base.is_empty() { continue; }
        for rel in [r"Microsoft\Edge\Application\msedge.exe", r"Google\Chrome\Application\chrome.exe"] {
            let exe = PathBuf::from(&base).join(rel);
            if exe.is_file() {
                let mut cmd = Command::new(exe);
                cmd.args([format!("--app={}", url), "--window-size=1300,900".into()]);
                if cmd.spawn().is_ok() { return; }
            }
        }
    }
    let _ = Command::new(windows_exe(r"System32\cmd.exe", "cmd")).args(["/C", "start", "", url]).spawn();
}

fn main() {
    let args = parse_args();
    let root = detect_root(&args.root);
    let state = detect_state_dir(&args.state_dir, &root);
    let app = Arc::new(App::new(root, state, args.probe.clone()));
    if let Some(g) = &args.game { let _ = app.set_game_dir(g); }
    if args.autolaunch {
        let res = app.launch();
        if !matches!(res.get("ok"), Some(Json::Bool(true))) {
            eprintln!("{}", res.get("error").and_then(|x| x.as_str()).unwrap_or("launch failed"));
            std::process::exit(1);
        }
        while app.is_running() { thread::sleep(Duration::from_millis(200)); }
        std::process::exit(app.exit_code.lock().unwrap().unwrap_or(0));
    }
    let listener = match TcpListener::bind(("127.0.0.1", args.port)) {
        Ok(l) => l, Err(e) => { eprintln!("Could not bind 127.0.0.1: {}", e); std::process::exit(1); }
    };
    let port = listener.local_addr().map(|a| a.port()).unwrap_or(args.port);
    let url = format!("http://127.0.0.1:{}/", port);
    println!("Unicorn Overlord EU launcher: {}", url);
    if !args.no_open { open_window(&url); }
    let start = Instant::now();
    let lim = if args.serve_seconds > 0.0 { Some(Duration::from_secs_f64(args.serve_seconds)) } else { None };
    let _ = listener.set_nonblocking(true);
    loop {
        if let Some(lim) = lim { if start.elapsed() >= lim { break; } }
        match listener.accept() {
            Ok((s, _)) => { let _ = s.set_nonblocking(false); let a = app.clone(); thread::spawn(move || handle(&a, s, port)); }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => thread::sleep(Duration::from_millis(20)),
            Err(_) => thread::sleep(Duration::from_millis(20)),
        }
    }
    let _ = app.stop();
    let _ = SystemTime::now().duration_since(UNIX_EPOCH);
}
