//! Given the workflow .github/workflows/release-ci.yml, when it is read, then each of the three
//! jobs tests the unpacked package, the native and Alpine jobs check for exactly one .crate file,
//! and the Windows path goes through cygpath.
#![cfg(test)]

use std::fs;
use std::path::PathBuf;

fn workflow() -> String {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.github/workflows/release-ci.yml");
    fs::read_to_string(path).expect("read release-ci.yml")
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
