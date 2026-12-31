#![cfg(unix)]

//! Tests of the Ada `AUnit` step in `tools/gate.sh`: the step is cut out of the script and run in bash
//! with stub `gprbuild`, `gprls` and `test_runner` programs, so no Ada toolchain is needed.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

const START: &str = "step \"Ada: AUnit tests for Float and Long_Float\"";
const END: &str = "else ada_missing gprbuild; fi";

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
         step() {{ printf '\\n== %s\\n' \"$*\"; }}\nada_missing() {{ printf 'MISSING TOOL: %s\\n' \"$1\"; exit 1; }}\n\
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
fn missing_gprbuild_exits_one_and_names_tool() {
    // Given no gprbuild, when the step runs, then it exits 1 and names the missing tool.
    let dir = bin_dir("nogprbuild", false, false, "");
    let Some((code, text)) = run_step(&dir, &dir.join("obj")) else {
        return;
    };
    assert_eq!(code, 1, "{text}");
    assert!(text.contains("MISSING TOOL: gprbuild"), "{text}");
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

#[test]
fn startup_reports_all_missing_tools_before_steps() {
    // Given an empty PATH, when the startup check runs, then it exits 1 and names all missing tools.
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate.sh");
    if !path.exists() {
        return;
    }
    let gate = fs::read_to_string(path).expect("read gate");
    let start = gate.find("require_tools() {").expect("startup function");
    let end = gate
        .find("\n# A review names")
        .expect("end of startup check");
    let dir = bin_dir("startup", false, false, "");
    let script = format!("set -eu\nJS_TOOLS=\"$PATH\"\n{}", &gate[start..end]);
    let output = Command::new("/bin/bash")
        .args(["-c", &script])
        .env("PATH", &dir)
        .output()
        .expect("run startup check");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.status.code(), Some(1), "{text}");
    for tool in [
        "gcc",
        "maturin",
        "gnatcheck",
        "soffice",
        "unopkg",
        "python3",
    ] {
        assert!(text.contains(&format!("MISSING TOOL: {tool}\n")), "{text}");
    }
    assert!(!text.contains("GATE GREEN"), "{text}");
    assert!(!text.contains("== "), "{text}");
}
