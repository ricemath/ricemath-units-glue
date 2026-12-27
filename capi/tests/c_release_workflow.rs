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

fn entries(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut target = String::new();
    for line in text.lines() {
        let line = line.trim();
        if let Some(v) = line.strip_prefix("- target:") {
            target = v.trim().to_string();
        } else if let Some(v) = line.strip_prefix("level:") {
            out.push((target.clone(), v.trim().to_string()));
        }
    }
    out
}

#[test]
fn matrix_has_ten_entries() -> Result<(), String> {
    let found = entries(&workflow().map_err(|e| e.to_string())?);
    assert_eq!(found.len(), 10, "{found:?}");
    let baseline = found.iter().filter(|(_, l)| l == "baseline").count();
    assert_eq!(baseline, 6);
    assert!(found.contains(&("aarch64-pc-windows-msvc".into(), "baseline".into())));
    for target in ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"] {
        for level in ["x86-64-v3", "x86-64-v4"] {
            assert!(
                found.contains(&(target.into(), level.into())),
                "{target} {level}"
            );
        }
    }
    Ok(())
}

#[test]
fn level_build_flags_and_count() -> Result<(), String> {
    let text = workflow().map_err(|e| e.to_string())?;
    assert!(text.contains("RUSTFLAGS=\"-C target-cpu=$LEVEL -C target-feature=-fma\""));
    assert!(!text.contains("target-cpu=native"));
    assert!(text.contains("test \"${#archives[@]}\" -eq 10"));
    assert!(text.contains("-eq 10") && !text.contains("-eq 5"));
    assert!(text.contains("built and not run"));
    assert!(text.contains("RICEMATH_UNITS_GLUE_LIB=") && text.contains("test_replay.py"));
    assert!(text.contains("-arch=$arch -host_arch=$arch"));
    assert!(text.contains("windows-11-arm"));
    Ok(())
}

#[test]
fn page_has_archive_table() -> Result<(), String> {
    let page = fs::read_to_string(root().join("docs/c-api.md")).map_err(|e| e.to_string())?;
    let normal = page.find("| Normal (baseline)").ok_or("no normal row")?;
    let v3 = page.find("| x86-64-v3").ok_or("no v3 row")?;
    let v4 = page.find("| x86-64-v4").ok_or("no v4 row")?;
    assert!(normal < v3 && normal < v4);
    assert!(page.contains("/lib64/ld-linux-x86-64.so.2 --help"));
    Ok(())
}

use core::fmt::Write as _;

fn public_headers() -> Result<Vec<String>, String> {
    let mut names = Vec::new();
    for entry in fs::read_dir(root().join("capi/include")).map_err(|e| e.to_string())? {
        let name = entry.map_err(|e| e.to_string())?.file_name();
        let name = name.to_string_lossy().to_string();
        let is_header = std::path::Path::new(&name)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("h"));
        if is_header {
            names.push(name);
        }
    }
    names.sort();
    Ok(names)
}

/// The headers of capi/include/ that the archive listing does not hold.
fn missing_headers(listing: &str, headers: &[String]) -> Vec<String> {
    headers
        .iter()
        .filter(|h| {
            !listing
                .lines()
                .any(|l| l.ends_with(&format!("include/{h}")))
        })
        .cloned()
        .collect()
}

#[test]
fn stage_copies_every_public_header() -> Result<(), String> {
    let text = workflow().map_err(|e| e.to_string())?;
    assert!(text.contains("cp capi/include/*.h \"$package/include/\""));
    assert!(!text.contains("cp capi/include/\"$LIB_HEADER\""));
    if public_headers()?.is_empty() {
        return Err("no public header in capi/include/".to_string());
    }
    Ok(())
}

#[test]
fn test_step_compares_archive_with_headers() -> Result<(), String> {
    let text = workflow().map_err(|e| e.to_string())?;
    assert!(text.contains("for h in capi/include/*.h; do"));
    assert!(text.contains("is not in $f"));
    // The present check of the named header stays.
    assert!(text.contains("grep -q \"include/$LIB_HEADER\" listing.txt"));
    Ok(())
}

#[test]
fn every_header_is_in_a_full_listing() -> Result<(), String> {
    let headers = public_headers()?;
    let mut listing = String::new();
    for h in &headers {
        let _ = writeln!(listing, "ricemath-units-glue-capi-1.0.0-x/include/{h}");
    }
    assert_eq!(missing_headers(&listing, &headers), Vec::<String>::new());
    Ok(())
}

#[test]
fn archive_without_a_header_is_reported() -> Result<(), String> {
    let headers = public_headers()?;
    let first = headers.first().ok_or("no public header")?;
    let mut listing = String::new();
    for h in headers.iter().skip(1) {
        let _ = writeln!(listing, "pkg/include/{h}");
    }
    assert_eq!(missing_headers(&listing, &headers), vec![first.clone()]);
    Ok(())
}

#[test]
fn headers_compile_alone_and_together() -> Result<(), String> {
    let text = workflow().map_err(|e| e.to_string())?;
    assert!(text.contains("-std=c99 -Wall -Wextra -Werror -pedantic"));
    assert!(text.contains("c++ -std=c++11 -Wall -Wextra -Werror -pedantic"));
    assert!(text.contains("alone-$name.c"));
    assert!(text.contains("all.c") && text.contains("all.cpp"));
    assert!(text.contains("\"$PACKAGE/lib/$STATIC\""));
    Ok(())
}
