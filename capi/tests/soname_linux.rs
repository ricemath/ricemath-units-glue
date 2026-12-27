//! Given the built shared library on Linux, when its SONAME is read and a small program is linked
//! with its full path, then the SONAME is lib<name>.so and the program records only the short name.
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const SONAME: &str = "libricemath_units_glue_capi.so";

/// The value, or the test fails with `what` when there is none.
fn must<T: Default, E: core::fmt::Debug>(r: Result<T, E>, what: &str) -> T {
    assert!(r.is_ok(), "{what}: {:?}", r.as_ref().err());
    r.unwrap_or_default()
}

/// The value, or the test fails with `what` when there is none.
fn some<T: Default>(o: Option<T>, what: &str) -> T {
    assert!(o.is_some(), "{what}");
    o.unwrap_or_default()
}

/// The shared library that cargo built for this test: the newest file of that name under the
/// `target` folder above the test executable.
fn shared_library() -> PathBuf {
    let exe = must(std::env::current_exe(), "test executable path");
    let target = some(
        exe.ancestors()
            .find(|p| p.file_name().is_some_and(|n| n == "target")),
        "target folder above the test executable",
    );
    let mut found: Vec<(SystemTime, PathBuf)> = Vec::new();
    collect(target, &mut found);
    let newest = found.into_iter().max_by_key(|(time, _)| *time);
    some(newest, "built shared library").1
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

fn run(cmd: &mut Command) -> String {
    let out = must(cmd.output(), "run tool");
    assert!(out.status.success(), "tool failed: {cmd:?}");
    must(String::from_utf8(out.stdout), "utf-8 output")
}

/// The `Library soname:` entry of `readelf -d`, without the brackets.
fn soname_of(file: &Path) -> String {
    let text = run(Command::new("readelf").arg("-d").arg(file));
    let entry = text
        .lines()
        .find_map(|l| l.split("Library soname: [").nth(1))
        .and_then(|rest| rest.split(']').next());
    some(entry, "SONAME entry").to_string()
}

#[test]
fn library_has_short_soname() {
    assert_eq!(soname_of(&shared_library()), SONAME);
}

#[test]
fn program_linked_by_full_path_records_only_short_name() {
    let lib = shared_library();
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("soname-linux");
    must(std::fs::create_dir_all(&dir), "create folder");
    let src = dir.join("main.c");
    must(
        std::fs::write(&src, "int main(void) { return 0; }\n"),
        "write source",
    );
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
