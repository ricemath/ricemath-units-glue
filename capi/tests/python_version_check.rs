//! Tests of the gate check `tools/check_python_version.py`: the version in
//! python/pyproject.toml must equal the version in the root Cargo.toml.

use core::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

type TestResult = Result<(), Box<dyn Error>>;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn run_check(root: &Path) -> Result<Output, Box<dyn Error>> {
    let script = repo_root().join("tools/check_python_version.py");
    Ok(Command::new("python3")
        .arg("-I")
        .arg(script)
        .arg(root)
        .output()?)
}

/// Writes a scratch tree with the two manifests and runs the check on it.
fn run_on_tree(name: &str, cargo: &str, pyproject: &str) -> Result<Output, Box<dyn Error>> {
    let dir =
        std::env::temp_dir().join(format!("unitsglue-pyversion-{}-{name}", std::process::id()));
    fs::create_dir_all(dir.join("python"))?;
    fs::write(dir.join("Cargo.toml"), cargo)?;
    fs::write(dir.join("python/pyproject.toml"), pyproject)?;
    let output = run_check(&dir);
    fs::remove_dir_all(&dir)?;
    output
}

const CARGO: &str = "[package]\nname = \"ricemath-units-glue\"\nversion = \"0.1.1\"\n";

/// True when `python3` cannot start: the test then prints a SKIP reason and returns.
fn python3_missing() -> bool {
    let missing = std::process::Command::new("python3")
        .arg("--version")
        .output()
        .is_err();
    if missing {
        eprintln!("SKIP: python3 cannot start");
    }
    missing
}

/// True when `python3` cannot start: the test then prints a SKIP reason and returns.
fn python3_missing() -> bool {
    let missing = std::process::Command::new("python3")
        .arg("--version")
        .output()
        .is_err();
    if missing {
        eprintln!("SKIP: python3 cannot start");
    }
    missing
}

#[test]
fn check_passes_on_the_head() -> TestResult {
    if python3_missing() {
        return Ok(());
    }
    // Given the head, when the check runs, then pyproject and Cargo.toml agree.
    let output = run_check(&repo_root())?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let cargo = fs::read_to_string(repo_root().join("Cargo.toml"))?;
    let pyproject = fs::read_to_string(repo_root().join("python/pyproject.toml"))?;
    assert!(cargo.contains("\nversion = \"0.1.2\"\n"));
    assert!(pyproject.contains("\nversion = \"0.1.2\"\n"));
    Ok(())
}

#[test]
fn check_passes_when_versions_are_equal() -> TestResult {
    if python3_missing() {
        return Ok(());
    }
    // Given equal versions, when the check runs, then it exits 0.
    let output = run_on_tree(
        "equal",
        CARGO,
        "[project]\nname = \"pyrmathunitsglue\"\nversion = \"0.1.1\"\n",
    )?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(())
}

#[test]
fn check_fails_when_pyproject_version_differs() -> TestResult {
    if python3_missing() {
        return Ok(());
    }
    // Given a pyproject version that differs from Cargo.toml, when the check runs, then it fails.
    let output = run_on_tree(
        "differs",
        CARGO,
        "[project]\nname = \"pyrmathunitsglue\"\nversion = \"0.0.9\"\n",
    )?;
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("differs from Cargo.toml version 0.1.1")
    );
    Ok(())
}

#[test]
fn check_fails_when_pyproject_version_is_missing() -> TestResult {
    if python3_missing() {
        return Ok(());
    }
    // Given a pyproject with no project version, when the check runs, then it fails.
    let output = run_on_tree("missing", CARGO, "[project]\nname = \"pyrmathunitsglue\"\n")?;
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("has no project version"));
    Ok(())
}
