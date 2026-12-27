//! Given the release workflow .github/workflows/wheels.yml, when it is read,
//! then each step that runs `maturin build` stages the licence files first from the repository root,
//! and each job that builds wheels checks its wheels before the upload.
//! A copy of the text with the stage call or the check call removed is refused.
use std::fs;
use std::path::Path;

fn read(path: &str) -> Result<String, String> {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
        .map_err(|e| format!("{path}: {e}"))
}

/// Jobs: a line with two spaces, a name and a colon, then the lines indented more.
fn jobs(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in text.lines() {
        let is_job = line.strip_prefix("  ").is_some_and(|rest| {
            !rest.starts_with(' ')
                && rest.ends_with(':')
                && rest
                    .trim_end_matches(':')
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c == '-')
        });
        if is_job || out.is_empty() {
            out.push(String::new());
        }
        let last = out.last_mut().expect("a job chunk");
        last.push_str(line);
        last.push('\n');
    }
    out
}

/// Steps: each starts with the dash of a step line at six spaces.
fn steps(job: &str) -> Vec<&str> {
    job.split("\n      - ").collect()
}

fn check(text: &str) -> Result<(), String> {
    for job in jobs(text) {
        for step in steps(&job) {
            if let Some(build) = step.find("maturin build") {
                match step.find("bash tools/python/stage_licences.sh") {
                    Some(stage) if stage < build => {}
                    _ => {
                        return Err(format!(
                            "step with maturin build has no stage call before it: {}",
                            step.lines().next().unwrap_or("")
                        ));
                    }
                }
            }
        }
        if job.contains("maturin build") {
            let check = job
                .find("python -I tools/python/check_wheel_licences.py")
                .or_else(|| job.find("\"$py\" -I tools/python/check_wheel_licences.py"));
            let upload = job.rfind("actions/upload-artifact");
            match (check, upload) {
                (Some(c), Some(u)) if c < u => {}
                _ => {
                    return Err(format!(
                        "wheel job has no check of its wheels before the upload: {}",
                        job.lines().next().unwrap_or("")
                    ));
                }
            }
        }
    }
    Ok(())
}

#[test]
fn release_workflow_stages_and_checks_licence_files() {
    let text = read(".github/workflows/wheels.yml").expect("workflow readable");
    assert!(text.contains("maturin build"), "the workflow builds wheels");
    check(&text).expect("the real workflow passes");
}

#[test]
fn a_changed_copy_without_the_stage_call_is_refused() {
    let text = read(".github/workflows/wheels.yml").expect("workflow readable");
    let changed = text.replace("bash tools/python/stage_licences.sh", "true");
    assert_ne!(changed, text);
    let err = check(&changed).expect_err("no stage call must be refused");
    assert!(err.contains("no stage call"), "{err}");
}

#[test]
fn a_changed_copy_without_the_check_call_is_refused() {
    let text = read(".github/workflows/wheels.yml").expect("workflow readable");
    let changed = text.replace(
        "python -I tools/python/check_wheel_licences.py wheelhouse",
        "true",
    );
    let changed = changed.replace(
        "\"$py\" -I tools/python/check_wheel_licences.py wheelhouse",
        "true",
    );
    assert_ne!(changed, text);
    let err = check(&changed).expect_err("no check call must be refused");
    assert!(err.contains("no check of its wheels"), "{err}");
}

#[test]
fn the_stage_and_check_scripts_exist() {
    for path in [
        "tools/python/stage_licences.sh",
        "tools/python/check_wheel_licences.py",
    ] {
        assert!(
            Path::new(env!("CARGO_MANIFEST_DIR")).join(path).is_file(),
            "{path}"
        );
    }
}
