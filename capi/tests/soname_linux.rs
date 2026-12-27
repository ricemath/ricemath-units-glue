//! Given the built shared library on Linux, when its SONAME is read and a small program is linked
//! with its full path, then the SONAME is lib<name>.so and the program records only the short name.
#![cfg(target_os = "linux")]

use std::path::PathBuf;
use std::process::Command;

const SONAME: &str = "libricemath_units_glue_capi.so";

/// The shared library sits in the target profile folder, one level above the test executable's `deps`.
fn shared_library() -> PathBuf {
    let exe = std::env::current_exe().expect("test executable path");
    let profile = exe
        .parent()
        .and_then(|deps| deps.parent())
        .expect("target profile folder");
    let path = profile.join(SONAME);
    assert!(path.is_file(), "missing shared library {}", path.display());
    path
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
    run(Command::new("cc").arg(&src).arg(&lib).arg("-o").arg(&bin));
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
