//! Kotlin gate step: a missing tool is an error that names the tool, and no page calls Kotlin unfinished.

use std::fs;
use std::path::Path;
use std::process::Command;

// Given a PATH without `kotlinc`, when the Kotlin gate step runs, then it stops with an error that names the tool.
#[test]
fn missing_kotlinc_stops_the_step() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let empty = root.join("target").join("kotlin-empty-path");
    fs::create_dir_all(&empty).expect("create an empty folder");
    let out = Command::new("/bin/bash")
        .arg("tools/kotlin_gate.sh")
        .current_dir(root)
        .env("PATH", &empty)
        .output()
        .expect("run bash");
    assert!(!out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("ERROR: required tool kotlinc is not installed"),
        "{text}"
    );
}

// Given the pages of the library, when they are read, then no page calls Kotlin "under construction".
#[test]
fn no_page_calls_kotlin_unfinished() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let page =
        fs::read_to_string(root.join("docs/pages/under-construction.md")).expect("read page");
    assert!(
        !page.contains("#kotlin") && !page.contains("## Kotlin"),
        "under-construction.md still has Kotlin"
    );
    let readme = fs::read_to_string(root.join("README.md")).expect("read README");
    assert!(!readme.contains("Kotlin (under construction)"));
    assert!(readme.contains(
        "[Kotlin](https://github.com/ricemath/ricemath-units-glue/blob/main/kotlin/README.md)"
    ));
}
