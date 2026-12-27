//! Given the C page docs/c-api.md, when each C example block that has a text block after it is
//! built and run, then its output equals the text block.
mod tool_present;
use tool_present::tool_present;

use core::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

type TestResult = Result<(), Box<dyn Error>>;

const PRE: &str = "#include <stdint.h>\n#include <stdio.h>\n#include <string.h>\n#include \"ricemath_unitsglue.h\"\n\nint main(void) {\n";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Returns each (code, expected output) pair: a `c` block followed by a `text` block.
fn pairs(page: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    let mut lines = page.lines().peekable();
    while let Some(line) = lines.next() {
        if line != "```c" {
            continue;
        }
        let code: Vec<&str> = lines.by_ref().take_while(|l| *l != "```").collect();
        while lines.next_if(|l| l.is_empty()).is_some() {}
        if lines.next_if(|l| *l == "```text").is_some() {
            let out: Vec<&str> = lines.by_ref().take_while(|l| *l != "```").collect();
            found.push((code.join("\n"), out.join("\n")));
        }
    }
    found
}

fn library() -> Result<PathBuf, Box<dyn Error>> {
    let target_dir = std::env::var_os("CARGO_TARGET_DIR").map_or_else(
        || root().join("target"),
        |path| {
            let path = PathBuf::from(path);
            if path.is_absolute() {
                path
            } else {
                root().join(path)
            }
        },
    );
    let name = format!("{}ricemath_units_glue_capi.a", std::env::consts::DLL_PREFIX);
    let release = std::env::current_exe()?
        .ancestors()
        .find(|path| path.file_name().is_some_and(|part| part == "release"))
        .map(Path::to_path_buf);
    let archive = release
        .map(|path| path.join(&name))
        .filter(|path| path.is_file())
        .unwrap_or_else(|| target_dir.join("release").join(&name));
    if !archive.exists() {
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
        let status = Command::new(cargo)
            .args([
                "build",
                "--offline",
                "--release",
                "-p",
                "ricemath-units-glue-capi",
            ])
            .current_dir(root())
            .status()?;
        if !status.success() {
            return Err("the build of the C library failed".into());
        }
    }
    Ok(archive)
}

#[test]
#[cfg(all(
    unix,
    not(target_env = "musl"),
    not(any(
        target_arch = "x86",
        target_arch = "arm",
        target_arch = "s390x",
        target_arch = "riscv64",
        target_arch = "powerpc64"
    ))
))]
fn every_c_example_prints_the_text_after_it() -> TestResult {
    if !tool_present("cc", "--version") {
        return Ok(());
    }
    let page = fs::read_to_string(root().join("docs/c-api.md"))?;
    let found = pairs(&page);
    assert!(found.len() >= 19, "found {} examples", found.len());
    let archive = library()?;
    let dir = std::env::temp_dir().join(format!("unitsglue-c-page-{}", std::process::id()));
    fs::create_dir_all(&dir)?;
    for (n, (code, expected)) in found.iter().enumerate() {
        let source = dir.join(format!("example{n}.c"));
        let program = dir.join(format!("example{n}"));
        let body = if code.contains("int main") {
            code.clone()
        } else {
            format!("{PRE}{code}\n    return 0;\n}}\n")
        };
        fs::write(&source, body)?;
        let build = Command::new("cc")
            .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
            .arg(root().join("capi/include"))
            .arg(&source)
            .arg(&archive)
            .args(["-ldl", "-lpthread", "-lm", "-o"])
            .arg(&program)
            .output()?;
        assert!(
            build.status.success(),
            "example {n} does not build: {}",
            String::from_utf8_lossy(&build.stderr)
        );
        let run = Command::new(&program).output()?;
        assert!(run.status.success(), "example {n} fails");
        assert_eq!(
            String::from_utf8(run.stdout)?.trim_end(),
            expected,
            "example {n}"
        );
    }
    fs::remove_dir_all(&dir)?;
    Ok(())
}

#[test]
fn the_pair_finder_skips_a_block_without_output() {
    let page = "```c\nA\n```\n\n```text\nB\n```\n```c\nC\n```\ntext\n";
    assert_eq!(pairs(page), vec![("A".to_owned(), "B".to_owned())]);
}
