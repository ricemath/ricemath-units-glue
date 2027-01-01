//! Given the Blood support modules, when their sources are read, then they hold no foreign
//! declaration, no forbidden math call, and the omitted uncertainty code states its reason.
use std::fs;
use std::path::Path;

fn text(name: &str) -> Option<String> {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(name)).ok()
}

const FILES: [&str; 8] = [
    "float",
    "table",
    "unit",
    "units",
    "signatures",
    "float_tests",
    "table_tests",
    "package",
];

fn contains_identifier(body: &str, identifier: &str) -> bool {
    body.split(|c: char| !c.is_alphanumeric() && c != '_')
        .any(|token| token == identifier)
}

#[test]
fn native_boundary_check_matches_whole_identifiers() {
    let affine = "pub fn Unit.is_affine(u: Unit) -> bool { !wz(u.offset.num) }";
    assert!(!contains_identifier(affine, "ffi"));
    assert!(!contains_identifier("external ffi_helper _ffi ffi2", "ffi"));
    assert!(!contains_identifier(
        "external extern_helper _extern extern2",
        "extern"
    ));
    for declaration in ["ffi: []", "Package { ffi: [] }", "ffi"] {
        assert!(contains_identifier(declaration, "ffi"));
    }
    for declaration in ["extern fn call()", "extern service Native", "extern"] {
        assert!(contains_identifier(declaration, "extern"));
    }
}

#[test]
fn support_modules_have_native_boundaries() {
    for name in FILES {
        let ext = "blood";
        let Some(body) = text(&format!("blood/units_glue/{name}.{ext}")) else {
            return;
        };
        assert!(!contains_identifier(&body, "extern"), "{name}: extern");
        assert!(!contains_identifier(&body, "ffi"), "{name}: ffi");
        for call in [
            "exp", "ln", "pow", "sin", "cos", "tan", "cbrt", "hypot", "erf", "atan2",
        ] {
            assert!(
                !body.contains(&format!(".{call}(")),
                "{name}: math call {call}"
            );
        }
    }
}

#[test]
fn uncertainty_only_forms_have_a_reason_line() {
    let Some(float) = text("blood/units_glue/float.blood") else {
        return;
    };
    assert!(
        float
            .lines()
            .any(|l| l.starts_with("// Not ported: ") && l.len() > 30)
    );
}

#[test]
fn generic_only_module_has_no_blood_file() {
    let Some(_) = text("blood/units_glue/package.blood") else {
        return;
    };
    assert!(text("blood/units_glue/generated.blood").is_none());
}
