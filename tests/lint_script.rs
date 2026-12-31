//! Selection and failure behavior of the standalone language lint command.
#![cfg(unix)]

use core::sync::atomic::{AtomicUsize, Ordering};
use std::fs;
use std::io;
use std::io::Write as _;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Repository(PathBuf);

impl Drop for Repository {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn checked(command: &mut Command) -> io::Result<Output> {
    let output = command.output()?;
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(output)
}

fn repository() -> io::Result<Option<Repository>> {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools");
    if !source.is_dir() {
        writeln!(
            io::stderr(),
            "lint script test: tools/ is absent from the unpacked crate"
        )?;
        return Ok(None);
    }
    let root = std::env::temp_dir().join(format!(
        "unitsglue-lint-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let repo = Repository(root);
    for folder in ["tools", "wasm", "capi", "bin", "home"] {
        fs::create_dir_all(repo.0.join(folder))?;
    }
    fs::copy(source.join("lint.sh"), repo.0.join("tools/lint.sh"))?;
    fs::write(repo.0.join("wasm/check.mjs"), "// test source\n")?;
    fs::write(repo.0.join("capi/check.c"), "/* test source */\n")?;
    // Only shell utilities and the fake linter are visible to the script.
    for tool in [
        "dirname", "mktemp", "git", "sort", "cut", "grep", "cat", "touch", "rm", "find", "sed",
    ] {
        symlink(
            Path::new("/usr/bin").join(tool),
            repo.0.join("bin").join(tool),
        )?;
    }
    for args in [
        vec!["init", "-q"],
        vec!["add", "."],
        vec![
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "-qm",
            "initial",
        ],
        vec!["update-ref", "refs/remotes/origin/main", "HEAD"],
    ] {
        checked(
            Command::new("git")
                .args(args)
                .current_dir(&repo.0)
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("HOME", repo.0.join("home")),
        )?;
    }
    Ok(Some(repo))
}

fn run(repo: &Repository, args: &[&str]) -> io::Result<Output> {
    Command::new("/bin/sh")
        .arg("tools/lint.sh")
        .args(args)
        .current_dir(&repo.0)
        .env("PATH", repo.0.join("bin"))
        .env("HOME", repo.0.join("home"))
        .env_remove("RICEMATH_JS_TOOLS")
        .output()
}

fn fake_node(repo: &Repository, code: u8) -> io::Result<()> {
    let path = repo.0.join("bin/node");
    fs::write(&path, format!("#!/bin/sh\necho fake-node\nexit {code}\n"))?;
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755))?;
    fs::copy(&path, repo.0.join("bin/tsc"))?;
    Ok(())
}

#[test]
fn clean_branch_selects_no_language() -> io::Result<()> {
    // Given a clean shared head, when lint runs, then no language is named.
    let Some(repo) = repository()? else {
        return Ok(());
    };
    let output = run(&repo, &[])?;
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, Vec::<u8>::new());
    Ok(())
}

#[test]
fn untracked_and_committed_changes_select_only_their_language() -> io::Result<()> {
    // Given one changed folder, when lint runs, then only that language is checked.
    let Some(repo) = repository()? else {
        return Ok(());
    };
    fake_node(&repo, 0)?;
    fs::write(repo.0.join("wasm/new.mjs"), "// untracked\n")?;
    for commit in [false, true] {
        if commit {
            checked(
                Command::new("git")
                    .args(["add", "wasm/new.mjs"])
                    .current_dir(&repo.0),
            )?;
            checked(
                Command::new("git")
                    .args([
                        "-c",
                        "user.name=Test",
                        "-c",
                        "user.email=test@example.invalid",
                        "commit",
                        "-qm",
                        "change",
                    ])
                    .current_dir(&repo.0),
            )?;
        }
        let output = run(&repo, &[])?;
        assert!(output.status.success(), "{output:?}");
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            "lint: wasm is done\n"
        );
    }
    Ok(())
}

#[test]
fn finding_exits_one_and_names_the_language() -> io::Result<()> {
    // Given a finding, when the linter runs, then exit 1 names its language.
    let Some(repo) = repository()? else {
        return Ok(());
    };
    fake_node(&repo, 1)?;
    let output = run(&repo, &["wasm"])?;
    assert_eq!(output.status.code(), Some(1));
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(
        text.contains("fake-node") && text.contains("lint: wasm has findings"),
        "{text}"
    );
    Ok(())
}

#[test]
fn missing_tool_fails_instead_of_skipping() -> io::Result<()> {
    // Given no node executable, when wasm lint runs, then it fails and names wasm.
    let Some(repo) = repository()? else {
        return Ok(());
    };
    let output = run(&repo, &["wasm"])?;
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stdout).contains("lint: wasm has findings"));
    Ok(())
}

#[test]
fn gate_runs_all_language_lints_before_green() -> io::Result<()> {
    // Given the checkout, when the gate is inspected, then all lints run before its success line.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        writeln!(
            io::stderr(),
            "lint gate test: tools/ is absent from the unpacked crate"
        )?;
        return Ok(());
    }
    let part = fs::read_to_string(root.join("tools/gate.d/54-language-lint.sh"))?;
    assert!(part.lines().any(|line| line == "sh tools/lint.sh --all"));
    let gate = fs::read_to_string(root.join("tools/gate.sh"))?;
    assert!(gate.lines().any(|line| {
        line == "eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests"
    }));
    let parts = gate.find("for part in tools/gate.d/");
    let green = gate.rfind("GATE GREEN");
    assert!(parts.is_some() && green.is_some() && parts < green);
    Ok(())
}

#[test]
fn other_selected_languages_finish_after_a_finding() -> io::Result<()> {
    // Given two selected languages and one finding, when lint runs, then both checks finish.
    let Some(repo) = repository()? else {
        return Ok(());
    };
    fake_node(&repo, 0)?;
    fs::write(
        repo.0.join("bin/node"),
        "#!/bin/sh\ncase \"$2\" in wasm/*) exit 1 ;; esac\nexit 0\n",
    )?;
    fs::create_dir(repo.0.join("sheets"))?;
    fs::write(repo.0.join("sheets/check.mjs"), "// test source\n")?;
    let output = run(&repo, &["wasm", "sheets"])?;
    assert_eq!(output.status.code(), Some(1));
    let text = String::from_utf8_lossy(&output.stdout);
    for expected in [
        "lint: wasm has findings",
        "lint: wasm is done",
        "lint: sheets is done",
    ] {
        assert!(text.contains(expected), "{text}");
    }
    assert!(!text.contains("lint: sheets has findings"), "{text}");
    Ok(())
}

#[test]
fn installed_javascript_tools_precede_system_tools() -> io::Result<()> {
    // Given installed JavaScript tools, when lint runs, then they precede system tools.
    let Some(repo) = repository()? else {
        return Ok(());
    };
    fake_node(&repo, 0)?;
    let bin = repo
        .0
        .join("home/.local/share/ricemath-js-tools/node_modules/.bin");
    fs::create_dir_all(&bin)?;
    for tool in ["node", "tsc"] {
        fs::copy(repo.0.join("bin").join(tool), bin.join(tool))?;
    }
    fake_node(&repo, 1)?;
    let output = run(&repo, &["wasm"])?;
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "lint: wasm is done\n"
    );
    Ok(())
}
