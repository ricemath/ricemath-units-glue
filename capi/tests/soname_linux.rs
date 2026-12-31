//! Given the built shared library on Linux, when its SONAME is read and a small program is linked
//! with its full path, then the SONAME is lib<name>.so and the program records only the short name.
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const SONAME: &str = "libricemath_units_glue_capi.so";

/// Finds the shared library in the Cargo target directory and common profile layouts.
fn shared_library() -> Result<Option<PathBuf>, String> {
    let exe = std::env::current_exe().map_err(|e| format!("test executable path: {e}"))?;
    let mut roots = Vec::new();
    if let Some(target) = std::env::var_os("CARGO_TARGET_DIR") {
        roots.push(PathBuf::from(target));
    }
    if let Some(target) = exe
        .ancestors()
        .find(|p| p.file_name().is_some_and(|n| n == "target"))
    {
        roots.push(target.to_path_buf());
    }
    roots.push(PathBuf::from("target"));
    roots.push(PathBuf::from("release"));

    let target_triple = option_env!("TARGET");
    let mut found: Vec<(SystemTime, PathBuf)> = Vec::new();
    for root in roots {
        collect(&root, &mut found);
        if let Some(triple) = target_triple {
            collect(&root.join(triple), &mut found);
        }
    }
    if let Some((_, path)) = found.into_iter().max_by_key(|(time, _)| *time) {
        return Ok(Some(path));
    }

    let host = host_target();
    let cross_target = std::env::var_os("CARGO_BUILD_TARGET")
        .is_some_and(|target| target.to_string_lossy() != host)
        || exe.ancestors().any(|path| {
            path.file_name().is_some_and(|name| {
                name.to_string_lossy().contains("-unknown-") && name.to_string_lossy() != host
            })
        });
    if cfg!(target_env = "musl") || cross_target {
        let message = format!("SKIPPED: {SONAME} is unavailable for musl or emulated target\n");
        let _ = std::io::Write::write_all(&mut std::io::stdout().lock(), message.as_bytes());
        Ok(None)
    } else {
        Err(format!("no built {SONAME} in Cargo target directories"))
    }
}

fn host_target() -> String {
    let output = Command::new("rustc").arg("-vV").output();
    output
        .ok()
        .filter(|out| out.status.success())
        .and_then(|out| String::from_utf8(out.stdout).ok())
        .and_then(|text| {
            text.lines()
                .find_map(|line| line.strip_prefix("host: ").map(str::to_owned))
        })
        .unwrap_or_default()
}

fn collect(dir: &Path, found: &mut Vec<(SystemTime, PathBuf)>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(&path, found);
        } else if path.file_name().is_some_and(|n| n == SONAME) {
            let time = entry
                .metadata()
                .and_then(|m| m.modified())
                .unwrap_or(UNIX_EPOCH);
            found.push((time, path));
        }
    }
}

/// The standard output of a tool that must succeed.
fn run(cmd: &mut Command) -> Result<String, String> {
    let out = cmd
        .output()
        .map_err(|e| format!("cannot run {cmd:?}: {e}"))?;
    if !out.status.success() {
        return Err(format!("tool failed: {cmd:?}"));
    }
    String::from_utf8(out.stdout).map_err(|e| format!("utf-8 output: {e}"))
}

/// The `Library soname:` entry of `readelf -d`, without the brackets.
fn soname_of(file: &Path) -> Result<String, String> {
    let text = run(Command::new("readelf").arg("-d").arg(file))?;
    text.lines()
        .find_map(|l| l.split("Library soname: [").nth(1))
        .and_then(|rest| rest.split(']').next())
        .map(str::to_string)
        .ok_or_else(|| format!("no SONAME entry in {}", file.display()))
}

#[test]
fn library_has_short_soname() -> Result<(), String> {
    let Some(lib) = shared_library()? else {
        return Ok(());
    };
    let name = soname_of(&lib)?;
    if name == SONAME {
        Ok(())
    } else {
        Err(format!("SONAME is {name}, want {SONAME}"))
    }
}

#[test]
fn program_linked_by_full_path_records_only_short_name() -> Result<(), String> {
    let Some(lib) = shared_library()? else {
        return Ok(());
    };
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("soname-linux");
    std::fs::create_dir_all(&dir).map_err(|e| format!("create folder: {e}"))?;
    let src = dir.join("main.c");
    std::fs::write(&src, "int main(void) { return 0; }\n")
        .map_err(|e| format!("write source: {e}"))?;
    let bin = dir.join("linked-by-path");
    // --no-as-needed keeps the library in NEEDED even though the program calls none of its functions.
    run(Command::new("cc")
        .arg(&src)
        .arg("-Wl,--no-as-needed")
        .arg(&lib)
        .arg("-o")
        .arg(&bin))?;
    let listing = run(Command::new("readelf").arg("-d").arg(&bin))?;
    let needed: Vec<String> = listing
        .lines()
        .filter(|l| l.contains("(NEEDED)"))
        .filter_map(|l| l.split('[').nth(1).and_then(|r| r.split(']').next()))
        .map(str::to_string)
        .collect();
    if !needed.iter().any(|n| n == SONAME) {
        return Err(format!("NEEDED is {needed:?}"));
    }
    if needed.iter().any(|n| n.contains('/')) {
        return Err(format!("a NEEDED entry holds a path: {needed:?}"));
    }
    Ok(())
}
