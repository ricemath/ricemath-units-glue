//! Given the `NuGet` workflow .github/workflows/nuget.yml, when each job is read, then every job whose steps
//! run cargo with --offline (directly or through csharp/pack.sh) has a `cargo fetch` step before that step.
use std::fs;
use std::path::Path;

const WORKFLOW: &str = ".github/workflows/nuget.yml";

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// Returns the jobs of a workflow as (name, steps), each step as its text.
fn jobs(text: &str) -> Vec<(String, Vec<String>)> {
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line == "jobs:" {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        if let Some(name) = line
            .strip_prefix("  ")
            .filter(|l| !l.starts_with(' ') && l.ends_with(':'))
        {
            out.push((name.trim_end_matches(':').to_string(), Vec::new()));
            continue;
        }
        if let Some((_, steps)) = out.last_mut() {
            if line.starts_with("      - ") {
                steps.push(format!("{line}\n"));
            } else if let Some(step) = steps.last_mut() {
                step.push_str(line);
                step.push('\n');
            }
        }
    }
    out
}

/// Reads a script the step runs, if it is in the checkout; a missing script is not read.
fn script_text(step: &str) -> String {
    let mut text = String::new();
    for word in step.split_whitespace() {
        if Path::new(word)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("sh"))
        {
            if let Ok(body) = fs::read_to_string(root().join(word)) {
                text.push_str(&body);
            }
        }
    }
    text
}

fn check(text: &str) -> Result<(), String> {
    for (job, steps) in jobs(text) {
        let mut fetched = false;
        for step in steps {
            if step.contains("cargo fetch") {
                fetched = true;
            }
            let offline = step.contains("--offline") || script_text(&step).contains("--offline");
            if offline && !fetched {
                return Err(format!(
                    "job {job} runs cargo --offline with no earlier cargo fetch"
                ));
            }
        }
    }
    Ok(())
}

fn workflow() -> Result<Option<String>, String> {
    if !root().join(".github").is_dir() {
        eprintln!("skipped: .github is absent from the unpacked crate");
        return Ok(None);
    }
    fs::read_to_string(root().join(WORKFLOW))
        .map(Some)
        .map_err(|e| format!("{WORKFLOW}: {e}"))
}

#[test]
fn every_offline_job_fetches_first() -> Result<(), String> {
    match workflow()? {
        Some(text) => check(&text),
        None => Ok(()),
    }
}

#[test]
fn offline_job_without_fetch_fails() -> Result<(), String> {
    let Some(text) = workflow()? else {
        return Ok(());
    };
    let no_fetch = text.replace(
        "        run: cargo fetch --locked\n",
        "        run: echo skipped\n",
    );
    let bad = format!(
        "{no_fetch}\njobs:\n  extra:\n    runs-on: ubuntu-24.04\n    steps:\n      - run: cargo build --offline --locked\n"
    );
    assert!(check(&bad).is_err());
    let bare = "jobs:\n  solo:\n    steps:\n      - run: cargo build --offline\n";
    assert!(check(bare).is_err());
    let fetched = "jobs:\n  solo:\n    steps:\n      - run: cargo fetch --locked\n      - run: cargo build --offline\n";
    assert!(check(fetched).is_ok());
    Ok(())
}
