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
    let link = "[PHP](https://github.com/ricemath/ricemath-units-glue/blob/main/php/README.md)";
    for name in [
        "README.md",
        "java/README.md",
        "php/README.md",
        "docs/c-api.md",
    ] {
        let text = fs::read_to_string(root.join(name)).expect("read page");
        assert!(!text.contains("PHP (under construction)"), "{name}");
        assert!(text.contains(link), "{name} has no PHP link");
    }
}

// Given the PHP gate script, when it is read, then it runs each PHP test and the generator check.
#[test]
fn gate_script_runs_every_test() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = fs::read_to_string(root.join("tools/php_gate.sh")).expect("read script");
    for part in [
        "gen_php.py --check",
        "ffi.enable=1",
        "coverage.php",
        "replay.php",
        "errors.php",
        "loader.php",
        "page.php",
    ] {
        assert!(script.contains(part), "php_gate.sh lacks {part}");
    }
    let gate = fs::read_to_string(root.join("tools/gate.sh")).expect("read gate");
    assert!(gate.contains("bash tools/php_gate.sh"));
    let lint = fs::read_to_string(root.join("tools/lint.sh")).expect("read lint script");
    assert!(lint.contains("lint_php()") && lint.contains("php -l"));
}
