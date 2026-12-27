//! Given the workflow .github/workflows/nuget.yml and the package project, when they are read,
//! then only a `v*` tag publishes, each action has a full commit id, no `uses:` line names a
//! workflow of another repository, and the package fields and version match Cargo.toml.
use std::fs;
use std::path::Path;

fn read(path: &str) -> Result<String, String> {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
        .map_err(|e| format!("{path}: {e}"))
}

fn uses_lines(text: &str) -> Vec<&str> {
    text.lines()
        .map(str::trim_start)
        .map(|l| l.strip_prefix("- ").unwrap_or(l))
        .filter_map(|l| l.strip_prefix("uses:"))
        .map(str::trim)
        .collect()
}

fn check(text: &str) -> Result<(), String> {
    for line in uses_lines(text) {
        let action = line.split_whitespace().next().unwrap_or("");
        let (name, rev) = action
            .split_once('@')
            .ok_or("uses line has no @ revision")?;
        let full = rev.len() == 40
            && rev
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        if !full {
            return Err(format!("not a full commit id: {line}"));
        }
        if name.starts_with("ricemath/") || name.contains(".github/workflows/") {
            return Err(format!("workflow of another repository: {line}"));
        }
    }
    let publish = text
        .split("\n  publish:\n")
        .nth(1)
        .ok_or("no publish job")?;
    let gate = publish
        .lines()
        .find(|l| l.trim_start().starts_with("if:"))
        .ok_or("publish has no if")?;
    if !(gate.contains("github.ref_type == 'tag'")
        && gate.contains("startsWith(github.ref_name, 'v')"))
    {
        return Err("publish is not limited to a v tag".into());
    }
    if !publish.contains("environment: nuget") || publish.contains("workflow_dispatch") {
        return Err("publish job must use the environment nuget and not the manual start".into());
    }
    if text.matches("nuget push").count() != 1 {
        return Err("exactly one push step expected".into());
    }
    Ok(())
}

#[test]
fn workflow_passes() -> Result<(), String> {
    check(&read(".github/workflows/nuget.yml")?)
}

#[test]
fn unpinned_action_fails() -> Result<(), String> {
    let text = read(".github/workflows/nuget.yml")?;
    let bad = text.replacen(
        "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "actions/checkout@v7",
        1,
    );
    assert!(check(&bad).is_err());
    Ok(())
}

#[test]
fn foreign_workflow_and_any_branch_publish_fail() -> Result<(), String> {
    let text = read(".github/workflows/nuget.yml")?;
    let zeros = "0".repeat(40);
    let foreign = format!("{text}\n      - uses: ricemath/x/.github/workflows/a.yml@{zeros}\n");
    assert!(check(&foreign).is_err());
    let any = text.replacen("startsWith(github.ref_name, 'v')", "true", 1);
    assert!(check(&any).is_err());
    Ok(())
}

#[test]
fn package_fields_match_cargo_toml() -> Result<(), String> {
    let cargo = read("Cargo.toml")?;
    let version = cargo
        .lines()
        .find_map(|l| l.strip_prefix("version = \"")?.strip_suffix('"'))
        .ok_or("no version in Cargo.toml")?;
    let project = read("csharp/src/RiceMath.UnitsGlue.csproj")?;
    for need in [
        format!("<Version>{version}</Version>"),
        "<PackageLicenseExpression>MIT OR Apache-2.0</PackageLicenseExpression>".to_string(),
        "<PackageReadmeFile>README.md</PackageReadmeFile>".to_string(),
        "<RepositoryUrl>https://github.com/ricemath/ricemath-units-glue</RepositoryUrl>"
            .to_string(),
        "<PackageId>RiceMath.UnitsGlue</PackageId>".to_string(),
    ] {
        assert!(project.contains(&need), "missing {need}");
    }
    assert!(
        !project.contains("<PackageReference"),
        "package has a dependency"
    );
    Ok(())
}

// Given the VB gate build loop, when both projects build, then each uses a compiler in the gate sandbox.
#[test]
fn vb_builds_use_compilers_in_gate_sandbox() -> Result<(), String> {
    let script = read("tools/vb_gate.sh")?;
    let start = script.find("for project in ").ok_or("no VB build loop")?;
    let body = script.get(start..).ok_or("no VB build loop body")?;
    let end = body.find("\ndone").ok_or("no end of VB build loop")?;
    let body = body.get(..end + "\ndone".len()).ok_or("invalid VB loop")?;
    // A stand-in compiler refuses builds delegated to a process outside the gate's sandbox.
    let harness = format!(
        r#"set -euo pipefail
        dotnet() {{
          if [ "$1" = build ]; then
            case " $* " in
              *" -p:UseSharedCompilation=false "*) ;;
              *) echo 'compiler would run outside the gate sandbox' >&2; return 16 ;;
            esac
            case " $* " in
              *" --no-restore "*) ;;
              *) return 17 ;;
            esac
            case " $* " in
              *" -warnaserror "*) ;;
              *) return 18 ;;
            esac
            printf '%s\n' "$2"
          fi
        }}
        {body}
        "#
    );
    let out = std::process::Command::new("/bin/bash")
        .args(["-c", &harness])
        .output()
        .map_err(|error| error.to_string())?;
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "vb/tests/RiceMath.UnitsGlue.Vb.Tests.vbproj\nvb/example/Example.vbproj\n"
    );
    Ok(())
}
