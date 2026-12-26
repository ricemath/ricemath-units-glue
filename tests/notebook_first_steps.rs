//! Proofs for `notebooks/first_steps.ipynb`: its shape, and the checker's failure on a changed number.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn notebook_text() -> String {
    fs::read_to_string(root().join("notebooks/first_steps.ipynb")).expect("notebook is readable")
}

#[test]
fn notebook_has_nbformat_4_5_and_12_to_20_code_cells() {
    let text = notebook_text();
    assert!(text.contains("\"nbformat\": 4,"));
    assert!(text.contains("\"nbformat_minor\": 5"));
    let code = text.matches("\"cell_type\": \"code\"").count();
    assert!((12..=20).contains(&code), "code cells: {code}");
}

#[test]
fn notebook_stores_no_picture() {
    let text = notebook_text();
    assert!(!text.contains("image/png"));
    assert!(!text.contains("image/jpeg"));
}

#[test]
fn changed_stored_number_fails_and_names_the_cell() {
    let lib = root().join("target/release/libricemath_units_glue_capi.so");
    assert!(
        lib.exists(),
        "build the C library first: cargo build --release -p ricemath-units-glue-capi"
    );
    let text = notebook_text();
    // Change the stored 0.3048 of the first conversion print to 0.3049.
    let changed = text.replacen("\"0.3048\\n\"", "\"0.3049\\n\"", 1);
    assert_ne!(changed, text, "the stored value was not found");
    let dir = std::env::temp_dir().join(format!("nb-first-steps-{}", std::process::id()));
    fs::create_dir_all(&dir).expect("temp dir");
    let copy = dir.join("first_steps.ipynb");
    fs::write(&copy, changed).expect("write copy");
    let out = Command::new("python3")
        .arg("-I")
        .arg(root().join("tools/check_notebook.py"))
        .arg("--notebook")
        .arg(&copy)
        .env("RICEMATH_UNITS_GLUE_LIB", &lib)
        .output()
        .expect("run checker");
    let _ = fs::remove_dir_all(&dir);
    assert!(
        !out.status.success(),
        "checker must fail on a changed number"
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("cell "),
        "message must name the cell: {stdout}"
    );
}
