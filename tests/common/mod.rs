//! Shared helper of the tests that read a joined file (see "One file for each writer" in AGENTS.md).
//! A joined file is not in git, so its text comes from `tools/parts.py --show` at run time.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The files that `tools/parts.py` joins from a folder NAME.d/.
const JOINED: [&str; 6] = [
    "CHANGELOG.md",
    "PROVENANCE.md",
    "docs/bibliography/works.toml",
    "docs/bibliography/functions.toml",
    "docs/missing-citations.txt",
    "tools/lint/baseline.txt",
];

/// The text of a file of this repository; a joined file is made by `tools/parts.py --show`.
pub fn read(rel: &str) -> String {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if JOINED.contains(&rel) {
        let out = Command::new("python3")
            .args(["-I", "tools/parts.py", "--show", rel])
            .current_dir(&root)
            .output()
            .expect("python3 is needed by the gate");
        assert!(out.status.success(), "parts.py --show {rel} failed");
        return String::from_utf8(out.stdout).unwrap();
    }
    fs::read_to_string(root.join(rel)).unwrap()
}

/// Copy a file of this repository into another tree; a joined file is written from its text.
pub fn copy(rel: &str, to: &Path) {
    let target = to.join(rel);
    fs::create_dir_all(target.parent().unwrap()).unwrap();
    fs::write(target, read(rel)).unwrap();
}
