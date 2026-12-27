//! Given the workflow .github/workflows/release-ci.yml, when it is read, then each of the three
//! jobs tests the unpacked package, the native and Alpine jobs check for exactly one .crate file,
//! and the Windows path goes through cygpath.
#![cfg(test)]

use std::fs;
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn workflow() -> String {
    fs::read_to_string(root().join(".github/workflows/release-ci.yml"))
        .expect("read release-ci.yml")
}

fn check_c_test_coverage(text: &str) -> Result<(), String> {
    for name in ["native", "musl", "emulated"] {
        let body = job(text, name);
        let runs_all = if name == "emulated" {
            body.contains("cross test --release --locked --target ${{ matrix.target }} -p \"$LIB_CAPI_PACKAGE\"")
        } else {
            body.contains("cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"")
        };
        if !runs_all {
            return Err(format!("{name}: does not run all C package test targets"));
        }
        let command = body
            .lines()
            .find(|line| {
                if name == "emulated" {
                    line.contains("cross test --release --locked --target")
                } else {
                    line.contains("cargo test --release --locked -p")
                }
            })
            .ok_or_else(|| format!("{name}: C package test command is not a standalone step"))?;
        if command.contains("--test ") {
            return Err(format!(
                "{name}: C package test command filters test targets"
            ));
        }
    }

    let exceptions = text
        .lines()
        .find_map(|line| {
            line.trim()
                .strip_prefix("LIB_CAPI_TEST_EXCEPTIONS: '")
                .and_then(|value| value.strip_suffix('\''))
        })
        .ok_or("missing C test exception list")?;
    let mut exception_names = Vec::new();
    for exception in exceptions.split(';') {
        let (file, reason) = exception
            .trim()
            .split_once(": ")
            .ok_or("C test exception needs a file and reason")?;
        if file.is_empty() || reason.is_empty() {
            return Err("C test exception needs a file and reason".into());
        }
        exception_names.push(file);
    }

    let test_dir = root().join("capi/tests");
    for entry in fs::read_dir(test_dir).map_err(|error| error.to_string())? {
        let entry = entry.map_err(|error| error.to_string())?;
        let path = entry.path();
        if path.extension().is_some_and(|extension| extension == "rs") {
            let file = path
                .file_name()
                .and_then(|name| name.to_str())
                .ok_or("non-UTF8 C test filename")?;
            for name in ["native", "musl", "emulated"] {
                let body = job(text, name);
                let command = if name == "emulated" {
                    "cross test --release --locked --target ${{ matrix.target }} -p \"$LIB_CAPI_PACKAGE\""
                } else {
                    "cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\""
                };
                if !body.contains(command) && !exception_names.contains(&file) {
                    return Err(format!("{file}: no {name} C test job or exception"));
                }
            }
        }
    }
    for file in exception_names {
        if !root().join("capi/tests").join(file).is_file() {
            return Err(format!("exception names missing C test {file}"));
        }
    }
    Ok(())
}

fn job<'a>(text: &'a str, name: &str) -> &'a str {
    let head = format!("\n  {name}:\n");
    let start = text.find(&head).expect("job present");
    let rest = &text[start + head.len()..];
    let end = rest
        .find("\n  emulated:\n")
        .filter(|_| name != "emulated")
        .or_else(|| rest.find("\n  musl:\n").filter(|_| name == "native"))
        .unwrap_or(rest.len());
    &rest[..end]
}

#[test]
fn each_job_tests_the_unpacked_package() {
    let text = workflow();
    for name in ["native", "musl", "emulated"] {
        let body = job(&text, name);
        assert!(
            body.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}: no package step"
        );
        assert!(body.contains("tar -xzf"), "{name}: package not unpacked");
        assert!(body.contains("unpacked"), "{name}: no unpacked folder");
    }
    assert!(job(&text, "emulated").contains("cross test --release --target ${{ matrix.target }}"));
    assert!(job(&text, "emulated").contains("CROSS_CONFIG"));
}

#[test]
fn native_and_alpine_check_for_exactly_one_crate_file() {
    let text = workflow();
    for name in ["native", "musl"] {
        assert!(
            job(&text, name).contains("expected exactly one .crate file"),
            "{name}"
        );
    }
}

#[test]
fn the_windows_path_goes_through_cygpath() {
    let text = workflow();
    assert!(job(&text, "native").contains("cygpath -u"));
}

#[test]
fn the_cross_config_has_the_qemu_runner_for_two_targets() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.github/cross.toml");
    let cfg = fs::read_to_string(path).expect("read cross.toml");
    for target in ["s390x-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu"] {
        let at = cfg
            .find(&format!("[target.{target}]"))
            .expect("target table");
        assert!(
            cfg[at..]
                .lines()
                .nth(1)
                .unwrap_or("")
                .contains("runner = \"native\""),
            "{target}"
        );
    }
}

#[test]
fn every_c_test_file_is_covered_by_each_platform_job() {
    let text = workflow();
    check_c_test_coverage(&text).unwrap();

    // Removing the C package test commands recreates the old workflow gap.
    let old = text
        .replace("cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"", "")
        .replace(
            "cross test --release --locked --target ${{ matrix.target }} -p \"$LIB_CAPI_PACKAGE\"",
            "",
        );
    assert!(check_c_test_coverage(&old).is_err());
}
