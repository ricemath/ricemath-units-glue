//! Regression tests for the public-function documentation gate.
mod tool_present;
use std::process::Command;
use tool_present::tool_present;

fn check(source: &str) -> std::process::Output {
    let script = "import pathlib, runpy, sys; m = runpy.run_path('tools/lint/check_fn_docs.py'); faults = m['check_source'](pathlib.Path('sample.rs'), sys.argv[1]); print('\\n'.join(faults)); sys.exit(bool(faults))";
    Command::new("python3")
        .args(["-I", "-c", script, source])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap()
}

/// True when `python3` cannot start: the test then prints a SKIP reason and returns.
fn python3_missing() -> bool {
    !tool_present("python3", "--version")
}

#[test]
fn missing_sections_fail_with_location() {
    if python3_missing() {
        return;
    }
    // Given an undocumented function, when checked, then list missing sections at its location.
    // Hand-written suffix forms still need all documentation sections.
    assert!(!check("pub fn manual_ratio() {}\n").status.success());
    assert!(!check("pub fn manual_f32() {}\n").status.success());
    let output = check("pub fn missing() -> Result<(), Error> {}\n");
    assert!(!output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    for expected in [
        "sample.rs:1: missing",
        "Usage",
        "Examples",
        "See also",
        "Errors",
    ] {
        assert!(text.contains(expected), "{text}");
    }
}

#[test]
fn qualified_multiline_functions_and_attributes_are_checked() {
    if python3_missing() {
        return;
    }
    // Given documented methods, when checked, then only Result returns require Errors.
    let docs =
        "/// # Usage\n/// Call it.\n/// # Examples\n/// Example.\n/// # See also\n/// Related.\n";
    let simple = format!("{docs}#[must_use]\npub const fn fine() -> bool {{ true }}");
    assert!(check(&simple).status.success());
    let result = format!(
        "{docs}pub async fn fallible<T: Trait<Result<(), E>>>(\ninput: [u8; 4])\n-> core::result::Result<(), E> {{}}"
    );
    let output = check(&result);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("Errors"));
    let nested = format!("{docs}pub fn f() -> Result<fn() -> (), E> {{}}");
    assert!(!check(&nested).status.success());
    let argument = format!("{docs}pub fn f<T: Fn() -> Result<(), E>>() -> bool {{ true }}");
    assert!(check(&argument).status.success());
    let complete = result.replace("/// # Usage", "/// # Errors\n/// On failure.\n/// # Usage");
    assert!(check(&complete).status.success());
}

#[test]
fn comments_strings_private_items_and_example_headings_are_ignored() {
    if python3_missing() {
        return;
    }
    // Given source text and fenced examples, when checked, then count only real item docs.
    let ignored = "// pub fn fake() {}\n/* pub fn fake() {} */\nconst S: &str = r#\"pub fn fake() {}\"#;\npub(crate) fn private() {}\nfn local() {}";
    assert!(check(ignored).status.success());
    let fenced =
        "/// ```text\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\npub fn missing() {}";
    assert!(!check(fenced).status.success());
}

#[test]
fn crate_and_gate_keep_documentation_checks() {
    if python3_missing() {
        return;
    }
    // Given the crate and gate, when validated, then docs pass and both checks are wired in.
    let output = Command::new("python3")
        .args(["-I", "tools/lint/check_fn_docs.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let gate = include_str!("../tools/gate.sh");
    let separate = "\npython3 -I tools/lint/check_lints.py\npython3 -I tools/lint/check_lints.py --self-test\n";
    assert!(gate.contains("\npython3 -I tools/lint/check_fn_docs.py\n"));
    assert!(gate.contains("RUSTDOCFLAGS=\"-D warnings\" cargo doc"));
    assert!(gate.contains(separate));
}
