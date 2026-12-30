//! Criteria 'missing citation', 'function not in table' (the gate check on a temporary tree)
//! and 'rustdoc references' (the docs of the bulk calls in src/bulk.rs).

mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// A copy of the files the checker reads, in a new folder of the target directory.
fn tree(name: &str) -> PathBuf {
    let dir = root().join("target").join("bulk-check").join(name);
    let _ = fs::remove_dir_all(&dir);
    for sub in ["src", "spec/bulk", "docs"] {
        fs::create_dir_all(dir.join(sub)).unwrap();
    }
    for entry in fs::read_dir(root().join("src")).unwrap() {
        let p = entry.unwrap().path();
        if p.extension().is_some_and(|e| e == "rs") {
            fs::copy(&p, dir.join("src").join(p.file_name().unwrap())).unwrap();
        }
    }
    fs::copy(
        root().join("spec/bulk/bulk.yaml"),
        dir.join("spec/bulk/bulk.yaml"),
    )
    .unwrap();
    fs::write(
        dir.join("docs/missing-citations.txt"),
        common::read("docs/missing-citations.txt"),
    )
    .unwrap();
    for rel in [
        "docs/bulk-facts.json",
        "docs/benchmarks.md",
        "docs/pages/functions.md",
        "README.md",
        "CHANGELOG.md",
        "python/README.md",
        "docs/c-api.md",
        "capi/src/lib.rs",
        "python/pyrmathunitsglue/_bulk.py",
    ] {
        let to = dir.join(rel);
        fs::create_dir_all(to.parent().unwrap()).unwrap();
        fs::write(to, common::read(rel)).unwrap();
    }
    dir
}

fn gate(dir: &Path) -> (bool, String) {
    let out = Command::new("python3")
        .args(["-I", "tools/check_bulk.py", "--root"])
        .arg(dir)
        .current_dir(root())
        .output()
        .expect("python3 is needed by the gate");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn the_real_tree_passes() {
    let (ok, err) = gate(&tree("real"));
    assert!(ok, "{err}");
}

#[test]
fn missing_citation_fails_and_names_the_function() {
    let dir = tree("missing");
    fs::write(
        dir.join("docs/missing-citations.txt"),
        "# none\nfactor_value\n",
    )
    .unwrap();
    let (ok, err) = gate(&dir);
    assert!(!ok);
    assert!(err.contains("convert_u has no citation"), "{err}");
    assert!(!err.contains("factor_value has no citation"), "{err}");
}

#[test]
fn function_that_fits_and_is_not_in_the_table_is_named() {
    let dir = tree("fits");
    let path = dir.join("src/convert.rs");
    let mut text = fs::read_to_string(&path).unwrap();
    text.push_str("\npub fn convert_twice<T: Float>(value: T, from: &Unit) -> Result<T, Error> {\n    Ok(value)\n}\n");
    fs::write(&path, text).unwrap();
    let (ok, err) = gate(&dir);
    assert!(!ok);
    assert!(err.contains("pub fn convert_twice"), "{err}");
}

fn doc_of(source: &str, function: &str) -> String {
    let at = source.find(&format!("pub fn {function}(")).unwrap();
    let head = &source[..at];
    let lines: Vec<&str> = head
        .lines()
        .rev()
        .take_while(|l| l.starts_with("///"))
        .collect();
    lines.into_iter().rev().collect::<Vec<_>>().join("\n")
}

#[test]
fn rustdoc_has_references_and_names_the_plain_function() {
    let source = fs::read_to_string(root().join("src/bulk.rs")).unwrap();
    for function in ["call_batch", "call_batch_f32"] {
        let doc = doc_of(&source, function).to_lowercase();
        assert!(doc.contains("# references"), "{function}");
        assert!(
            doc.contains("each row uses the plain function"),
            "{function}"
        );
        assert!(doc.contains("spec/bulk/bulk.yaml"), "{function}");
        assert!(doc.contains("[`crate::convert()`]"), "{function}");
    }
}
