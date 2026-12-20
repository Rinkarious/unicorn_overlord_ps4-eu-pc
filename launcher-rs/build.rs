// Compiles the launcher's Windows resource script (the generated .ico + version info) and
// links it into UO-EU-Launcher.exe. No extra crates: rc.exe is discovered from the Windows
// SDK (or RC=...), with windres as a fallback on GNU targets.
use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

fn find_rc() -> Option<PathBuf> {
    if let Ok(rc) = env::var("RC") {
        let p = PathBuf::from(rc);
        if p.is_file() {
            return Some(p);
        }
    }
    if let Ok(out) = Command::new("where").arg("rc.exe").output() {
        if out.status.success() {
            if let Some(line) = String::from_utf8_lossy(&out.stdout).lines().next() {
                let p = PathBuf::from(line.trim());
                if p.is_file() {
                    return Some(p);
                }
            }
        }
    }
    let kits = env::var("ProgramFiles(x86)")
        .unwrap_or_else(|_| r"C:\Program Files (x86)".into());
    let bin = PathBuf::from(kits).join("Windows Kits").join("10").join("bin");
    let mut versions: Vec<PathBuf> = std::fs::read_dir(&bin)
        .ok()?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_dir())
        .collect();
    versions.sort();
    versions.reverse();
    for v in versions {
        for arch in ["x64", "x86", "arm64"] {
            let p = v.join(arch).join("rc.exe");
            if p.is_file() {
                return Some(p);
            }
        }
    }
    None
}

fn main() {
    println!("cargo:rerun-if-changed=assets/icon/launcher.ico");
    println!("cargo:rerun-if-changed=assets/icon/launcher.rc");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let res = out_dir.join("launcher.res");
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let asset_dir = manifest_dir.join("assets").join("icon");

    let status = if let Some(rc) = find_rc() {
        Command::new(rc)
            .current_dir(&asset_dir)
            .arg("/nologo")
            .arg("/fo")
            .arg(&res)
            .arg("launcher.rc")
            .status()
    } else {
        // GNU toolchain fallback.
        Command::new("windres")
            .current_dir(&asset_dir)
            .arg("launcher.rc")
            .arg("-O")
            .arg("coff")
            .arg("-o")
            .arg(&res)
            .status()
    };
    match status {
        Ok(s) if s.success() => {
            println!("cargo:rustc-link-arg-bins={}", res.display());
        }
        Ok(s) => panic!("resource compiler failed with status {s}"),
        Err(e) => panic!("could not run resource compiler (set RC=...): {e}"),
    }
    // Keep the path referenced so Windows builds rerun the resource step when it changes.
    let _ = Path::new("assets/icon/launcher.rc");
}
