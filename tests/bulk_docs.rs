//! Criteria of the bulk docs: facts match the code, facts shape, benchmark table, Sources
//! lines, pages updated, and the bulk call on a column with a bad row.
//! The guide examples run in `tests/doc_examples.rs` (tests `bulk_guide_*`).

mod joined;

use ricemath_units_glue::bulk::{BULK_FUNCTIONS, call_batch};
use ricemath_units_glue::{UNITS, convert, find_unit};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn text(rel: &str) -> String {
    joined::read(rel)
}

fn check(dir: &Path) -> (bool, String) {
    let out = Command::new("python3")
        .args(["-I", "tools/check_bulk.py", "--root"])
        .arg(dir)
        .current_dir(root())
        .output()
        .expect("python3 is needed by the gate");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// A copy of the tree files that the check reads, with one change to `docs/bulk-facts.json`.
fn changed_facts(name: &str, from: &str, to: &str) -> PathBuf {
    let dir = root().join("target").join("bulk-docs").join(name);
    let _ = fs::remove_dir_all(&dir);
    for rel in [
        "src/bulk.rs",
        "spec/bulk/bulk.yaml",
        "docs/missing-citations.txt",
        "docs/benchmarks.md",
        "docs/pages/functions.md",
        "README.md",
        "CHANGELOG.md",
        "python/README.md",
        "docs/c-api.md",
        "capi/src/lib.rs",
        "python/pyrmathunitsglue/_bulk.py",
        "r/R/unitsglue.R",
        "matlab/src/ricemath_unitsglue_call_batch.m",
        "fortran/src/ricemath_units_glue.f90",
        "go/bulk.go",
        "java/src/main/java/com/ricemath/unitsglue/UnitsGlue.java",
        "csharp/src/UnitsGlue.cs",
        "wasm/src/lib.rs",
    ] {
        let target = dir.join(rel);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(target, joined::read(rel)).unwrap();
    }
    let facts = text("docs/bulk-facts.json");
    assert!(facts.contains(from), "{from}");
    fs::write(dir.join("docs/bulk-facts.json"), facts.replace(from, to)).unwrap();
    dir
}

#[test]
fn facts_match_the_code() {
    // Given docs/bulk-facts.json, when the check runs, then the counts equal the code.
    let facts = text("docs/bulk-facts.json");
    let count = BULK_FUNCTIONS.len();
    assert!(facts.contains(&format!("\"bulk_functions\": {count},")));
    for language in [
        "Rust",
        "C",
        "Python",
        "R",
        "MATLAB",
        "Fortran",
        "Go",
        "Java",
        "C#",
        "JavaScript",
    ] {
        assert!(facts.contains(&format!("\"{language}\"")), "{language}");
    }
    assert!(check(&root()).0);
}

#[test]
fn a_changed_count_or_language_fails_the_check() {
    // Given a changed count, when the check runs, then it fails and says which fact.
    let (ok, err) = check(&changed_facts(
        "count",
        "\"bulk_functions\": 3",
        "\"bulk_functions\": 4",
    ));
    assert!(!ok);
    assert!(err.contains("bulk_functions is 4"), "{err}");
    let (ok, err) = check(&changed_facts("lang", "\"C\", ", ""));
    assert!(!ok);
    assert!(err.contains("languages"), "{err}");
}

#[test]
fn facts_shape_has_function_rows_and_two_times_and_no_machine_name() {
    // Given docs/bulk-facts.json, when read, then each timing has the four keys.
    let facts = text("docs/bulk-facts.json");
    let timings = facts.split("\"timings\"").nth(1).unwrap();
    let rows: Vec<&str> = timings
        .lines()
        .filter(|l| l.contains("\"function\""))
        .collect();
    assert!(rows.len() >= 2);
    for row in rows {
        for key in ["function", "rows", "loop_ns_per_row", "bulk_ns_per_row"] {
            assert!(row.contains(&format!("\"{key}\":")), "{row}");
        }
    }
    let lower = facts.to_lowercase();
    for word in ["host", "machine", "cpu", "node"] {
        assert!(!lower.contains(word), "{word}");
    }
    let (ok, err) = check(&changed_facts(
        "shape",
        "\"rows\": 1000,",
        "\"rows\": 1000, \"host\": \"x\",",
    ));
    assert!(!ok);
    assert!(err.contains("a timing has the keys"), "{err}");
}

#[test]
fn benchmark_table_has_the_rows_and_the_command() {
    // Given docs/benchmarks.md, when read, then it has the three kinds and two row counts.
    let page = text("docs/benchmarks.md");
    for part in [
        "Python loop",
        "Bulk call",
        "Rust loop",
        "| 1000 |",
        "| 100000 |",
    ] {
        assert!(page.contains(part), "{part}");
    }
    assert!(page.contains("cargo bench --offline --bench bulk"));
    assert!(root().join("benches/bulk.rs").is_file());
}

#[test]
fn each_bulk_function_has_a_sources_line() {
    // Given each function in the bulk table, when functions.md is read, then it has Sources.
    let page = text("docs/pages/functions.md");
    for function in &BULK_FUNCTIONS {
        let (_, section) = page
            .split_once(&format!("\n### `{}`\n", function.name))
            .unwrap();
        let section = section.split("\n#").next().unwrap();
        assert!(section.contains("\n- **Sources:**"), "{}", function.name);
    }
    let guide = text("docs/guide/bulk-data.md");
    assert!(guide.contains("no formula of its own"));
    assert!(guide.contains("pages/functions.md"));
}

#[test]
fn pages_tell_of_the_bulk_call() {
    // Given the README, the changelog and the user pages, when read, then each tells of it.
    for rel in [
        "README.md",
        "CHANGELOG.md",
        "python/README.md",
        "docs/c-api.md",
    ] {
        assert!(text(rel).to_lowercase().contains("bulk call"), "{rel}");
    }
    assert!(text("python/README.md").contains("ImportError"));
}

#[test]
fn a_bad_row_has_nan_and_a_status_and_the_others_are_plain() {
    // Given a column with one bad row, when the bulk call runs, then only that row fails.
    let at = |s: &str| {
        f64::from(u32::try_from(UNITS.iter().position(|u| u.symbol == s).unwrap()).unwrap())
    };
    let values = [1.5, f64::INFINITY, -3.0, 40.0];
    let mut out = [0.0_f64; 4];
    let mut status = [0_i32; 4];
    call_batch(
        0,
        &[&values, &[at("ft")], &[at("m")]],
        &mut [&mut out],
        &mut status,
    )
    .unwrap();
    let (from, to) = (find_unit("ft").unwrap(), find_unit("m").unwrap());
    assert!(out[1].is_nan() && status[1] != 0);
    for i in [0, 2, 3] {
        assert_eq!(status[i], 0);
        assert_eq!(
            out[i].to_bits(),
            convert(values[i], &from, &to).unwrap().to_bits()
        );
    }
}

#[test]
fn the_documents_show_go_java_and_csharp() {
    // Given the changed documents, when the test runs, then the guide has a section for Go, Java
    // and C#, and the facts and the function page show their bulk functions.
    let guide = text("docs/guide/bulk-data.md");
    for heading in ["## Go", "## Java", "## C#"] {
        assert!(guide.contains(heading), "{heading}");
    }
    let facts = text("docs/bulk-facts.json");
    let pages = text("docs/pages/functions.md");
    for language in ["Go", "Java", "C#"] {
        assert!(facts.contains(&format!("\"{language}\"")), "{language}");
        assert!(pages.contains(&format!("{language} (`")), "{language}");
    }
}

mod statistics_languages {
    //! Closing checks of the bulk statistics row: the Rust reference rows of `tests/bulk_statistics.rs`
    //! agree with the rows that each language test replays, the old bulk call of each language keeps its
    //! signature, and the documents name the statistics call of the seven languages.

    use ricemath_units_glue::bulk::{BulkStatistics, RunningSummary, call_batch_stats};
    use std::path::PathBuf;

    const ROWS: usize = 1000;

    fn text(rel: &str) -> String {
        crate::joined::read(rel)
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
<<<<<<< HEAD
        // Given the documents, then each names the statistics call; Ada, Perl and COBOL
        // list gaps, while Excel gives technical reasons for its cell API exclusions.
=======
        // Given the documents, then each names the statistics call, and COBOL and Excel
        // list the statistics names as missing.
>>>>>>> b50abab9d6a4a757f39c7450914ca126128c9dc9
        for rel in ["docs/pages/functions.md", "README.md", "CHANGELOG.md"] {
            let page = text(rel);
            for name in ["CallBatchStats", "callBatchStats", "statistics"] {
                assert!(page.contains(name), "{rel}: {name}");
            }
        }
        let coverage = text("docs/language-coverage.md");
<<<<<<< HEAD
        for language in ["Ada", "Perl", "COBOL"] {
=======
        for language in ["COBOL", "Excel"] {
>>>>>>> b50abab9d6a4a757f39c7450914ca126128c9dc9
            for name in ["call_batch_stats", "stats_merge"] {
                assert!(
                    coverage.contains(&format!("| {language} | {name} | missing")),
                    "{language} {name}"
                );
            }
        }
<<<<<<< HEAD
        for (name, reason) in [("call_batch_stats", "record"), ("stats_merge", "opaque")] {
            let prefix = format!("| excel | {name} | ");
            assert!(
                coverage
                    .lines()
                    .any(|line| line.starts_with(&prefix) && line.contains(reason)),
                "{prefix}"
            );
=======
        if super::root().join("perl").is_dir() {
            let perl = text("perl/lib/Math/RiceMath/UnitsGlue.pm");
            let perl_page = text("docs/perl.md");
            for name in ["call_batch_stats", "stats_merge"] {
                assert!(perl.contains(name), "Perl export {name}");
                assert!(
                    perl_page.contains(&format!("### `{name}`")),
                    "Perl docs {name}"
                );
                assert!(!coverage.contains(&format!("| Perl | {name} | missing")));
            }
        } else {
            println!("Perl source check not run: perl/ is absent");
>>>>>>> b50abab9d6a4a757f39c7450914ca126128c9dc9
        }
        assert!(text("docs/bulk-facts.json").contains("statistics_languages"));
    }
}
