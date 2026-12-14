//! Given the workflow .github/workflows/c-release.yml and the page docs/c-api.md, when each is
//! read, then the release rules hold. A changed copy of the workflow fails the check.

use std::fs;
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn is_sha(s: &str) -> bool {
    s.len() == 40 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

fn check(text: &str) -> Result<(), String> {
    for needle in [
        "'v*'",
        "'c-v*'",
        "workflow_dispatch:",
        "SHA256SUMS.txt",
        "contents: read",
    ] {
        if !text.contains(needle) {
            return Err(format!("missing {needle}"));
        }
    }
    for target in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
    ] {
        if !text.contains(target) {
            return Err(format!("missing target {target}"));
        }
    }
    let mut uses = 0;
    for line in text
        .lines()
        .filter(|l| l.trim_start().trim_start_matches("- ").starts_with("uses:"))
    {
        uses += 1;
        let spec = line.split("uses:").nth(1).unwrap_or("").trim();
        let sha = spec
            .split('@')
            .nth(1)
            .unwrap_or("")
            .split_whitespace()
            .next()
            .unwrap_or("");
        if !is_sha(sha) {
            return Err(format!("unpinned: {line}"));
        }
    }
    if uses == 0 {
        return Err("no uses lines".into());
    }
    let release = text
        .split("\n  release:\n")
        .nth(1)
        .ok_or("no release job")?;
    let gate = release
        .lines()
        .find(|l| l.trim_start().starts_with("if:"))
        .ok_or("release has no if")?;
    if !gate.contains("github.event_name == 'push' &&") {
        return Err("release job is not gated on push".into());
    }
    if release.contains("workflow_dispatch") {
        return Err("release job names workflow_dispatch".into());
    }
    Ok(())
}

fn workflow() -> Result<String, std::io::Error> {
    fs::read_to_string(root().join(".github/workflows/c-release.yml"))
}

#[test]
fn workflow_passes() -> Result<(), String> {
    check(&workflow().map_err(|e| e.to_string())?)
}

#[test]
fn removed_sha_pin_fails() -> Result<(), String> {
    let text = workflow().map_err(|e| e.to_string())?;
    let bad = text.replacen(
        "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "actions/checkout@v7",
        1,
    );
    assert!(check(&bad).is_err());
    Ok(())
}

#[test]
fn dispatch_release_fails() -> Result<(), String> {
    let text = workflow().map_err(|e| e.to_string())?;
    let bad = text.replacen("github.event_name == 'push' && ", "", 1);
    assert!(check(&bad).is_err());
    Ok(())
}

#[test]
fn page_has_archive_section() -> Result<(), String> {
    let page = fs::read_to_string(root().join("docs/c-api.md")).map_err(|e| e.to_string())?;
    for needle in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-units-glue/releases",
        "ricemath-units-glue-capi-<version>-<target>",
        "sha256sum -c SHA256SUMS.txt",
    ] {
        assert!(page.contains(needle), "missing {needle}");
    }
    Ok(())
}
