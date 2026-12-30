//! The bibliography check (tools/bibliography.py --check) on small sample trees, and on this repository.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

const WORKS: &str = "[w1]\nkind = \"paper\"\nauthors = [\"Author, A.\"]\ntitle = \"T\"\nyear = 2000\nchecked = \"no\"\n";
const SRC: &str = "/// Doc.\npub fn alpha() {}\n\n/// Doc.\npub fn beta() {}\n";
const METHODS: &str =
    "# Methods: m\n\n## alpha\n\n**Definition.** alpha is defined.\n\n## beta\n\nText.\n";
const FUNCS: &str = "[\"alpha\"]\nkind = \"definition\"\nmethod = \"docs/methods/m.md#alpha\"\n\n[\"beta\"]\nkind = \"published\"\nmethod = \"docs/methods/m.md#beta\"\nrefs = [{ work = \"w1\", locator = \"p. 3\", read = \"direct\", role = \"formula\" }]\n";

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn run(dir: &Path, flag: &str) -> (bool, String) {
    let mut command = Command::new("python3");
    command
        .args(["-I", "tools/bibliography.py", flag])
        .current_dir(root());
    if dir != root() {
        command.arg("--root").arg(dir).args(["--modules", "m"]);
    }
    let out = command.output().unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).to_string(),
    )
}

/// A sample tree that passes, written by `--write`.
fn tree(name: &str, src: &str, funcs: &str, gaps: &str, first: &str, methods: &str) -> PathBuf {
    let dir = root().join("target").join("bibliography-check").join(name);
    let _ = fs::remove_dir_all(&dir);
    write(&dir.join("src/m.rs"), src);
    write(&dir.join("docs/bibliography/works.toml"), WORKS);
    write(&dir.join("docs/bibliography/functions.toml"), funcs);
    write(&dir.join("docs/missing-citations.txt"), gaps);
    write(&dir.join("docs/bibliography/first-gaps.txt"), first);
    write(&dir.join("docs/methods/m.md"), methods);
    let (ok, text) = run(&dir, "--write");
    assert!(ok, "{text}");
    dir
}

fn good(name: &str) -> PathBuf {
    tree(name, SRC, FUNCS, "", "", METHODS)
}

#[test]
fn clean_sample_passes() {
    // Given a sample with an entry and a method section for each function, when checked, then it passes.
    let dir = good("clean");
    let (ok, text) = run(&dir, "--check");
    assert!(ok, "{text}");
}

#[test]
fn function_without_entry_fails_and_is_named() {
    // Given a new public function with no entry, when checked, then the check fails and names it.
    let dir = good("no-entry");
    let mut src = fs::read_to_string(dir.join("src/m.rs")).unwrap();
    src.push_str("\n/// Doc.\npub fn gamma() {}\n");
    write(&dir.join("src/m.rs"), &src);
    let (ok, text) = run(&dir, "--check");
    assert!(!ok);
    assert!(text.contains("gamma has no entry"), "{text}");
}

#[test]
fn unread_function_needs_the_gap_list_and_first_gaps() {
    // Given a function whose only ref has read none, when checked, then it must be in the gap list.
    let funcs = FUNCS.replace("p. 3", "missing").replace("direct", "none");
    let dir = tree("unread", SRC, &funcs, "", "", METHODS);
    let (ok, text) = run(&dir, "--check");
    assert!(!ok);
    assert!(text.contains("beta: not complete"), "{text}");
    // Given the name in the gap list but not in first-gaps.txt, then the check fails.
    let dir = tree("unread-gap", SRC, &funcs, "beta\tnot read\n", "", METHODS);
    let (ok, text) = run(&dir, "--check");
    assert!(!ok);
    assert!(
        text.contains(
            "beta: in docs/missing-citations.txt but not in docs/bibliography/first-gaps.txt"
        ),
        "{text}"
    );
    // Given both lists, then it passes.
    let dir = tree(
        "unread-both",
        SRC,
        &funcs,
        "beta\tnot read\n",
        "beta\n",
        METHODS,
    );
    let (ok, text) = run(&dir, "--check");
    assert!(ok, "{text}");
}

#[test]
fn complete_function_in_gap_list_fails() {
    // Given a complete function that is listed as a gap, when checked, then the check fails.
    let dir = tree(
        "complete-gap",
        SRC,
        FUNCS,
        "alpha\told\n",
        "alpha\n",
        METHODS,
    );
    let (ok, text) = run(&dir, "--check");
    assert!(!ok);
    assert!(text.contains("alpha: complete but listed"), "{text}");
}

#[test]
fn register_errors_are_found() {
    // Each broken register gives a failure that names the problem.
    let cases = [
        (
            "ghost",
            FUNCS.to_string()
                + "\n[\"ghost\"]\nkind = \"definition\"\nmethod = \"docs/methods/m.md#alpha\"\n",
            "ghost: no such public function",
        ),
        (
            "nowork",
            FUNCS.replace("w1", "w9"),
            "which is not in works.toml",
        ),
        ("novia", FUNCS.replace("direct", "via"), "needs `via`"),
        ("noloc", FUNCS.replace("p. 3", "missing"), "needs a locator"),
        (
            "noheading",
            FUNCS.replace("#beta", "#zeta"),
            "heading #zeta is missing",
        ),
    ];
    for (name, funcs, expect) in cases {
        let dir = tree(name, SRC, &funcs, "", "", METHODS);
        let (ok, text) = run(&dir, "--check");
        assert!(!ok, "{name}");
        assert!(text.contains(expect), "{name}: {text}");
    }
}

#[test]
fn generated_files_are_written_and_not_compared() {
    // Given a written works.bib that differs from what --write gives, when checked, then the check
    // passes and writes the file again, because the file is not in git.
    let dir = good("stale");
    write(&dir.join("docs/bibliography/works.bib"), "stale\n");
    let (ok, text) = run(&dir, "--check");
    assert!(ok, "{text}");
    let bib = fs::read_to_string(dir.join("docs/bibliography/works.bib")).unwrap();
    assert!(
        bib.starts_with("% Written by tools/bibliography.py"),
        "{bib}"
    );
}

#[test]
fn repository_register_is_complete_for_its_modules() {
    // Given the library, when the check runs, then every public function has an entry or is a listed gap.
    let (ok, text) = run(&root(), "--check");
    assert!(ok, "{text}");
}
