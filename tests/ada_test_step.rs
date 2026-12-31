#![cfg(unix)]

//! Tests of the Ada `AUnit` step in `tools/gate.sh`: the step is cut out of the script and run in bash
//! with stub `gprbuild`, `gprls` and `test_runner` programs, so no Ada toolchain is needed.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

const START: &str = "step \"Ada: AUnit tests for Float and Long_Float\"";
const END: &str = "else ada_skip \"gprbuild with AUnit\"; fi";

/// Returns the Ada step, or `None` when `tools/gate.sh` is not there (the unpacked crate package
/// does not ship the gate script; the step is then tested only in the checkout).
fn gate_step() -> Option<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate.sh");
    if !path.exists() {
        return None;
    }
    let gate = fs::read_to_string(path).expect("read tools/gate.sh");
    let start = gate.find(START).expect("Ada AUnit step start");
    let end = start + gate[start..].find(END).expect("Ada AUnit step end") + END.len();
    Some(gate[start..end].to_string())
}

fn stub(dir: &Path, name: &str, body: &str) {
    let path = dir.join(name);
    fs::write(&path, format!("#!/bin/bash\n{body}\n")).expect("write stub");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("chmod stub");
}

/// Makes a fresh folder holding the stubs; `gprbuild` and `gprls` are present only when asked.
fn bin_dir(tag: &str, with_gprbuild: bool, aunit_ok: bool, build_body: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ada_step_{tag}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create stub folder");
    if with_gprbuild {
        stub(&dir, "gprbuild", build_body);
        stub(&dir, "gprls", if aunit_ok { "exit 0" } else { "exit 4" });
        stub(&dir, "test_runner", "echo RUNNER-RAN");
    }
    dir
}

/// Runs the step in bash with `path_dir` as the only folder on PATH; returns (status, output).
fn run_step(path_dir: &Path, obj: &Path) -> Option<(i32, String)> {
    let step = gate_step()?;
    let script = format!(
        "set -euo pipefail\nfail() {{ printf 'gate: ERROR: %s\\n' \"$*\" >&2; exit 1; }}\n\
         step() {{ printf '\\n== %s\\n' \"$*\"; }}\nada_skip() {{ printf 'SKIPPED: %s\\n' \"$1\"; }}\n\
         ada_obj='{}'\n{}\n",
        obj.display(),
        step
    );
    let out = Command::new("/bin/bash")
        .arg("-c")
        .arg(&script)
        .env("PATH", path_dir)
        .output()
        .expect("run bash");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    Some((out.status.code().unwrap_or(-1), text))
}

#[test]
fn syntax_error_fails_with_compiler_message_and_no_skip() {
    // Given a syntax error in an Ada test source with gprbuild and AUnit present,
    // when the step runs, then it exits non-zero, shows the compiler message, and prints no SKIPPED line.
    let dir = bin_dir(
        "syntax",
        true,
        true,
        "echo 'ada/tests/test_float.adb:12:05: error: \"begni\" is not a valid statement' >&2; exit 1",
    );
    let Some((code, text)) = run_step(&dir, &dir.join("obj")) else {
        return;
    };
    assert_ne!(code, 0, "{text}");
    assert!(text.contains("test_float.adb:12:05: error"), "{text}");
    assert!(!text.contains("SKIPPED"), "{text}");
    assert!(!text.contains("RUNNER-RAN"), "{text}");
}

#[test]
fn missing_aunit_exits_one_and_names_aunit() {
    // Given gprbuild installed and no AUnit, when the step runs, then it exits 1 and the message names AUnit.
    let dir = bin_dir("noaunit", true, false, "exit 0");
    let Some((code, text)) = run_step(&dir, &dir.join("obj")) else {
        return;
    };
    assert_eq!(code, 1, "{text}");
    assert!(text.contains("AUnit"), "{text}");
    assert!(!text.contains("RUNNER-RAN"), "{text}");
}

#[test]
fn missing_gprbuild_prints_the_skip_line_and_continues() {
    // Given no gprbuild, when the step runs, then it prints the same SKIPPED line as before and exits 0.
    let dir = bin_dir("nogprbuild", false, false, "");
    let Some((code, text)) = run_step(&dir, &dir.join("obj")) else {
        return;
    };
    assert_eq!(code, 0, "{text}");
    assert!(text.contains("SKIPPED: gprbuild with AUnit"), "{text}");
}

#[test]
fn good_build_runs_the_test_runner() {
    // Given gprbuild and AUnit present and a clean build, when the step runs, then the test runner runs.
    let dir = bin_dir("good", true, true, "exit 0");
    let obj = dir.join("obj");
    fs::create_dir_all(obj.join("tests")).expect("obj folder");
    fs::copy(dir.join("test_runner"), obj.join("tests/test_runner")).expect("copy runner");
    let Some((code, text)) = run_step(&dir, &obj) else {
        return;
    };
    assert_eq!(code, 0, "{text}");
    assert!(text.contains("RUNNER-RAN"), "{text}");
}
