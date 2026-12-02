//! Runnable README examples and checks for the documented public function index.

#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_units_glue::Error> {
    use ricemath_units_glue::{Dimension, Error, convert_text, converter, find_unit};
    let celsius = convert_text(32.0_f64, "degF", "degC")?;
    assert_eq!(celsius.to_bits(), 0.0_f64.to_bits());
    let metres = find_unit("m")?;
    let kilometres = find_unit("km")?;
    let to_km = converter::<f64>(&metres, &kilometres)?;
    let distance = to_km.apply(1000.0)?;
    assert!((distance - 1.0).abs() < f64::EPSILON);
    assert_eq!(metres.dimension(), Dimension::LENGTH);
    Ok::<(), Error>(())
}

#[test]
fn readme_indexes_every_root_function() {
    // Given root re-exports, when reading the README, then every function has an index row.
    let root = include_str!("../src/lib.rs");
    let readme = include_str!("../README.md");
    for line in root.lines().filter(|line| line.starts_with("pub use ")) {
        let Some((_, names)) = line.split_once('{') else {
            continue;
        };
        for name in names.trim_end_matches("};").split(',').map(str::trim) {
            if name.starts_with(char::is_lowercase) {
                assert!(readme.contains(&format!("| `{name}` |")), "missing {name}");
            }
        }
    }
}

#[test]
fn readme_rust_blocks_have_tested_bodies() {
    // Given README Rust blocks, when compared with this test file, then their bodies match.
    let readme = include_str!("../README.md");
    let tests = include_str!("doc_examples.rs")
        .lines()
        .map(str::trim)
        .collect::<Vec<_>>()
        .join("\n");
    for block in readme.split("```rust\n").skip(1) {
        let (body, _) = block.split_once("```").unwrap();
        assert!(tests.contains(body.trim()), "untested README example");
    }
}

#[test]
fn metadata_fields_meet_package_and_search_limits() {
    // Given package and repository metadata, when inspected, then search fields meet their limits.
    let package = include_str!("../Cargo.toml");
    let metadata = include_str!("../docs/metadata.toml");
    let description = |text: &str| {
        text.lines()
            .find(|line| line.starts_with("description = "))
            .unwrap()
            .split('"')
            .nth(1)
            .unwrap()
            .chars()
            .count()
    };
    assert!(description(package) <= 200);
    assert!(description(metadata) <= 350);
    for (text, key, minimum, maximum) in [
        (package, "keywords", 1, 5),
        (package, "categories", 1, 5),
        (metadata, "topics", 1, 20),
        (metadata, "search_phrases", 10, 20),
    ] {
        let (_, rest) = text.split_once(&format!("{key} = [")).unwrap();
        let (array, _) = rest.split_once(']').unwrap();
        let values = array.split('"').skip(1).step_by(2).collect::<Vec<_>>();
        assert!((minimum..=maximum).contains(&values.len()), "{key}");
        if key != "search_phrases" {
            assert!(values.iter().all(|value| {
                value
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
            }));
        }
        if key == "categories" {
            assert!(
                values
                    .iter()
                    .all(|value| matches!(*value, "science" | "parser-implementations" | "no-std"))
            );
        }
    }
}

#[test]
fn guide_pages_have_sections_and_tested_rust_bodies() {
    // Given the first four README guide tasks, when read, then each has the required sections and tested code.
    let readme = include_str!("../README.md");
    let tests = include_str!("doc_examples.rs")
        .lines()
        .map(str::trim)
        .collect::<Vec<_>>()
        .join("\n");
    for link in readme.split("](docs/guide/").skip(1).take(4) {
        let (name, _) = link.split_once(')').unwrap();
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("docs/guide")
            .join(name);
        let page = std::fs::read_to_string(path).unwrap();
        assert!(page.lines().count() <= 70, "{name}: too long");
        for section in ["## Inputs", "## Errors", "## Accuracy", "## Pitfalls", "## Related"] {
            assert!(page.contains(section), "{name}: missing {section}");
        }
        assert!(page.contains("```rust\n"), "{name}: missing example");
        for block in page.split("```rust\n").skip(1) {
            let (body, _) = block.split_once("```").unwrap();
            assert!(tests.contains(body.trim()), "{name}: untested example");
        }
    }
}
