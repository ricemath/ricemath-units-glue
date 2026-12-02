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
