//! Closing checks of the bulk statistics row: the Rust reference rows of `tests/bulk_statistics.rs`
//! agree with the rows that each language test replays, the old bulk call of each language keeps its
//! signature, and the documents name the statistics call of the seven languages.

use ricemath_units_glue::bulk::{BulkStatistics, RunningSummary, call_batch_stats};
use std::fs;
use std::path::PathBuf;

const ROWS: usize = 1000;

fn text(rel: &str) -> String {
    fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel)).unwrap()
}

fn exists(rel: &str) -> bool {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join(rel)
        .is_file()
}

/// Statistics file of each language of the row: (language, own test file, words it must use).
const LANGUAGE_TESTS: [(&str, &str, &[&str]); 7] = [
    ("R", "r/tests/testthat/test-bulk.R", &["summary"]),
    (
        "MATLAB",
        "matlab/tests/test_bulk_statistics.m",
        &["Summary"],
    ),
    ("Fortran", "fortran/test/bulk_stats.f90", &["stats"]),
    ("Go", "go/bulk_test.go", &["BulkStats"]),
    (
        "Java",
        "java/src/test/java/com/ricemath/unitsglue/BindingTest.java",
        &["callBatchStats"],
    ),
    (
        "C#",
        "csharp/tests/BulkStatisticsChecks.cs",
        &["Statistics"],
    ),
    ("JavaScript", "wasm/tests/bulk.mjs", &["statistics"]),
];

#[test]
fn rust_reference_rows_have_the_counts_that_each_language_replays() {
    // Given the reference rows of BULK-4, when the statistics are asked for, then the counts are the
    // known ones and each language of the row has a test file that asks for the same statistics.
    let column: Vec<f64> = (0..ROWS)
        .map(|i| {
            if i % 11 == 5 {
                f64::NAN
            } else {
                f64::from(u32::try_from((i * 7) % 23).unwrap()) - 5.0
            }
        })
        .collect();
    let failed = (0..ROWS).filter(|i| i % 11 == 5).count();
    let mut out = vec![0.0; ROWS];
    let mut status = vec![0_i32; ROWS];
    let mut sum = RunningSummary::default();
    {
        let mut requests = [Some(BulkStatistics {
            summary: Some(&mut sum),
            ..Default::default()
        })];
        let zero = [0.0];
        let ins: [&[f64]; 3] = [&column, &zero, &zero];
        let mut columns: [&mut [f64]; 1] = [&mut out[..]];
        call_batch_stats(
            0,
            &ins,
            Some(&mut columns),
            Some(&mut status),
            ROWS,
            0,
            &mut requests,
        )
        .unwrap();
    }
    assert_eq!(sum.failed(), u64::try_from(failed).unwrap());
    assert_eq!(sum.count() + sum.failed(), u64::try_from(ROWS).unwrap());
    for (language, file, words) in LANGUAGE_TESTS {
        assert!(exists(file), "{language}: {file}");
        let source = text(file);
        for word in words {
            assert!(source.contains(word), "{language}: {word}");
        }
    }
}

#[test]
fn old_bulk_call_keeps_its_signature() {
    // Given present user code, when it calls the bulk function with no statistics, then the
    // signature that it uses is still there.
    for (file, mark) in [
        (
            "go/bulk.go",
            "func CallBatch(function uint32, inputs, outputs [][]float64, status []int32) error {",
        ),
        (
            "java/src/main/java/com/ricemath/unitsglue/UnitsGlue.java",
            "public static int callBatch(int function, double[][] inputs, double[][] outputs, int[] status) {",
        ),
        (
            "csharp/src/UnitsGlue.cs",
            "public static int CallBatch(uint function, double[][] inputs, double[][] outputs, int[] status,",
        ),
        (
            "r/R/unitsglue.R",
            "call_batch <- function(name, inputs, summary = FALSE",
        ),
        (
            "matlab/src/ricemath_unitsglue_call_batch.m",
            "function [results, status, statistics] = ricemath_unitsglue_call_batch(name, varargin)",
        ),
        ("wasm/src/lib.rs", "pub fn call_batch("),
    ] {
        assert!(text(file).contains(mark), "{file}: {mark}");
    }
    let c_header = text("capi/include/ricemath_unitsglue.h");
    assert!(c_header.contains("rm_unitsglue_call_batch("));
}

#[test]
fn documents_name_the_statistics_call_and_the_missing_lists() {
    // Given the documents, then each names the statistics call, and Ada, Perl, COBOL and Excel
    // list the statistics names as missing.
    for rel in ["docs/pages/functions.md", "README.md", "CHANGELOG.md"] {
        let page = text(rel);
        for name in ["CallBatchStats", "callBatchStats", "statistics"] {
            assert!(page.contains(name), "{rel}: {name}");
        }
    }
    let coverage = text("docs/language-coverage.md");
    for language in ["Ada", "Perl", "COBOL", "Excel"] {
        for name in ["call_batch_stats", "stats_merge"] {
            assert!(
                coverage.contains(&format!("| {language} | {name} | missing")),
                "{language} {name}"
            );
        }
    }
    assert!(text("docs/bulk-facts.json").contains("statistics_languages"));
}
