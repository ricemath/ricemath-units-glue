//! Regression tests for lint standard v1 enforcement.
mod tool_present;
use std::process::{Command, Output};
use tool_present::tool_present;

/// True when `python3` cannot start: the test then prints a SKIP reason and returns.
fn python3_missing() -> bool {
    !tool_present("python3", "--version")
}

#[test]
fn refactored_python_tools_pass_without_lint_exceptions() {
    // Given the refactored tools, when Ruff checks without the baseline, then no finding remains.
    let result = Command::new("ruff")
        .args([
            "check",
            "--config",
            "tools/lint/ruff.toml",
            "tools/glue/gen_signatures.py",
            "tools/oracle/rustgen.py",
            "tools/lint/check_lints.py",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output();
    let output = match result {
        Ok(output) => output,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            assert_ne!(
                std::env::var("RICEMATH_REPO_TESTS").as_deref(),
                Ok("1"),
                "MISSING TOOL: ruff"
            );
            return;
        }
        Err(error) => panic!("failed to run Ruff: {error}"),
    };
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[cfg(unix)]
#[test]
fn ruff_process_preserves_arguments_diagnostics_and_errors() {
    if python3_missing() {
        return;
    }
    // Given a symlinked root and spaced paths, when Ruff runs, then preserve diagnostics and errors.
    let script = r#"
import json, pathlib, runpy, sys, tempfile
from unittest.mock import patch

module = runpy.run_path('tools/lint/check_lints.py')
with tempfile.TemporaryDirectory(prefix='ruff process ') as directory:
    actual = pathlib.Path(directory) / 'actual'
    actual.mkdir()
    root = pathlib.Path(directory) / 'linked root'
    root.symlink_to(actual, target_is_directory=True)
    (root / 'tools').mkdir()
    source = root / 'tools' / 'space ; name.py'
    source.touch()
    executable = root / 'ruff tool'
    args = ['check', '--config', 'tools/lint/ruff.toml', '--output-format', 'json',
            'tools/space ; name.py']
    for code, diagnostics in [(0, []), (1, [{'filename': str(source.resolve()), 'code': 'D401'}]),
                              (2, [])]:
        executable.write_text(
            f'#!{sys.executable}\nimport os, sys\n'
            f'assert sys.argv[1:] == {args!r}\n'
            f'assert os.getcwd() == {str(root.resolve())!r}\n'
            f'print({json.dumps(diagnostics)!r})\n'
            'print("ruff test error", file=sys.stderr)\n'
            f'sys.exit({code})\n', encoding='utf-8')
        executable.chmod(0o700)
        with patch('shutil.which', return_value=str(executable)):
            if code == 2:
                try:
                    module['ruff_pairs'](root)
                except ValueError as error:
                    assert str(error) == 'ruff failed: ruff test error', str(error)
                else:
                    raise AssertionError('Ruff execution error was not reported')
            else:
                expected = set() if code == 0 else {('tools/space ; name.py', 'D401')}
                assert module['ruff_pairs'](root) == expected
    # Given no Ruff executable, when checked, then fail and name it.
    with patch('shutil.which', return_value=None):
        try:
            module['ruff_pairs'](root)
        except SystemExit as error:
            assert str(error) == 'MISSING TOOL: ruff', str(error)
        else:
            raise AssertionError('Missing Ruff was accepted')
"#;
    let output = Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn check_attributes(source: &str) -> Output {
    let script = "import runpy, sys; m = runpy.run_path('tools/lint/check_lints.py'); faults = []; count = m['rust_exceptions'](sys.argv[1], 'src/probe.rs', faults); print(count); print('\\n'.join(faults)); sys.exit(bool(faults))";
    Command::new("python3")
        .args(["-I", "-c", script, source])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap()
}

#[test]
fn reason_strings_do_not_create_lint_attributes() {
    if python3_missing() {
        return;
    }
    // Given lint-like reason text, when scanned, then count only the actual expected lint.
    for source in [
        r#"#[expect(dead_code, reason = "replaces allow(dead_code)")]"#,
        r#"#[expect(dead_code, reason = "expect(other_lint) is unnecessary")]"#,
        r#"#[cfg_attr(test, expect(dead_code, reason = "a closing ) before allow(x)"))]"#,
        r#"#[expect(dead_code, /* allow(x) expect(y) */ reason = "comment") ]"#,
    ] {
        let output = check_attributes(source);
        let text = String::from_utf8_lossy(&output.stdout);
        assert!(output.status.success(), "{text}");
        assert_eq!(text.trim(), "1", "{source}");
    }
}

#[test]
fn real_attributes_are_counted_and_require_reasons() {
    if python3_missing() {
        return;
    }
    // Given direct and conditional attributes, when scanned, then reject allows and missing reasons.
    for source in [
        "#[allow(dead_code)]",
        "#[cfg_attr(test, allow(dead_code))]",
        "#[expect(dead_code)]",
        r#"#[expect(dead_code, reason = concat!("reason"))]"#,
    ] {
        assert!(!check_attributes(source).status.success(), "{source}");
    }
    let output = check_attributes(
        r#"#![expect(dead_code, unused_imports, reason = "two lints")]
#[cfg_attr(test, expect(clippy::unwrap_used, reason = "test"))]"#,
    );
    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "3");
}

#[test]
fn repository_standard_and_mutation_self_tests_pass() {
    if python3_missing() {
        return;
    }
    // Given the repository, when checked and independently mutated, then enforce standard v1.
    for arguments in [
        vec!["-I", "tools/lint/check_lints.py"],
        vec!["-I", "tools/lint/check_lints.py", "--self-test"],
    ] {
        let output = Command::new("python3")
            .args(arguments)
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(String::from_utf8_lossy(&output.stdout).contains("lint standard v1: ok,"));
    }
    let gate = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate.sh"),
    )
    .unwrap();
    for step in [
        "lint standard v1",
        "C lint v1",
        "JavaScript lint v1",
        "Python lint v1",
        "shell lint v1",
    ] {
        assert!(gate.contains(&format!("step \"{step}\"")), "{step}");
    }
}
