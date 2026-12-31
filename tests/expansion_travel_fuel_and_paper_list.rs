//! Validate the travel, fuel and paper proposal without implementing its functions.
#![cfg(test)]

use std::collections::BTreeSet;
use std::path::Path;

const PAGE: &str = "docs/expansion/travel-fuel-and-paper.md";
const SAMPLE: &str = "# Travel, fuel and paper sizes: function list\n\
## Part 1: Travel\n\
### sample_speed\n\
Inputs: distance [km], range [0, infinity); time [h], range (0, infinity).\n\
Result: speed [km/h].\n\
Formula: speed = distance / time.\n\
Errors: nonfinite input, invalid range, unrepresentable result.\n\
- 10 km, 2 h -> 5 km/h; check: 5 * 2 = 10.\n\
- 20 km, 2 h -> 10 km/h; check: 10 * 2 = 20.\n\
- 30 km, 2 h -> 15 km/h; check: 15 * 2 = 30.\n\
Derivation: distance = speed * time.\n";

/// Read a repository file at runtime, allowing its absence from the packaged crate.
fn repository_text(relative: &str) -> Option<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    match std::fs::read_to_string(&path) {
        Ok(text) => Some(text),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            println!("proposal check: {relative} absent in unpacked package; skipped");
            None
        }
        Err(error) => panic!("cannot read {relative}: {error}"),
    }
}

/// Require a named input, bracketed unit and a nonempty two-ended interval.
fn input_has_range(input: &str) -> bool {
    let Some((quantity, range)) = input.split_once(", range ") else {
        return false;
    };
    let Some((name, unit)) = quantity.split_once(" [") else {
        return false;
    };
    if name.trim().is_empty() || !unit.ends_with(']') || unit == "]" {
        return false;
    }
    let range = range.trim_end_matches('.').trim_end_matches(" inclusive");
    if !(range.starts_with('[') || range.starts_with('('))
        || !(range.ends_with(']') || range.ends_with(')'))
    {
        return false;
    }
    let Some((lower, upper)) = range.split_once(',') else {
        return false;
    };
    lower.chars().count() > 1 && upper.trim().chars().count() > 1
}

/// Check the explicit fields of one proposed function and retain its name in diagnostics.
fn check_block(name: &str, body: &str) -> Result<(), String> {
    let fail = |reason| Err(format!("{name}: {reason}"));
    if name.is_empty()
        || !name.starts_with(|c: char| c.is_ascii_lowercase())
        || !name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c == '_' || c.is_ascii_digit())
    {
        return fail("expected a snake_case name");
    }
    let inputs = body.lines().find_map(|line| line.strip_prefix("Inputs: "));
    let Some(inputs) = inputs else {
        return fail("missing inputs with ranges");
    };
    if inputs
        .split(';')
        .any(|input| !input_has_range(input.trim()))
    {
        return fail("each input needs a unit and range");
    }
    for field in ["Result: ", "Formula: ", "Errors: "] {
        if !body.lines().any(|line| {
            line.strip_prefix(field)
                .is_some_and(|v| !v.trim().is_empty())
        }) {
            return fail(&format!("missing {field}"));
        }
    }
    let worked = body
        .lines()
        .filter(|line| {
            line.starts_with("- ") && line.contains(" -> ") && line.contains("; check: ")
        })
        .count();
    if worked < 3 {
        return fail("fewer than three worked values with second checks");
    }
    if !body.lines().any(|line| {
        ["Source: ", "Derivation: ", "Definition: "]
            .iter()
            .any(|field| {
                line.strip_prefix(field)
                    .is_some_and(|v| !v.trim().is_empty())
            })
    }) {
        return fail("missing source, derivation or definition");
    }
    Ok(())
}

/// Validate only function blocks inside numbered parts, keeping headings out of names.
fn check_list(text: &str, existing: &BTreeSet<String>) -> Result<usize, String> {
    if text.lines().next() != Some("# Travel, fuel and paper sizes: function list") {
        return Err("wrong first line".into());
    }
    let mut names = BTreeSet::new();
    let mut counts = Vec::new();
    for section in text.split("\n## ").skip(1) {
        let Some((heading, body)) = section.split_once('\n') else {
            continue;
        };
        if !heading.starts_with("Part ") {
            continue;
        }
        let mut count = 0;
        let body = format!("\n{body}");
        for block in body.split("\n### ").skip(1) {
            let Some((name, body)) = block.split_once('\n') else {
                return Err(format!("{block}: missing function body"));
            };
            if !names.insert(name.to_owned()) {
                return Err(format!("{name}: duplicate name"));
            }
            if existing.contains(name) {
                return Err(format!("{name}: already a public function of src/"));
            }
            check_block(name, body)?;
            count += 1;
        }
        if count == 0 || count > 14 {
            return Err(format!(
                "{heading}: expected 1 to 14 functions, got {count}"
            ));
        }
        counts.push(count);
    }
    if counts.is_empty() || counts.iter().rev().skip(1).any(|count| *count < 10) {
        return Err("each nonfinal part needs 10 to 14 functions".into());
    }
    Ok(names.len())
}

/// Extract public function names, including qualifiers and multiline declarations.
fn public_names(source: &str) -> BTreeSet<String> {
    let code = source
        .lines()
        .map(|line| line.split_once("//").map_or(line, |p| p.0))
        .collect::<Vec<_>>()
        .join("\n");
    let mut tokens = code.split_whitespace();
    let mut names = BTreeSet::new();
    while let Some(token) = tokens.next() {
        if token != "pub" {
            continue;
        }
        let next = tokens
            .by_ref()
            .find(|value| !matches!(*value, "const" | "async" | "unsafe"));
        if next == Some("fn") {
            if let Some(name) = tokens.next() {
                names.insert(name.split(['(', '<']).next().unwrap_or(name).to_owned());
            }
        }
    }
    names
}

/// Read all Rust source modules, including generated modules, without following links.
fn source_names(folder: &Path) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for entry in std::fs::read_dir(folder).expect("source directory readable") {
        let entry = entry.expect("source entry readable");
        let path = entry.path();
        let kind = entry.file_type().expect("source file type readable");
        if kind.is_dir() {
            names.extend(source_names(&path));
        } else if kind.is_file() && path.extension().is_some_and(|ext| ext == "rs") {
            names.extend(public_names(
                &std::fs::read_to_string(path).expect("Rust source readable"),
            ));
        }
    }
    names
}

#[test]
fn proposal_blocks_have_ranges_formulas_examples_and_provenance() {
    // Given the proposal, when validated, then every block has the required fields.
    let Some(text) = repository_text(PAGE) else {
        return;
    };
    let count = check_list(&text, &BTreeSet::new()).expect("proposal blocks must be complete");
    assert!(count > 0);
}

#[test]
fn missing_worked_value_names_the_function() {
    // Given a block missing one example, when checked, then fail with the function name.
    assert_eq!(check_list(SAMPLE, &BTreeSet::new()), Ok(1));
    let bad = SAMPLE.replace("- 30 km, 2 h -> 15 km/h; check: 15 * 2 = 30.\n", "");
    assert_eq!(
        check_list(&bad, &BTreeSet::new()),
        Err("sample_speed: fewer than three worked values with second checks".into())
    );
}

#[test]
fn proposed_names_are_absent_from_existing_public_functions() {
    // Given src/, when compared with proposed names, then none is already public.
    let Some(text) = repository_text(PAGE) else {
        return;
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let names = source_names(&root.join("src"));
    assert!(names.contains("convert_text"));
    assert!(names.contains("convert_text_ratio"));
    check_list(&text, &names).expect("new functions must be absent from src/");
}

#[test]
fn malformed_fields_duplicates_oversized_parts_and_existing_names_fail() {
    // Given malformed proposals, when checked, then reject each independent defect.
    for field in [
        "range ",
        "Formula: ",
        "Result: ",
        "Errors: ",
        "Derivation: ",
    ] {
        let bad = SAMPLE.replace(field, "missing ");
        assert!(
            check_list(&bad, &BTreeSet::new()).is_err(),
            "accepted missing {field}"
        );
    }
    for missing_range in ["range .", "range [, infinity)", "range [0, ]"] {
        let bad = SAMPLE.replace("range [0, infinity)", missing_range);
        assert!(check_list(&bad, &BTreeSet::new()).is_err());
    }
    let block = SAMPLE.split_once("\n### ").expect("sample block").1;
    let duplicate = format!("{SAMPLE}\n### {block}");
    assert!(
        check_list(&duplicate, &BTreeSet::new())
            .unwrap_err()
            .contains("duplicate")
    );
    let mut oversized = SAMPLE.to_owned();
    for index in 1..15 {
        oversized.push_str("\n### ");
        oversized.push_str(&block.replace("sample_speed", &format!("speed_{index}")));
    }
    assert!(
        check_list(&oversized, &BTreeSet::new())
            .unwrap_err()
            .contains("got 15")
    );
    let existing = BTreeSet::from(["sample_speed".to_owned()]);
    assert!(
        check_list(SAMPLE, &existing)
            .unwrap_err()
            .contains("already a public function")
    );
    assert_eq!(
        public_names("pub const\nfn speed<T>() {}\npub(crate) fn hidden() {}"),
        BTreeSet::from(["speed".to_owned()])
    );
}
