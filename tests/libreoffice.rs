//! Given the `LibreOffice` extension in `libreoffice/`, when its files, the fixture replay through
//! `bridge.py`, two builds and (when `soffice` and `unopkg` are installed) a headless Calc run are
//! checked, then each function is offered or listed with a reason, the results agree with the
//! fixtures, the two `.oxt` files have the same bytes and each generated cell has its value.
mod tool_present;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use tool_present::tool_present;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn python(args: &[&str]) -> Result<Output, String> {
    Command::new("python3")
        .arg("-I")
        .args(args)
        .current_dir(root())
        .output()
        .map_err(|e| format!("python3: {e}"))
}

fn run_ok(args: &[&str]) -> Result<String, String> {
    let out = python(args)?;
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    if out.status.success() {
        Ok(text)
    } else {
        Err(format!(
            "{args:?}: {text}{}",
            String::from_utf8_lossy(&out.stderr)
        ))
    }
}

/// Builds the C library (a no-op when it is current) and returns the shared library path.
fn library() -> Result<PathBuf, String> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let built = Command::new(cargo)
        .args([
            "build",
            "--offline",
            "--locked",
            "--release",
            "-p",
            "ricemath-units-glue-capi",
        ])
        .current_dir(root())
        .status()
        .map_err(|e| format!("cargo: {e}"))?;
    if !built.success() {
        return Err("the C library does not build".to_string());
    }
    let target =
        std::env::var_os("CARGO_TARGET_DIR").map_or_else(|| root().join("target"), PathBuf::from);
    let name = if cfg!(windows) {
        "ricemath_units_glue_capi.dll"
    } else if cfg!(target_os = "macos") {
        "libricemath_units_glue_capi.dylib"
    } else {
        "libricemath_units_glue_capi.so"
    };
    Ok(target.join("release").join(name))
}

fn platform() -> &'static str {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "aarch64") => "linux-arm64",
        ("macos", "aarch64") => "macos-arm64",
        ("macos", _) => "macos-x86_64",
        ("windows", _) => "windows-x86_64",
        _ => "linux-x86_64",
    }
}

fn scratch(name: &str) -> Result<PathBuf, String> {
    let dir = std::env::temp_dir().join(format!("unitsglue-lo-{}-{name}", std::process::id()));
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

fn build(out: &Path, lib: &Path) -> Result<(), String> {
    let arg = format!("{}={}", platform(), lib.display());
    let out = out.to_string_lossy();
    run_ok(&["tools/build_oxt.py", &out, "--lib", &arg]).map(|_| ())
}

#[test]
fn generated_files_are_current() -> Result<(), String> {
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    run_ok(&["tools/gen_libreoffice.py", "--check"]).map(|_| ())
}

#[test]
fn each_function_is_offered_or_listed_with_a_reason() -> Result<(), String> {
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    let text = run_ok(&["libreoffice/tests/files_check.py"])?;
    assert!(text.contains(" 0 problems"), "{text}");
    Ok(())
}

/// Given the bulk table, when Calc looks up metadata, then ids, shapes and errors agree.
#[test]
fn bulk_metadata_replays_the_native_table() -> Result<(), String> {
    if !root().join("libreoffice/bridge.py").is_file() {
        println!("LibreOffice metadata test not run: language folder is not installed");
        return Ok(());
    }
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    let lib = library()?;
    run_ok(&[
        "-c",
        r#"
import re
import sys
from pathlib import Path

sys.path.insert(0, 'libreoffice')
import bridge

bridge.load(sys.argv[1])
source = Path('src/bulk.rs').read_text(encoding='utf-8')
entries = re.findall(
    r'BulkFunction\s*\{\s*id:\s*(\d+),\s*name:\s*"([^"]+)",'
    r'\s*inputs:\s*&\[([^\]]*)\],\s*outputs:\s*&\[([^\]]*)\]', source,
)
assert entries
for identifier, name, inputs, outputs in entries:
    count = lambda text: len(re.findall(r'"[^"]+"', text))
    assert bridge.call('bulkFind', name) == int(identifier), name
    assert bridge.call('bulkShape', int(identifier)) == count(inputs) + 256 * count(outputs)
for name in ('', 'CONVERT', 'convert ', 'unknown', 'µ', 'convert\0'):
    assert bridge.call('bulkFind', name) == -1, name
for identifier in (3, 2**31, 2**32 - 1):
    assert bridge.call('bulkShape', identifier) == -1, identifier
for identifier in (-1, 0.5, float('nan'), float('inf'), -float('inf'), 2**32, True, '0'):
    assert bridge.call('bulkShape', identifier) == '#INVALID_INPUT: function', identifier
assert bridge.call('bulkShape', None) == '#INVALID_INPUT: functionId'
for name in (True, 0, None):
    assert bridge.call('bulkFind', name) == '#INVALID_INPUT: name', name
"#,
        &lib.to_string_lossy(),
    ])
    .map(|_| ())
}

#[test]
fn fixtures_replay_through_the_bridge() -> Result<(), String> {
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    let lib = library()?;
    let text = run_ok(&["libreoffice/tests/replay.py", &lib.to_string_lossy()])?;
    assert!(text.contains(" 0 failed"), "{text}");
    Ok(())
}

#[test]
fn two_builds_have_the_same_bytes() -> Result<(), String> {
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    let lib = library()?;
    let dir = scratch("twice")?;
    let (a, b) = (dir.join("a.oxt"), dir.join("b.oxt"));
    build(&a, &lib)?;
    build(&b, &lib)?;
    let same =
        fs::read(&a).map_err(|e| e.to_string())? == fs::read(&b).map_err(|e| e.to_string())?;
    assert!(same, "the two .oxt files differ");
    Ok(())
}

#[test]
fn calc_cells_have_the_expected_values() -> Result<(), String> {
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    if !tool_present("soffice", "--version") || !tool_present("unopkg", "--version") {
        return Ok(());
    }
    let lib = library()?;
    let dir = scratch("calc")?;
    let oxt = dir.join("unitsglue.oxt");
    build(&oxt, &lib)?;
    let text = run_ok(&[
        "libreoffice/tests/soffice_test.py",
        &oxt.to_string_lossy(),
        &lib.to_string_lossy(),
    ])?;
    println!("{}", text.trim());
    assert!(text.contains("LibreOffice test ran:"), "{text}");
    Ok(())
}

/// Given the five refactored files, when Ruff checks standard v1, then no finding remains.
#[test]
fn bridge_and_test_helpers_have_no_lint_findings() -> Result<(), String> {
    let output = Command::new("ruff")
        .args([
            "check",
            "--config",
            "tools/lint/ruff.toml",
            "libreoffice/bridge.py",
            "libreoffice/addin.py",
            "libreoffice/tests/soffice_test.py",
            "libreoffice/tests/replay.py",
            "libreoffice/tests/files_check.py",
        ])
        .current_dir(root())
        .output()
        .map_err(|e| e.to_string())?;
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(())
}

/// Given helper edge cases, when exercised without Calc, then their observable results agree.
#[test]
fn helper_errors_xml_and_process_capture() -> Result<(), String> {
    run_ok(&[
        "-c",
        r#"
import asyncio
import runpy
import sys
from xml.parsers.expat import ExpatError
from unittest.mock import patch

files = runpy.run_path('libreoffice/tests/files_check.py')
nodes = files['_xml_nodes']
assert nodes(b'<root xmlns:oor="urn:test"><node oor:name="x"/><node/></root>') == {'x', ''}
for malformed in (b'<root>', b'<unknown:root/>'):
    try:
        nodes(malformed)
    except ExpatError:
        pass
    else:
        raise AssertionError('malformed XML accepted')

helpers = runpy.run_path('libreoffice/tests/soffice_test.py')
bridge = helpers['bridge']
assert bridge.call('missing') == '#UNKNOWN_FUNCTION: missing'
assert bridge.call('convertText', 1, None, 'm') == '#INVALID_INPUT: from'
assert bridge.call('parseUnit', 1) == '#INVALID_INPUT: text'
assert bridge.Failure('INVALID_INPUT', 'value').text() == '#INVALID_INPUT: value'
assert bridge.Failure('NO_VALUE', '').text() == '#NO_VALUE'
assert helpers['cell'](0, 0, 'a&b').count('a&amp;b') == 1
assert helpers['same']('1.0000000001', 1.0)
assert not helpers['same']('text', 1.0)

async def check_process():
    result = await helpers['_run_process']([
        sys.executable, '-c',
        'import sys; print("out"); print("err", file=sys.stderr); sys.exit(7)',
    ])
    assert result.returncode == 7
    assert result.stdout == 'out\n'
    assert result.stderr == 'err\n'

    async def timeout_wait(tasks, timeout):
        assert timeout == 300
        return set(), set(tasks)

    with patch.object(asyncio, 'wait', side_effect=timeout_wait):
        try:
            await helpers['_run_process']([
                sys.executable, '-c', 'import time; time.sleep(30)',
            ])
        except helpers['subprocess'].TimeoutExpired as error:
            assert error.timeout == 300
            assert isinstance(error.stdout, bytes)
            assert isinstance(error.stderr, bytes)
        else:
            raise AssertionError('timeout was not reported')

asyncio.run(check_process())
"#,
    ])
    .map(|_| ())
}
