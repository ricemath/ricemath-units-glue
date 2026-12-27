//! Given the built shared library on Linux, when its SONAME is read and a small program is linked
//! with its full path, then the SONAME is lib<name>.so and the program records only the short name.
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const SONAME: &str = "libricemath_units_glue_capi.so";

/// The shared library that cargo built for this test: the newest file of that name under the
/// `target` folder above the test executable.
fn shared_library() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| format!("test executable path: {e}"))?;
    let target = exe
        .ancestors()
        .find(|p| p.file_name().is_some_and(|n| n == "target"))
        .ok_or("no target folder above the test executable")?;
    let mut found: Vec<(SystemTime, PathBuf)> = Vec::new();
    collect(target, &mut found);
    found
        .into_iter()
        .max_by_key(|(time, _)| *time)
        .map(|(_, path)| path)
        .ok_or_else(|| format!("no built {SONAME} under {}", target.display()))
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
    let lib = shared_library()?;
    let name = soname_of(&lib)?;
    if name == SONAME {
        Ok(())
    } else {
        Err(format!("SONAME is {name}, want {SONAME}"))
    }
}

#[test]
fn program_linked_by_full_path_records_only_short_name() -> Result<(), String> {
    let lib = shared_library()?;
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
