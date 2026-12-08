//! The README is the crates.io page: checks that it is written for users of the crate.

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
            .is_some_and(|line| line.contains("converts values between SI and US customary units"))
    );
}

#[test]
fn readme_has_the_user_sections_in_order() {
    // Given the README, when read, then install comes before the example and the licence.
    let install = line_of("## Install");
    let example = line_of("## Example");
    let licence = line_of("## Citations and licence");
    assert!(install.is_some() && install < example && example < licence);
    assert!(README.contains("cargo add ricemath-units-glue"));
    if let Some(other) = line_of("## Other languages") {
        assert!(example.is_some_and(|line| line < other));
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

#[test]
fn readme_has_a_header_status_and_link_for_each_language() {
    // Given the language section, when read, then each language has a status and its document.
    let section = README
        .split_once("\n## Other languages\n")
        .and_then(|(_, rest)| rest.split_once("\n## "))
        .map_or("", |(section, _)| section);
    let expected = [
        ("Python", "docs/python.md"),
        ("C", "docs/c-api.md"),
        ("WebAssembly and JavaScript", "docs/wasm.md"),
        ("Go", "docs/go.md"),
        ("Perl", "docs/perl.md"),
        ("Excel (Office add-in)", "docs/excel.md"),
        ("Excel (XLL add-in)", "docs/excel-xll.md"),
        ("MATLAB and Octave", "docs/matlab.md"),
    ];
    let blocks = section.split("### ").skip(1).collect::<Vec<_>>();
    assert_eq!(blocks.len(), expected.len());
    for (block, (language, document)) in blocks.iter().zip(expected) {
        assert_eq!(block.lines().next(), Some(language));
        assert!(
            block.contains("Status: complete, not yet published.")
                || block.contains("Status: partial."),
            "{language}: no status"
        );
        assert!(
            block.contains(&format!("See [{document}]({document}).")),
            "{language}: no link"
        );
    }
}
