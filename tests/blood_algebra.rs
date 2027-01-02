//! Given the algebra replay sources, when their inputs and dispatch are inspected,
//! then every fixture input and every public algebra form has a native replay case.
use std::fs;
use std::path::Path;

fn text(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

#[test]
fn algebra_replay_covers_all_fixture_inputs() {
    if !Path::new(env!("CARGO_MANIFEST_DIR")).join("blood").is_dir() {
        return;
    }
    let source = text("examples/blood_table.rs");
    for file in ["exact.tsv", "values.tsv", "values_f32.tsv"] {
        for row in text(&format!("tests/fixtures/{file}")).lines() {
            let fields: Vec<_> = row.split('\t').collect();
            let function = fields.first().copied().unwrap_or_default();
            let input = match function {
                "product" | "quotient" | "power" | "root" | "conversion" => {
                    fields[1].replace(',', ";")
                }
                "factor_value" => fields[2].to_owned(),
                _ => continue,
            };
            let form = if function == "factor_value" && file == "values_f32.tsv" {
                "factor_value_f32"
            } else {
                function
            };
            let marker = format!("const {}_INPUTS: &[&str] = &[", form.to_uppercase());
            let (_, tail) = source.split_once(&marker).unwrap();
            let (cases, _) = tail.split_once("\n];").unwrap();
            assert!(
                cases.contains(&format!("\"{input}\"")),
                "{file}: {function} {input}"
            );
        }
    }
}

#[test]
fn algebra_public_forms_have_exact_native_dispatch() {
    if !Path::new(env!("CARGO_MANIFEST_DIR")).join("blood").is_dir() {
        return;
    }
    let algebra = text("blood/units_glue/algebra.blood");
    let replay = text("blood/units_glue/replay.blood");
    let checker = text("blood/check/main.blood");
    let reference = text("examples/blood_table.rs");
    for name in [
        "product",
        "quotient",
        "power",
        "root",
        "conversion",
        "factor_value",
        "factor_value_f32",
    ] {
        assert!(algebra.contains(&format!("pub fn {name}(")), "{name}");
        assert!(replay.contains(&format!("\"{name}\" =>")), "{name}");
        assert!(checker.contains(&format!("\"{name}\" =>")), "{name}");
        assert!(
            reference.contains(&format!("out.push((\"{name}\", args))")),
            "{name}"
        );
    }
    assert_eq!(algebra.matches("pub fn ").count(), 7);
    assert!(checker.contains("replay_result(name, fields[1]) != fields[2]"));
    assert!(!checker.contains("tolerance"));
    assert!(!algebra.contains("Not ported:"));
    for name in [
        "dimension",
        "error",
        "raw",
        "rational",
        "lookup",
        "unit",
        "table",
        "units",
        "signatures",
    ] {
        assert!(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("blood/units_glue/{name}.blood"))
                .is_file()
        );
    }
}
