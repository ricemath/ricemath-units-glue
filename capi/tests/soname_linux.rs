//! Given the built shared library on Linux, when its SONAME is read and a small program is linked
//! with its full path, then the SONAME is lib<name>.so and the program records only the short name.
#![cfg(target_os = "linux")]

use std::path::PathBuf;
use std::process::Command;

const SONAME: &str = "libricemath_units_glue_capi.so";

/// The shared library that cargo built next to this test: the newest file of that name under the
/// `target` folder above the test executable.
fn shared_library() -> PathBuf {
    let exe = std::env::current_exe().expect("test executable path");
    let target = exe
        .ancestors()
        .find(|p| p.file_name().is_some_and(|n| n == "target"))
        .expect("target folder above the test executable");
    let mut found: Vec<(std::time::SystemTime, PathBuf)> = Vec::new();
    collect(target, &mut found);
    found
        .into_iter()
        .max_by_key(|(time, _)| *time)
        .map(|(_, path)| path)
        .expect("built shared library")
}

fn collect(dir: &std::path::Path, found: &mut Vec<(std::time::SystemTime, PathBuf)>) {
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
                .unwrap_or(std::time::UNIX_EPOCH);
            found.push((time, path));
        }
    }
}

fn run(cmd: &mut Command) -> String {
    let out = cmd.output().expect("run tool");
    assert!(out.status.success(), "tool failed: {cmd:?}");
    String::from_utf8(out.stdout).expect("utf-8 output")
}

/// The `Library soname:` line of `readelf -d`, without the brackets.
fn soname_of(file: &PathBuf) -> String {
    let text = run(Command::new("readelf").arg("-d").arg(file));
    text.lines()
        .find_map(|l| l.split("Library soname: [").nth(1))
        .and_then(|rest| rest.split(']').next())
        .expect("SONAME entry")
        .to_string()
}

#[test]
fn library_has_short_soname() {
    assert_eq!(soname_of(&shared_library()), SONAME);
}

#[test]
fn program_linked_by_full_path_records_only_short_name() {
    let lib = shared_library();
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("soname-linux");
    std::fs::create_dir_all(&dir).expect("create folder");
    let src = dir.join("main.c");
    std::fs::write(&src, "int main(void) { return 0; }\n").expect("write source");
    let bin = dir.join("linked-by-path");
    // --no-as-needed keeps the library in NEEDED even though the program calls none of its functions.
    run(Command::new("cc")
        .arg(&src)
        .arg("-Wl,--no-as-needed")
        .arg(&lib)
        .arg("-o")
        .arg(&bin));
    let needed: Vec<String> = run(Command::new("readelf").arg("-d").arg(&bin))
        .lines()
        .filter(|l| l.contains("(NEEDED)"))
        .filter_map(|l| l.split('[').nth(1).and_then(|r| r.split(']').next()))
        .map(str::to_string)
        .collect();
    assert!(needed.iter().any(|n| n == SONAME), "NEEDED is {needed:?}");
    assert!(
        needed.iter().all(|n| !n.contains('/')),
        "a NEEDED entry holds a path: {needed:?}"
    );
}
