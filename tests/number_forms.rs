//! Number-form behavior and the completeness of the assigned lists.

mod generated_forms;

use ricemath_units_glue::{
    Error, Fraction, convert, convert_ratio, convert_text, convert_text_ratio, parse_unit,
};

#[test]
fn exact_inputs_round_once_and_match_plain_bits() {
    // Given exact inputs, when converted, then results have the bits of the plain function.
    let from = parse_unit("degF").unwrap();
    let to = parse_unit("degC").unwrap();
    for (n, d) in [(1, 3), (-7, 10), (32, 1), (681, 10)] {
        let fraction = Fraction::new(n, d).unwrap();
        let plain = fraction.to_float::<f64>().unwrap();
        let expected = convert(plain, &from, &to).unwrap().to_bits();
        assert_eq!(
            convert_ratio(fraction, &from, &to).unwrap().to_bits(),
            expected
        );
        assert_eq!(
            convert_text_ratio(fraction, "degF", "degC")
                .unwrap()
                .to_bits(),
            expected
        );
    }
    assert_eq!(convert_ratio(32_i32, &from, &to).unwrap().to_bits(), 0);
    assert_eq!(convert_ratio(32_u32, &from, &to).unwrap().to_bits(), 0);
    assert_eq!(convert_ratio(32_i64, &from, &to).unwrap().to_bits(), 0);
    assert_eq!(convert_ratio(32_u64, &from, &to).unwrap().to_bits(), 0);
}

#[test]
fn refused_inputs_and_conversion_errors_are_preserved() {
    // Given invalid exact inputs or units, when converted, then errors retain their plain meaning.
    let unit = parse_unit("m").unwrap();
    for invalid in [(1, 0), (0, 0)] {
        assert!(matches!(
            convert_ratio(invalid, &unit, &unit),
            Err(Error::InvalidInput { name: "value", .. })
        ));
    }
    for value in [9_007_199_254_740_993_i64, -9_007_199_254_740_993_i64] {
        assert!(matches!(
            convert_text_ratio(value, "m", "m"),
            Err(Error::InvalidInput { name: "value", .. })
        ));
    }
    assert_eq!(
        convert_text_ratio(1_i32, "m", "s"),
        convert_text(1.0_f64, "m", "s")
    );
    assert_eq!(
        convert_text_ratio(1_i32, "bad", "m"),
        convert_text(1.0_f64, "bad", "m")
    );
    assert_eq!(
        convert_text_ratio((1, 3), "m", "m").unwrap().to_bits(),
        (1.0_f64 / 3.0).to_bits()
    );
}

#[test]
fn assigned_lists_have_no_unknown_cells_and_explain_missing_forms() {
    // Given the assigned lists, when read, then every missing form has a reason and no cell is unknown.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/gen_number_forms.py").is_file() {
        println!("Number-form list check skipped: tools/ is absent from the packaged crate.");
        return;
    }
    for module in [
        "algebra",
        "bulk",
        "convert",
        "format",
        "lookup",
        "parse",
        "rational",
        "signature",
        "whole_task",
    ] {
        let text =
            std::fs::read_to_string(root.join(format!("docs/number-forms/{module}.tsv"))).unwrap();
        for row in text.lines().skip(1).filter(|row| !row.starts_with('#')) {
            let cells: Vec<_> = row.split('\t').collect();
            assert_eq!(cells.len(), 9, "{module}: {row}");
            assert!(!cells.contains(&"?"), "{module}: {row}");
            if cells[1..6].contains(&"-") {
                assert!(!cells[8].is_empty(), "{module}: {row}");
            }
        }
    }
    let output = std::process::Command::new("python3")
        .args(["-I", "tools/gen_number_forms.py", "--check"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn page_reader_excludes_declared_forms_but_keeps_handwritten_suffixes() {
    // Given generated and hand-written forms, when pages are checked, then only generated names are excluded.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/check_pages.py").is_file() {
        println!("Number-form page check skipped: tools/ is absent from the packaged crate.");
        return;
    }
    let generated = generated_forms::names();
    assert!(generated.contains("convert_ratio"));
    assert!(generated.contains("convert_text_ratio"));
    assert!(!generated.contains("manual_ratio"));
    let script = "import runpy; m = runpy.run_path('tools/check_pages.py'); names = m['root_functions']('pub use convert::{convert, convert_ratio, manual_ratio, manual_f32};'); assert names == ['convert', 'manual_ratio', 'manual_f32'], names";
    let output = std::process::Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
