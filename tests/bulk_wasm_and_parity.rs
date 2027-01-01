//! Final check of the bulk calls: each language has the full table of the C library, the later
//! languages list the names as missing, and the documents agree. The JavaScript (wasm) calls
//! run in `wasm/tests/bulk.mjs` (a step of `tools/gate.sh`) and in the tests of `wasm/src/lib.rs`.

mod joined;

use ricemath_units_glue::bulk::BULK_FUNCTIONS;
use std::path::PathBuf;

fn text(rel: &str) -> String {
    joined::read(rel)
}

#[test]
fn each_language_has_the_full_table() {
    // Given the table of the C library, then each language names each function (or the C call).
    let names: Vec<&str> = BULK_FUNCTIONS.iter().map(|f| f.name).collect();
    assert_eq!(names, ["convert", "convert_u", "factor_value"]);
    let own_table: [(&str, &str); 3] = [
        ("go", "go/bulk.go"),
        ("javascript", "wasm/js/units-glue.js"),
        ("r", "r/R/unitsglue.R"),
    ];
    let javascript_names = ["convert", "convert_u", "factor_value"];
    for (language, file) in own_table {
        let source = text(file);
        for name in names.iter().chain(javascript_names.iter()) {
            assert!(source.contains(name), "{language}: {name}");
        }
    }
    let perl_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("perl");
    if perl_path.is_dir() {
        let perl = text("perl/lib/Math/RiceMath/UnitsGlue/Bulk.pm");
        for name in &names {
            assert!(perl.contains(name), "Perl {name}");
        }
    } else {
        println!("Perl source check not run: perl/ is absent");
    }
    let fortran = text("fortran/src/ricemath_units_glue.f90");
    for name in &names {
        assert!(
            fortran.contains(&format!("rm_bulk_{name}")),
            "Fortran {name}"
        );
    }
    // MATLAB, Java and C# make the one call of the C library, which holds the table.
    for file in [
        "matlab/src/mex_core.c",
        "csharp/src/Native.cs",
        "java/src/main/java/com/ricemath/unitsglue/UnitsGlue.java",
    ] {
        assert!(text(file).contains("rm_unitsglue_call_batch"), "{file}");
    }
    assert!(text("wasm/src/lib.rs").contains("g::bulk::BULK_FUNCTIONS"));
    let ada = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("ada");
    if ada.is_dir() {
        let source = text("ada/src/ricemath_units_glue-bulk.ads");
        for name in [
            "Bulk_Find",
            "Bulk_Shape",
            "Call_Batch",
            "Call_Batch_Stats",
            "Stats_Merge",
        ] {
            assert!(source.contains(name), "Ada {name}");
        }
    }
}

#[test]
fn later_languages_list_the_names_as_missing() {
<<<<<<< HEAD
    // Given Ada, Perl and COBOL, then each lists each bulk function as missing.
    let page = text("docs/language-coverage.md");
    for (dir, language) in [("ada", "Ada"), ("perl", "Perl"), ("cobol", "COBOL")] {
=======
    // Given COBOL and Excel, then each lists each bulk function as missing.
    let page = text("docs/language-coverage.md");
    for (dir, language) in [("cobol", "COBOL"), ("excel", "Excel")] {
>>>>>>> b50abab9d6a4a757f39c7450914ca126128c9dc9
        if !PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(dir).is_dir() {
            continue;
        }
        for f in BULK_FUNCTIONS {
            let row = format!("| {language} | {} | missing", f.name);
            assert!(page.contains(&row), "{row}");
        }
    }
    // Given Excel's cell API, then bulk records and opaque summaries have explicit exclusions.
    if PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("excel")
        .is_dir()
    {
        for (name, reason) in [
            ("call_batch", "record"),
            ("call_batch_stats", "record"),
            ("convert_table", "record"),
            ("stats_merge", "opaque"),
            ("summary_init", "opaque"),
            ("summary_merge", "opaque"),
            ("summary_count", "opaque"),
            ("summary_failed", "opaque"),
            ("summary_mean", "opaque"),
            ("summary_std_dev", "opaque"),
            ("summary_min", "opaque"),
            ("summary_max", "opaque"),
        ] {
            let prefix = format!("| excel | {name} | ");
            let row = page.lines().find(|line| line.starts_with(&prefix));
            assert!(row.is_some_and(|line| line.contains(reason)), "{prefix}");
        }
    }
}

#[test]
fn the_documents_agree_for_all_languages() {
    // Given the documents, then the guide has a section and the facts a name for each language.
    let guide = text("docs/guide/bulk-data.md");
    let facts = text("docs/bulk-facts.json");
    let functions = text("docs/pages/functions.md");
    for (section, name) in [
        ("## R", "R"),
        ("## MATLAB", "MATLAB"),
        ("## Fortran", "Fortran"),
        ("## Go", "Go"),
        ("## Java", "Java"),
        ("## C#", "C#"),
        ("## JavaScript (wasm)", "JavaScript"),
    ] {
        assert!(guide.contains(&format!("\n{section}\n")), "{section}");
        assert!(facts.contains(&format!("\"{name}\"")), "{name}");
    }
    assert!(functions.contains("JavaScript (wasm)"));
    assert!(!guide.contains("JavaScript has no bulk call"));
    assert!(text("CHANGELOG.md").contains("JavaScript"));
    assert!(text("tools/gate.sh").contains("node wasm/tests/bulk.mjs"));
}
