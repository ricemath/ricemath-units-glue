//! Regression checks for independent language gap files in temporary repositories.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const HEADER: &str =
    "# Functions of the C header that this language does not have yet. Write them; add no line.\n";

struct Tree(PathBuf);

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn tree(name: &str) -> io::Result<Option<Tree>> {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/check_language_functions.py");
    if !source.is_file() {
        // The unpacked crate does not contain repository tooling.
        return Ok(None);
    }
    let root = std::env::temp_dir().join(format!("language-gaps-{name}-{}", std::process::id()));
    fs::create_dir_all(root.join("tools"))?;
    fs::copy(source, root.join("tools/check_language_functions.py"))?;
    fs::create_dir_all(root.join("capi/include"))?;
    fs::write(
        root.join("capi/include/demo.h"),
        "int rm_demo_alpha(void);\nint rm_demo_beta(void);\nint rm_demo_gamma(void);\n",
    )?;
    for language in ["go", "python"] {
        fs::create_dir_all(root.join(language))?;
    }
    fs::write(root.join("go/api.go"), "package api\n")?;
    fs::write(root.join("python/api.py"), "# API\n")?;
    Ok(Some(Tree(root)))
}

fn checker(root: &Path, args: &[&str]) -> io::Result<Output> {
    Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/check_language_functions.py"))
        .args(args)
        .output()
}

fn success(output: &Output) {
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn shared_function_creates_separate_sorted_files() -> io::Result<()> {
    // Given two languages missing the same functions, when initialized, then each has its own list.
    let Some(tree) = tree("separate")? else {
        return Ok(());
    };
    success(&checker(&tree.0, &["--write"])?);
    for language in ["go", "python"] {
        assert_eq!(
            fs::read_to_string(tree.0.join(format!("tools/language_gaps/{language}.txt")))?,
            format!("{HEADER}alpha\nbeta\ngamma\n")
        );
    }
    success(&checker(&tree.0, &[])?);
    Ok(())
}

#[test]
fn writes_shrink_only_changed_language_and_never_restore_gaps() -> io::Result<()> {
    // Given two lists, when one language gains a function, then only its file changes.
    let Some(tree) = tree("shrink")? else {
        return Ok(());
    };
    success(&checker(&tree.0, &["--write"])?);
    let other = tree.0.join("tools/language_gaps/python.txt");
    // Preserve comments and formatting as well as the logical set of the untouched language.
    fs::write(
        &other,
        format!("{HEADER}# Keep these bytes.\nalpha\nbeta\ngamma\n"),
    )?;
    let before = fs::read(&other)?;
    let metadata = fs::metadata(&other)?.modified()?;
    fs::write(tree.0.join("go/api.go"), "package api\nfunc Alpha() {}\n")?;
    let reported = checker(&tree.0, &[])?;
    assert!(!reported.status.success());
    assert!(String::from_utf8_lossy(&reported.stderr).contains("go: alpha is there: run --write"));
    success(&checker(&tree.0, &["--write"])?);
    assert_eq!(fs::read(&other)?, before);
    assert_eq!(fs::metadata(&other)?.modified()?, metadata);
    let own = tree.0.join("tools/language_gaps/go.txt");
    assert_eq!(fs::read_to_string(&own)?, format!("{HEADER}beta\ngamma\n"));

    // Given a removed implementation, when written, then its gap is reported without adding a line.
    fs::write(tree.0.join("go/api.go"), "package api\n")?;
    let reported = checker(&tree.0, &["--write"])?;
    assert!(!reported.status.success());
    assert!(String::from_utf8_lossy(&reported.stderr).contains("go: alpha is absent"));
    assert_eq!(fs::read_to_string(&own)?, format!("{HEADER}beta\ngamma\n"));
    assert_eq!(fs::read(&other)?, before);
    Ok(())
}

#[test]
fn empty_language_file_is_removed_and_stays_absent() -> io::Result<()> {
    // Given an existing folder, when a language completes its list, then no empty file remains.
    let Some(tree) = tree("empty")? else {
        return Ok(());
    };
    success(&checker(&tree.0, &["--write"])?);
    assert!(tree.0.join("tools/language_gaps/go.txt").is_file());
    fs::write(
        tree.0.join("go/api.go"),
        "package api\n// Alpha Beta Gamma\n",
    )?;
    success(&checker(&tree.0, &["--write"])?);
    assert!(!tree.0.join("tools/language_gaps/go.txt").exists());
    fs::write(tree.0.join("go/api.go"), "package api\n")?;
    assert!(!checker(&tree.0, &["--write"])?.status.success());
    assert!(!tree.0.join("tools/language_gaps/go.txt").exists());
    Ok(())
}

#[test]
fn wrong_filename_and_legacy_file_are_errors() -> io::Result<()> {
    // Given an invalid filename or legacy list, when checked or written, then validation rejects it.
    let Some(tree) = tree("invalid")? else {
        return Ok(());
    };
    success(&checker(&tree.0, &["--write"])?);
    for name in ["unknown.txt", "go.md"] {
        let path = tree.0.join("tools/language_gaps").join(name);
        fs::write(&path, "alpha\n")?;
        for mode in [vec![], vec!["--write"]] {
            let output = checker(&tree.0, &mode)?;
            assert!(!output.status.success());
            assert!(String::from_utf8_lossy(&output.stderr).contains(name));
        }
        fs::remove_file(path)?;
    }
    fs::write(tree.0.join("tools/language_gaps.txt"), "alpha: go python\n")?;
    for mode in [vec![], vec!["--write"]] {
        let output = checker(&tree.0, &mode)?;
        assert!(!output.status.success());
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(error.contains("git rm tools/language_gaps.txt"));
        assert!(error.contains("python3 -I tools/check_language_functions.py --write"));
    }
    Ok(())
}

#[test]
fn exceptions_and_missing_functions_keep_strict_diagnostics() -> io::Result<()> {
    // Given gap files and exception rows, when rules are violated, then the check still rejects them.
    let Some(tree) = tree("strict")? else {
        return Ok(());
    };
    success(&checker(&tree.0, &["--write"])?);
    fs::create_dir_all(tree.0.join("docs"))?;
    let table = tree.0.join("docs/language-coverage.md");
    fs::write(
        &table,
        "| python | alpha | Not representable by this language |\n",
    )?;
    let output = checker(&tree.0, &[])?;
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("python: alpha is there: run --write")
    );
    let go = tree.0.join("tools/language_gaps/go.txt");
    let before = fs::read(&go)?;
    success(&checker(&tree.0, &["--write"])?);
    assert_eq!(fs::read(&go)?, before);
    assert_eq!(
        fs::read_to_string(tree.0.join("tools/language_gaps/python.txt"))?,
        format!("{HEADER}beta\ngamma\n")
    );
    fs::write(&table, "| python | alpha | later |\n")?;
    let output = checker(&tree.0, &["--write"])?;
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("this is no reason: later"));
    fs::write(&table, "| python | unknown | Not representable |\n")?;
    let output = checker(&tree.0, &[])?;
    assert!(!output.status.success());
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(error.contains("python: alpha is absent"));
    assert!(error.contains("python: unknown: the exception is not necessary"));
    Ok(())
}

fn git(root: &Path, args: &[&str]) -> io::Result<Output> {
    Command::new("git")
        .current_dir(root)
        .args([
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
        ])
        .args([
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=/dev/null",
        ])
        .args(args)
        .output()
}

#[test]
fn different_languages_finish_same_function_and_merge_without_conflict() -> io::Result<()> {
    // Given two branches, when each finishes alpha in a different language, then Git merges both.
    if Command::new("git").arg("--version").output().is_err() {
        return Ok(());
    }
    let Some(tree) = tree("merge")? else {
        return Ok(());
    };
    success(&checker(&tree.0, &["--write"])?);
    for args in [
        vec!["init", "-q"],
        vec!["add", "."],
        vec!["commit", "-qm", "Initial gaps"],
        vec!["checkout", "-qb", "first"],
    ] {
        success(&git(&tree.0, &args)?);
    }
    fs::write(tree.0.join("go/api.go"), "package api\n// Alpha\n")?;
    success(&checker(&tree.0, &["--write"])?);
    success(&git(&tree.0, &["add", "."])?);
    success(&git(&tree.0, &["commit", "-qm", "Complete Go alpha"])?);
    success(&git(&tree.0, &["checkout", "-qb", "second", "HEAD~1"])?);
    fs::write(tree.0.join("python/api.py"), "# Alpha\n")?;
    success(&checker(&tree.0, &["--write"])?);
    success(&git(&tree.0, &["add", "."])?);
    success(&git(&tree.0, &["commit", "-qm", "Complete Python alpha"])?);
    success(&git(&tree.0, &["merge", "--no-edit", "first"])?);
    success(&checker(&tree.0, &[])?);
    for language in ["go", "python"] {
        assert_eq!(
            fs::read_to_string(tree.0.join(format!("tools/language_gaps/{language}.txt")))?,
            format!("{HEADER}beta\ngamma\n")
        );
    }
    Ok(())
}

#[test]
fn last_language_functions_have_bindings_or_documented_reasons() -> io::Result<()> {
    // Given the ten named gaps, when the parity checker runs, then none remain in their lists.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/check_language_functions.py").is_file() {
        println!("Language parity check not run: repository tooling is absent");
        return Ok(());
    }
    success(&checker(root, &[])?);
    for (language, functions) in [
        ("csharp", &["convert_table", "stats_merge"][..]),
        (
            "fortran",
            &["bulk_shape", "convert_table", "summary_merge"][..],
        ),
        ("java", &["convert_table"][..]),
        ("matlab", &["convert_table", "summary_merge"][..]),
        ("r", &["convert_table", "summary_merge"][..]),
    ] {
        let path = root.join(format!("tools/language_gaps/{language}.txt"));
        let gaps = if path.is_file() {
            fs::read_to_string(path)?
        } else {
            String::new()
        };
        for function in functions {
            assert!(
                !gaps.lines().any(|line| line == *function),
                "{language}: {function}"
            );
        }
    }
    Ok(())
}
