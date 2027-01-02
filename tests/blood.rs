//! Given the native Blood sources, when the repository contract is inspected, then
//! manifests, private arithmetic, fault records and native gate restrictions agree.
use std::fs;
use std::io::Write;
use std::path::Path;

fn absent() -> bool {
    if Path::new(env!("CARGO_MANIFEST_DIR")).join("blood").is_dir() {
        return false;
    }
    let _ = writeln!(
        std::io::stdout(),
        "Blood repository sources are absent from the crate package"
    );
    true
}

fn text(name: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(name))
        .unwrap_or_else(|e| panic!("{name}: {e}"))
}

#[test]
fn workspace_declarations() {
    if absent() {
        return;
    }
    assert_eq!(
        text("blood/workspace.blood").trim(),
        "Workspace { members: [\"units_glue\", \"check\", \"example\", \"bench\"], toolchain: \"0.0.25\" }"
    );
    assert_eq!(
        text("blood/units_glue/package.blood").trim(),
        "Package { name: \"ricemath_units_glue\", version: \"0.1.2\", caps: [] }"
    );
    let check = text("blood/check/package.blood");
    for declaration in [
        "entry: \"check.main\"",
        "deps: [Dep { name: \"ricemath_units_glue\" }]",
        "caps: [.Env, .Fs, .Stdio]",
    ] {
        assert!(check.contains(declaration));
    }
    let ignores = text(".gitignore");
    for pattern in ["blood/.blood/", "blood/*/.blood/"] {
        assert!(ignores.lines().any(|line| line == pattern));
    }
}

#[test]
fn compiler_fault_record() {
    if absent() {
        return;
    }
    let record = text("blood/COMPILER-BUGS.md");
    assert!(record.starts_with("# Blood compiler faults\n\n"));
    assert!(
        record.contains(
            "This file records compiler faults found by the port for Blood developers.\n"
        )
    );
    assert!(record.contains("Each fault section contains a complete reproducer"));
    assert!(!record.contains("<!-- user-page -->"));
    for part in [
        "Smallest complete reproducer",
        "package.blood",
        "Exact commands",
        "blood --version",
        "Operating system and version",
        "Processor architecture",
        "Expected output",
        "Actual output",
        "Workaround",
        "attempted sizes",
    ] {
        assert!(record.contains(part), "missing fault record part: {part}");
    }
}

#[test]
fn native_library_and_gate_guardrails() {
    if absent() {
        return;
    }
    let library = Path::new(env!("CARGO_MANIFEST_DIR")).join("blood/units_glue");
    for entry in fs::read_dir(library).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "blood") {
            continue;
        }
        let source = fs::read_to_string(&path).unwrap();
        if path.file_name().is_some_and(|name| name == "package.blood") {
            assert!(!source.contains("ffi"));
            continue;
        }
        assert!(source.starts_with("namespace ricemath_units_glue\n"));
        assert!(!source.contains("extern "));
        assert!(!source.contains("std.sys."));
        for forbidden in [
            "exp", "exp2", "expm1", "ln", "log1p", "log2", "log10", "pow", "sin", "cos", "sin_cos",
            "tan", "asin", "acos", "atan", "atan2", "sinh", "cosh", "tanh", "cbrt", "hypot", "erf",
            "erfc",
        ] {
            assert!(!source.contains(&format!(".{forbidden}(")));
        }
    }
    let wide = text("blood/units_glue/wide.blood");
    assert!(wide.contains("priv struct Wide"));
    assert!(!wide.contains("pub fn"));
    let gate = text("tools/gate.d/58-blood.sh");
    for required in [
        "shutil.ignore_patterns(\".blood\")",
        "ulimit -v 8388608",
        "BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1",
        "nice -n 10 blood check",
        "nice -n 10 blood test --engine native",
        "nice -n 10 blood lint",
        "MISSING TOOL: blood",
        "tools/blood_rules.py",
        "failed=0 skipped=0 refused=0",
        "shutil.rmtree(root)",
    ] {
        assert!(
            gate.contains(required),
            "missing native gate rule: {required}"
        );
    }
    assert!(!gate.contains("echo skipped"));
}

#[test]
fn dimension_and_replay_contract() {
    if absent() {
        return;
    }
    let dimension = text("blood/units_glue/dimension.blood");
    for function in ["new", "is_dimensionless", "mul", "div", "powi", "pow_ratio"] {
        assert!(dimension.contains(&format!("pub fn Dimension.{function}(")));
    }
    let source = text("examples/blood_table.rs");
    for forbidden in ["read_to_string", "include_str!", "std::fs", "std::process"] {
        assert!(!source.contains(forbidden));
    }
    let replay = text("blood/check/main.blood");
    assert!(replay.contains("identities.insert(key)"));
    assert!(replay.contains("count != expected(name)"));
    assert!(replay.contains("return 1"));
    let gate = text("tools/gate.d/58-blood.sh");
    for variant in [
        "removed",
        "duplicated",
        "changed-bit",
        "unknown",
        "missing-function",
    ] {
        assert!(gate.contains(variant));
    }
    assert!(gate.contains("--example blood_table"));
    assert!(gate.contains("timeout=60"));
}
