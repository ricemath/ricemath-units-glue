//! Regression tests for the public-function documentation gate.
use std::process::Command;

fn check(source: &str) -> std::process::Output {
    Command::new("python3")
        .args([
            "-I",
            "-c",
            concat!(
                "import pathlib, runpy, sys; ",
                "m = runpy.run_path('tools/lint/check_fn_docs.py'); ",
                "faults = m['check_source'](pathlib.Path('sample.rs'), sys.argv[1]); ",
                "print('\\n'.join(faults)); sys.exit(bool(faults))"
            ),
            source,
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap()
}

#[test]
fn missing_sections_fail_with_location() {
    // Given an undocumented public function, when checked, then name every missing section.
    let output = check("pub fn missing() -> Result<(), Error> {}\n");
    assert!(!output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("sample.rs:1: missing"), "{text}");
    for section in ["Usage", "Examples", "See also", "Errors"] {
        assert!(text.contains(section), "{text}");
    }
}

#[test]
fn qualified_multiline_functions_and_attributes_are_checked() {
    // Given documented methods, when checked, then only Result returns require Errors.
    let docs =
        "/// # Usage\n/// Call it.\n/// # Examples\n/// Example.\n/// # See also\n/// Related.\n";
    assert!(
        check(&format!(
            "{docs}#[must_use]\npub const fn fine() -> bool {{ true }}"
        ))
        .status
        .success()
    );
    let result = format!(
        "{docs}pub async fn fallible<T: Trait<Result<(), E>>>(\n)\n-> core::result::Result<(), E> {{}}"
    );
    let output = check(&result);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("Errors"));
    assert!(
        check(&result.replace("/// # Usage", "/// # Errors\n/// On failure.\n/// # Usage"))
            .status
            .success()
    );
}

#[test]
fn comments_strings_private_items_and_example_headings_are_ignored() {
    // Given source text and fenced examples, when checked, then count only real item docs.
    assert!(check("// pub fn fake() {}\n/* pub fn fake() {} */\nconst S: &str = r#\"pub fn fake() {}\"#;\npub(crate) fn private() {}\nfn local() {}").status.success());
    let output = check(
        "/// ```text\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\npub fn missing() {}",
    );
    assert!(!output.status.success());
}

#[test]
fn crate_and_gate_keep_documentation_checks() {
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
    assert!(gate.contains("\npython3 -I tools/lint/check_fn_docs.py\n"));
    assert!(gate.contains("RUSTDOCFLAGS=\"-D warnings\" cargo doc"));
    assert!(gate.contains(
        "\npython3 -I tools/lint/check_lints.py\npython3 -I tools/lint/check_lints.py --self-test\n"
    ));
}
