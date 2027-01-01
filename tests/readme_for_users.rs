//! The README is the crates.io page: checks that it is written for users of the crate.

mod generated_forms;

const README: &str = include_str!("../README.md");

fn line_of(heading: &str) -> Option<usize> {
    README.lines().position(|line| line == heading)
}

#[test]
fn readme_starts_with_the_crate_name_and_a_description() {
    // Given the README, when read, then the crate name comes first and a description follows.
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-units-glue"));
    assert_eq!(lines.next(), Some(""));
    assert!(
        lines
            .next()
            .is_some_and(|line| line.starts_with("**Languages:**"))
    );
    assert_eq!(lines.next(), Some(""));
    assert!(
        lines
            .next()
            .is_some_and(|line| line.contains("Numbers in engineering have units"))
    );
}

#[test]
fn readme_has_the_user_sections_in_order() {
    // Given the README, when read, then the sections come in the planned order.
    let order = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let lines = order.map(line_of);
    assert!(lines.iter().all(Option::is_some), "a section is missing");
    assert!(lines.is_sorted(), "the sections are not in order");
    assert!(README.contains("cargo add ricemath-units-glue"));
    assert!(line_of("## Other languages").is_none());
    assert!(!README.contains("Citations and licence"));
}

#[test]
fn readme_start_has_languages_line_and_description_before_install() {
    // Given the README, when its start is read, then the Languages line and the description come first.
    let languages = README.find("**Languages:**");
    let description = README.find("Numbers in engineering have units");
    let install = README.find("\n## Install");
    assert!(languages.is_some() && languages < description && description < install);
}

#[test]
fn readme_has_release_notes_with_dates_and_the_footer() {
    // Given the README, when searched, then it has dated release notes and the footer.
    for text in [
        "### 0.1.2 (2026-12-14)",
        "### 0.1.1 (2026-12-08)",
        "### 0.1.0 (2026-12-08)",
        "justanyone.com",
        "Copyright (c) 2026",
        "LICENSE-MIT",
        "LICENSE-APACHE",
    ] {
        assert!(README.contains(text), "README lacks {text}");
    }
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
    for relative in ["](docs/", "](src/", "](spec/"] {
        assert!(!README.contains(relative), "relative link {relative}");
    }
}

#[test]
fn readme_has_a_full_section_for_each_function() {
    // Given the root functions, when the README is read, then each has a section with every part.
    let root = include_str!("../src/lib.rs");
    // Generated number forms share the plain function's user documentation.
    let generated = generated_forms::names();
    for line in root.lines().filter(|line| line.starts_with("pub use ")) {
        let Some((_, names)) = line.split_once('{') else {
            continue;
        };
        for name in names.trim_end_matches("};").split(',').map(str::trim) {
            if !name.starts_with(char::is_lowercase) || generated.contains(name) {
                continue;
            }
            let (_, rest) = README
                .split_once(&format!("\n### `{name}`\n"))
                .unwrap_or(("", ""));
            let section = rest.split("\n### ").next().unwrap_or("");
            for part in [
                "**In plain words:**",
                "**Call:**",
                "**Inputs:**",
                "**Result:**",
                "**Errors:**",
                "**Example:**",
                "**Method:**",
            ] {
                assert!(section.contains(part), "{name}: no {part}");
            }
        }
    }
}

#[test]
fn readme_has_no_text_about_the_work_on_the_repository() {
    // Given the README, when searched, then no work or publish state text occurs.
    for text in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(text), "README contains {text}");
    }
}
