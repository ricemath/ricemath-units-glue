//! Swift package: a missing tool stops the gate step, no unsafe flags or skips, and no page calls Swift unfinished.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn files_under(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).expect("read folder").flatten() {
        let path = entry.path();
        if path.file_name().is_some_and(|n| n == ".build") {
            continue;
        }
        if path.is_dir() {
            files_under(&path, found);
        } else {
            found.push(path);
        }
    }
}

// Given a PATH without `swift`, when the Swift gate step runs, then it stops with an error that names the tool.
#[test]
fn missing_swift_stops_the_step() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let empty = root.join("target").join("swift-empty-path");
    fs::create_dir_all(&empty).expect("create an empty folder");
    let out = Command::new("/bin/bash")
        .arg("tools/swift_gate.sh")
        .current_dir(root)
        .env("PATH", &empty)
        .output()
        .expect("run bash");
    assert!(!out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("ERROR: required tool swift is not installed"),
        "{text}"
    );
}

// Given `swift/`, when it is searched, then there is no XCTSkip and no unsafeFlags.
#[test]
fn swift_folder_has_no_skip_and_no_unsafe_flags() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    files_under(&root.join("swift"), &mut files);
    assert!(files.len() >= 8, "swift/ has too few files");
    let skip = ["XCT", "Skip"].concat();
    let flags = ["unsafe", "Flags"].concat();
    for file in files {
        let Ok(text) = fs::read_to_string(&file) else {
            continue;
        };
        assert!(!text.contains(&skip), "{} has a skip", file.display());
        assert!(!text.contains(&flags), "{} has {flags}", file.display());
    }
}

// Given the pages of the library, when they are read, then no page calls Swift "under construction".
#[test]
fn no_page_calls_swift_unfinished() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let page =
        fs::read_to_string(root.join("docs/pages/under-construction.md")).expect("read page");
    assert!(
        !page.contains("#swift") && !page.contains("## Swift"),
        "under-construction.md still has Swift"
    );
    let readme = fs::read_to_string(root.join("README.md")).expect("read README");
    assert!(!readme.contains("Swift (under construction)"));
    assert!(readme.contains(
        "[Swift](https://github.com/ricemath/ricemath-units-glue/blob/main/swift/README.md)"
    ));
    let gate = fs::read_to_string(root.join("tools/gate.sh")).expect("read gate");
    assert!(gate.contains("bash tools/swift_gate.sh"));
}
