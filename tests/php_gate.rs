//! PHP gate step: a missing tool is an error that names the tool, and no page calls PHP unfinished.

use std::fs;
use std::path::Path;
use std::process::Command;

// Given a PATH without `php`, when the PHP gate step runs, then it stops with an error that names the tool.
#[test]
fn missing_php_stops_the_step() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let empty = root.join("target").join("php-empty-path");
    fs::create_dir_all(&empty).expect("create an empty folder");
    let out = Command::new("/bin/bash")
        .arg("tools/php_gate.sh")
        .current_dir(root)
        .env("PATH", &empty)
        .output()
        .expect("run bash");
    assert!(!out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("ERROR: required tool php is not installed"),
        "{text}"
    );
}

// Given the pages of the library, when they are read, then no page calls PHP "under construction".
#[test]
fn no_page_calls_php_unfinished() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let page =
        fs::read_to_string(root.join("docs/pages/under-construction.md")).expect("read page");
    assert!(
        !page.contains("#php") && !page.contains("## PHP"),
        "under-construction.md still has PHP"
    );
    let readme = fs::read_to_string(root.join("README.md")).expect("read README");
    assert!(!readme.contains("PHP (under construction)"));
    assert!(readme.contains(
        "[PHP](https://github.com/ricemath/ricemath-units-glue/blob/main/php/README.md)"
    ));
}
