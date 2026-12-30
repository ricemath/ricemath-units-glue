//! Checks of the release workflows: each program is installed, each `LIB_` name is defined,
//! and the CPAN tag check compares the same form of version on both sides.
//! The files are read at run time. The unpacked crate file has no `.github/`: then the test prints
//! a message and passes.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn workflows_dir() -> Option<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if dir.is_dir() {
        Some(dir)
    } else {
        println!("no .github/workflows folder here: check skipped");
        None
    }
}

/// Split the text of a workflow into (job name, job text).
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line.starts_with("jobs:") {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        let is_job = line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
            && !line.trim_start().starts_with('#');
        if is_job {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn command_lines(text: &str) -> Vec<&str> {
    text.lines()
        .filter(|l| {
            let t = l.trim_start();
            !(t.starts_with('#')
                || t.starts_with("- name:")
                || t.starts_with("name:")
                || t.starts_with("path:"))
        })
        .collect()
}

fn calls(text: &str, program: &str) -> Option<usize> {
    let cmds = command_lines(text);
    let mut offset = 0;
    for line in text.lines() {
        let t = line.trim_start();
        let counted = cmds.iter().any(|c| core::ptr::eq(*c, line));
        let is_call = t
            .split(|c: char| c.is_whitespace() || c == '(' || c == '"' || c == '`')
            .any(|w| w == program)
            || (program == "pytest" && t.contains("-m pytest"));
        let is_install = t.contains("install") && !t.contains(&format!("{program}-"));
        if counted && is_call && !is_install {
            return Some(offset);
        }
        offset += line.len() + 1;
    }
    None
}

/// The problems of one workflow text. Each message names the thing at fault.
fn problems(file: &str, text: &str) -> Vec<String> {
    let mut found = Vec::new();
    // Each used LIB_ name is defined.
    let mut rest = text;
    let mut used: Vec<String> = Vec::new();
    while let Some(i) = rest.find("LIB_") {
        let tail = &rest[i..];
        let end = tail
            .find(|c: char| !(c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'))
            .unwrap_or(tail.len());
        let name = &tail[..end];
        let before_ok = i == 0 || !rest.as_bytes()[i - 1].is_ascii_alphanumeric();
        if before_ok && !used.iter().any(|u| u == name) {
            used.push(name.to_string());
        }
        rest = &tail[4..];
    }
    for name in used {
        let defined = text.lines().any(|l| {
            let t = l.trim_start();
            t.starts_with(&format!("{name}:")) || t.starts_with(&format!("- {name}:"))
        });
        if !defined {
            found.push(format!("{file}: {name} is used and not defined"));
        }
    }
    for (job, body) in jobs(text) {
        if let Some(at) = calls(&body, "cpanm") {
            let before = &body[..at];
            if !(before.contains("install -y cpanminus")
                && before.contains("PERL5LIB=")
                && before.contains("GITHUB_ENV"))
            {
                found.push(format!("{file}: job {job} calls cpanm and an earlier step does not install it with PERL5LIB"));
            }
        }
        if let Some(at) = calls(&body, "pytest") {
            let before = &body[..at];
            if !before
                .lines()
                .any(|l| l.contains("install") && l.contains("pytest"))
            {
                found.push(format!(
                    "{file}: job {job} calls pytest and an earlier step does not install it"
                ));
            }
        }
        let uses_java = ["javac", "java", "mvn"]
            .iter()
            .any(|p| calls(&body, p).is_some());
        if uses_java {
            let setup = body.find("actions/setup-java@");
            let first = ["javac", "java", "mvn"]
                .iter()
                .filter_map(|p| calls(&body, p))
                .min();
            if setup.is_none() || setup > first {
                found.push(format!(
                    "{file}: job {job} uses java and has no earlier setup-java step"
                ));
            }
            if body.contains("JAVA_HOME_25") || body.contains("JAVA_HOME*") {
                found.push(format!("{file}: job {job} looks for a Java on the machine"));
            }
        }
    }
    found
}

#[test]
fn workflows_have_no_missing_program_or_name() {
    let Some(dir) = workflows_dir() else { return };
    let mut all = Vec::new();
    for entry in fs::read_dir(&dir).expect("read workflows folder") {
        let path = entry.expect("entry").path();
        if path.extension().and_then(|e| e.to_str()) == Some("yml") {
            let text = fs::read_to_string(&path).expect("read workflow");
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            all.extend(problems(&name, &text));
        }
    }
    assert!(all.is_empty(), "workflow faults:\n{}", all.join("\n"));
}

#[test]
fn undefined_lib_name_is_named() {
    let bad =
        "env:\n  LIB_A: x\njobs:\n  one:\n    steps:\n      - run: echo \"$LIB_A $LIB_MISSING\"\n";
    let found = problems("t.yml", bad);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("LIB_MISSING"));
}

#[test]
fn cpanm_without_install_and_java_without_setup_fail() {
    let bad = "jobs:\n  one:\n    steps:\n      - run: cpanm Foo\n      - run: mvn package\n";
    let found = problems("t.yml", bad);
    assert_eq!(found.len(), 2, "{found:?}");
}

/// The text of the `run: |` block of the named step.
fn run_text(text: &str, step: &str) -> String {
    let mut lines = text.lines();
    let head = format!("- name: {step}");
    for l in lines.by_ref() {
        if l.trim() == head {
            break;
        }
    }
    let mut out = String::new();
    let mut in_run = false;
    let mut indent = 0;
    for l in lines {
        let t = l.trim_start();
        if !in_run {
            if t == "run: |" {
                in_run = true;
                indent = l.len() - t.len() + 2;
            }
            continue;
        }
        if !l.trim().is_empty() && l.len() - t.len() < indent {
            break;
        }
        out.push_str(l.get(indent..).unwrap_or(""));
        out.push('\n');
    }
    out
}

fn run_version_step(script: &str, tag: &str) -> bool {
    let dir = std::env::temp_dir().join(format!(
        "cpan-step-{}-{}",
        std::process::id(),
        tag.replace('/', "_")
    ));
    fs::create_dir_all(dir.join("sub")).expect("make folder");
    fs::write(dir.join("Math-RiceMath-UnitsGlue-v0.2.0.tar.gz"), "").expect("write tarball");
    let env_file = dir.join("env.txt");
    fs::write(&env_file, "").expect("write env");
    let status = Command::new("bash")
        .arg("-c")
        .arg(script)
        .current_dir(&dir)
        .env("GITHUB_REF_NAME", tag)
        .env("GITHUB_ENV", &env_file)
        .output()
        .expect("run bash");
    let ok = status.status.success();
    let _ = fs::remove_dir_all(&dir);
    ok
}

#[test]
fn cpan_tag_step_compares_the_same_form() {
    let Some(dir) = workflows_dir() else { return };
    let text = fs::read_to_string(dir.join("cpan.yml")).expect("read cpan.yml");
    let script = run_text(&text, "Verify tag and distribution versions");
    assert!(!script.is_empty(), "step not found");
    assert!(run_version_step(&script, "v0.2.0"));
    assert!(run_version_step(&script, "perl-v0.2.0"));
    assert!(!run_version_step(&script, "v0.2.1"));
}
