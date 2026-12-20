// Unicorn Overlord Europe (CUSA35792) launcher — native Rust desktop app (eframe/egui).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod app;
mod extract;
mod gui;
mod json;
mod sha256;

use app::App;
use eframe::egui;
use std::path::PathBuf;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

struct Args {
    game: Option<String>,
    state_dir: Option<String>,
    probe: Option<String>,
    root: Option<String>,
    autolaunch: bool,
    base_pkg: Option<String>,
    update_pkg: Option<String>,
    output_dir: Option<String>,
    prepare_from_pkg: bool,
    page: Option<String>,
    screenshot: Option<String>,
    scroll: f32,
    window_size: Option<(f32, f32)>,
}

fn parse_size(s: &str) -> Option<(f32, f32)> {
    let (w, h) = s.split_once(['x', 'X'])?;
    Some((w.trim().parse().ok()?, h.trim().parse().ok()?))
}

fn parse_args() -> Args {
    let mut a = Args {
        game: None,
        state_dir: None,
        probe: None,
        root: None,
        autolaunch: false,
        base_pkg: None,
        update_pkg: None,
        output_dir: None,
        prepare_from_pkg: false,
        page: None,
        screenshot: None,
        scroll: 0.0,
        window_size: None,
    };
    let av: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < av.len() {
        let (key, inline): (&str, Option<String>) = match av[i].split_once('=') {
            Some((k, v)) if k.starts_with("--") => (k, Some(v.to_string())),
            _ => (av[i].as_str(), None),
        };
        let take = |i: &mut usize| -> String {
            if let Some(v) = &inline { v.clone() } else { *i += 1; av.get(*i).cloned().unwrap_or_default() }
        };
        match key {
            "--no-open" | "--port" | "--serve-seconds" => {} // accepted for compatibility with old shortcuts
            "--game" => a.game = Some(take(&mut i)),
            "--state-dir" | "--data-dir" => a.state_dir = Some(take(&mut i)),
            "--probe" => a.probe = Some(take(&mut i)),
            "--root" => a.root = Some(take(&mut i)),
            "--autolaunch" => a.autolaunch = true,
            "--base-pkg" => a.base_pkg = Some(take(&mut i)),
            "--update-pkg" => a.update_pkg = Some(take(&mut i)),
            "--output-dir" => a.output_dir = Some(take(&mut i)),
            "--prepare-from-pkg" | "--prepare" => a.prepare_from_pkg = true,
            "--page" => a.page = Some(take(&mut i)),
            "--screenshot" => a.screenshot = Some(take(&mut i)),
            "--scroll" => a.scroll = take(&mut i).parse().unwrap_or(0.0),
            "--window-size" => a.window_size = parse_size(&take(&mut i)),
            "--help" | "-h" => {
                println!("Unicorn Overlord Europe launcher (native Rust desktop app)\n\nUsage:\n  UO-EU-Launcher.exe [--game DIR] [--state-dir DIR] [--root DIR] [--probe EXE]\n                     [--page play|setup|settings|controls|logs|about] [--window-size 1280x820]\n  UO-EU-Launcher.exe --prepare-from-pkg --base-pkg=<file.pkg> --update-pkg=<file.pkg> [--output-dir DIR] [--state-dir DIR]\n  UO-EU-Launcher.exe --base-pkg=<file.pkg> --update-pkg=<file.pkg> --autolaunch [--state-dir DIR]\n\n--prepare-from-pkg extracts the base PKG, merges the update PKG, validates Europe v01.05\nand exits (used by RecompLauncher Easy Setup). With --autolaunch the launcher extracts\nif needed and starts the game headlessly until it exits. No web server or browser is used.");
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
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            if dir.join("upstream").join("out").join("vwport.exe").is_file() || dir.join("runner").join("uo-runner.exe").is_file() || dir.join("third_party").join("orbis").join("orbis.exe").is_file() || dir.join("tools").join("orbis").join("orbis.exe").is_file() {
                return dir.to_path_buf();
            }
            if let Ok(cwd) = std::env::current_dir() {
                if cwd.join("upstream").join("out").join("vwport.exe").is_file() { return cwd; }
            }
            // development: launcher-rs/target/release/uo-eu-launcher.exe -> workspace root
            let mut p = dir.to_path_buf();
            for _ in 0..5 {
                if p.join("upstream").join("out").join("vwport.exe").is_file() { return p; }
                if !p.pop() { break; }
            }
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

pub(crate) fn windows_exe(rel: &str, fallback: &str) -> PathBuf {
    let base = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    let p = PathBuf::from(base).join(rel);
    if p.is_file() { p } else { PathBuf::from(fallback) }
}

fn load_icon() -> egui::IconData {
    let img = image::load_from_memory(include_bytes!("../assets/img/icon.png")).ok().map(|i| i.to_rgba8());
    match img {
        Some(rgba) => egui::IconData { rgba: rgba.as_raw().clone(), width: rgba.width(), height: rgba.height() },
        None => egui::IconData::default(),
    }
}

fn main() {
    let args = parse_args();
    let root = detect_root(&args.root);
    let state = detect_state_dir(&args.state_dir, &root);
    let app = Arc::new(App::new(root, state, args.probe.clone()));

    let wants_prepare = args.prepare_from_pkg || args.base_pkg.is_some() || args.update_pkg.is_some();
    if wants_prepare {
        if !args.prepare_from_pkg && !args.autolaunch {
            eprintln!("--base-pkg and --update-pkg require --prepare-from-pkg or --autolaunch.");
            std::process::exit(2);
        }
        let out = args.output_dir.clone().unwrap_or_default();
        match extract::prepare_cli(app.clone(), args.base_pkg.as_deref().unwrap_or(""), args.update_pkg.as_deref().unwrap_or(""), &out) {
            Ok(_) => {
                if args.prepare_from_pkg && !args.autolaunch {
                    std::process::exit(0);
                }
            }
            Err(e) => {
                let snap = app.extract.snapshot();
                let start = snap.log_lines.len().saturating_sub(10);
                for line in &snap.log_lines[start..] {
                    eprintln!("{}", line);
                }
                if let Some(id) = e.input_id() {
                    eprintln!("wrong-input {} {}", id, e.message());
                } else {
                    eprintln!("{}", e.message());
                }
                std::process::exit(1);
            }
        }
    }
    if let Some(g) = &args.game { let _ = app.set_game_dir(g); }
    if args.autolaunch {
        let res = app.launch();
        if !matches!(res.get("ok"), Some(json::Json::Bool(true))) {
            eprintln!("{}", res.get("error").and_then(|x| x.as_str()).unwrap_or("launch failed"));
            std::process::exit(1);
        }
        while app.is_running() { thread::sleep(Duration::from_millis(200)); }
        std::process::exit(app.exit_code.lock().unwrap().unwrap_or(0));
    }

    let (vw, vh) = args.window_size.unwrap_or((1280.0, 820.0));
    let viewport = egui::ViewportBuilder::default()
        .with_title("Unicorn Overlord — Europe Launcher")
        .with_app_id("uo-eu-launcher")
        .with_inner_size([vw, vh])
        .with_min_inner_size([1040.0, 700.0])
        .with_icon(Arc::new(load_icon()));
    let options = eframe::NativeOptions {
        viewport,
        centered: true,
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    let ui_opts = gui::UiOptions {
        page: args.page.as_deref().and_then(gui::Page::from_arg).unwrap_or(gui::Page::Play),
        screenshot: args.screenshot.map(PathBuf::from),
        scroll: args.scroll,
    };
    let app_for_gui = app.clone();
    let result = eframe::run_native(
        "Unicorn Overlord — Europe Launcher",
        options,
        Box::new(move |cc| Ok(Box::new(gui::LauncherApp::new(cc, app_for_gui, ui_opts)))),
    );
    if let Err(e) = result {
        eprintln!("Launcher GUI error: {e}");
        std::process::exit(1);
    }
}
