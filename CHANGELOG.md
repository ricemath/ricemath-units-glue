# Release notes

## Unreleased

- Gate: a review that sets `SKYBUILD_REVIEW_BASE` runs only the gate steps of the languages that changed (`tools/gate_scope.py`); a failing step of that shorter gate makes the whole gate run. The merge gate runs every step, as before.
- C library: the shared library now names itself `libricemath_units_glue_capi.so` (Linux) or `@rpath/libricemath_units_glue_capi.dylib` (macOS), not a folder of the build machine, so a program linked with it starts on another computer; the release workflow checks the name and runs the library from a folder with no build folder.
- C archives: the release workflow copies every public header of capi/include/ (it was only ricemath_unitsglue.h, so ricemath_unitsglue_uncertain.h was missing). Each header compiles alone and together in C99 and C++11 and links with the static library. capi/tests/c_release_workflow.rs fails when a public header is not in the archive list.
- Wheels: each wheel job stages LICENSE-MIT, LICENSE-APACHE and NOTICE (tools/python/stage_licences.sh) before `maturin build`, and checks its wheels (tools/python/check_wheel_licences.py) before the upload. tests/wheel_licences.rs reads wheels.yml.
- NOTICE carries the licence texts of the crates that compiled packages contain (section "Licence texts of the code that compiled packages contain"); libm is MIT only. The gate checks NOTICE with tools/third_party_notices.py --check. Wheels carry LICENSE-MIT, LICENSE-APACHE and NOTICE.
- Gate: a fault in the Ada test project or sources now fails the gate with the compiler message instead of printing SKIPPED; only a missing gprbuild skips, and a missing AUnit exits 1.
- `convert_table` in C (`rm_unitsglue_convert_table`), WebAssembly (`convertTable`, call number 17; the measured calls are now numbers 18 and 19) and Python (`convert_table`).

Changes after the last release. Use these from a checkout of the repository; they are in no package registry.

- Rust: `whole_task::convert_table` and `whole_task::convert_table_u` convert a table of values, each with its own unit text, to one target unit in one call. A bad row gets NaN and its error, and is counted in the `TableSummary`; the other rows have their results. Not at the crate root; the other languages do not have it yet.

- `uncertain::Measured` is now the type `ricemath_core::measured::Measured`, shared by the ricemath libraries (Rust API change, for release 0.2.0). `Measured::new` gives `ricemath_core::measured::UncertainError`; `Error` has `From<UncertainError>` with the same text as before for a bad standard deviation. `uncertain::Fraction` is exported for `Measured::from_fraction`.

- Rust: `bulk::call_batch_stats`, `call_batch_stats_f32` and `merge_statistics` give statistics (summary, limits, histogram, groups) of the results of a bulk call in the same pass, with an optional result column and a first row number for chunks. The statistics describe the results, not the uncertainty of the inputs; a failed row is counted and left out. Calls with no statistics are unchanged.
- C: `rm_unitsglue_call_batch_stats` runs a bulk call with a statistics structure (`RmUnitsglueStats`, its size is the first field so that it can grow) for each result column: summary, limits, histogram and groups, with a first row number for chunks and an optional result column. `rm_unitsglue_stats_merge` and the `rm_unitsglue_summary_*` functions join and read the statistics. The statistics describe the results of the formula, not the uncertainty of the inputs; a failed row is counted and left out; a percentile from a histogram is a range between two bin edges. `rm_unitsglue_call_batch` is unchanged.
- Python: `call_array` and `call_batch` take the keywords `summary=True`, `limits=[...]`, `histogram=(low, high, bins)`, `groups=...`, `values=False`, `first_row` and `stats=`; the library counts in the same pass (never a Python loop) and each result column gets a `ColumnStatistics` object with `merge`. The statistics describe the results of the formula, not the uncertainty of the inputs; a failed row is counted and left out; a percentile from a histogram is a range between two bin edges. Sources: Welford (1962), doi:10.1080/00401706.1962.10490022, and Chan, Golub and LeVeque (1983), doi:10.1080/00031305.1983.10483115 (locator missing, read none).
- Bulk statistics in R, MATLAB, Fortran, C#, JavaScript (wasm), Go and Java: the bulk call gives `count`, `failed`, `mean`, a standard deviation and the smallest and largest result with their rows, in the same pass (R `call_batch(..., summary = TRUE)`, MATLAB `'Summary'`, Fortran `stats`, Go `CallBatchStats`, Java `callBatchStats`, C# `CallBatch(..., statistics)`, JavaScript `bulk.convert(..., { statistics: true })`). R, MATLAB and Fortran also give limits and a histogram. The old bulk call of each language does not change. Ada, Perl, COBOL and Excel list the statistics names as missing in docs/language-coverage.md.

- Gate: the Ada gnatcheck step now finds gnatcheck in `$HOME/.local/opt/gnatcheck/gate-bin` (put first on PATH when the folder exists), reads the rules file by full path, reads the findings from `lib/gnatcheck.out` in the Ada object folder, and `ada/gnatcheck.rules` uses the rule name `Metrics_Cyclomatic_Complexity:20`. The step prints SKIPPED only when gnatcheck is not found.
- Gate and release CI: the tests run in the unpacked crate package, as a user gets it (no python3, node or git). Tests of the repository itself leave the package and run only in the gate and from the checkout: bibliography, bulk_citations, bulk_docs, bulk_wasm_and_parity, doc_examples, fn_docs, gen_fixtures, kotlin_gate, libreoffice, lint_standard, notebook_first_steps, nuget_workflow, php_gate, readme_for_users, sverif, swift_package.
- Swift 6 package over the C library, with XCTest tests in the gate and a user page: see [swift/README.md](swift/README.md).
- Visual Basic examples, tests in the gate and a user page over the C# assembly: see [vb/README.md](vb/README.md).
- CI: the `gate` workflow runs on push only for `main`, `dev-*`, `release/**` and tags, and on pull requests; task branches are gated locally before merge.
- Bulk calls: `bulk::call_batch` in Rust, `rm_unitsglue_call_batch` in C, `call_batch` and `call_array` in Python, `call_batch` in R, `ricemath_unitsglue_call_batch` in MATLAB `rm_bulk_convert` in Fortran, `CallBatch` in Go and C#, `callBatch` in Java, `bulk.convert`, `bulk.convertU` and `bulk.factorValue` in JavaScript (wasm; one module call for a `Float64Array` column). Added [the bulk guide](docs/guide/bulk-data.md), [the benchmarks](docs/benchmarks.md) and `docs/bulk-facts.json` (the gate compares its counts with the code).
- C release archives for Windows on ARM64 and for the processor levels x86-64-v3 and x86-64-v4 (see [the C guide](docs/c-api.md)).
- LibreOffice Calc extension (`.oxt`) over the C library: see [libreoffice/README.md](libreoffice/README.md); built by `tools/build_oxt.py`.
- C library with 37 exported functions, caller-owned error details and a checked [C99 example and guide](docs/c-api.md).
- Go module, built from a checkout (see [docs/go.md](docs/go.md)). `go get` does not work yet.
- Perl, MATLAB and Octave, and Excel add-ins; see [Perl](docs/perl.md), [MATLAB and Octave](docs/matlab.md) and [Excel](docs/excel.md).
- R package `ricemathunitsglue`: adds `convert_exact`, `arguments`, `find_argument` and `check_argument`, a user page ([r/README.md](r/README.md)), and the gate now runs its testthat tests.
- The gate's Ada gnatcheck step now prints each finding (file, line, column and rule) from `gnatcheck.out` when it fails, and deletes an old `gnatcheck.out` before it runs.
- C# and .NET assembly `RiceMath.UnitsGlue` in [csharp/](csharp/README.md), with replay and thread tests.
- Rust and C: convert a value together with its standard deviation (`Measured`, `convert_u`, `convert_text_u`, `Converter::apply_u`; C header `ricemath_unitsglue_uncertain.h`). A temperature offset is never added to the standard deviation.
- Go (`Measured`, `ConvertU`, `ConvertTextU`), Ada, Java, C# and Fortran: convert a value together with its standard deviation (an overload with a measured type). Each language replays the Rust rows in the gate.
- COBOL (`rm_unitsglue_convert_text_u`, `MEASURED-OUT`), Excel (`UNITSGLUE.CONVERT_TEXT_U`) and the Excel XLL (`UNITSGLUE.CONVERT_TEXT_U`): convert a value together with its standard deviation. Each replays the Rust rows in the gate. New guide page: [numbers with an uncertainty](docs/guide/numbers-with-an-uncertainty.md).
- Python source package and wheels for free-threaded Python 3.14t, built by `wheels.yml` (not on PyPI yet).
- Kotlin package `com.ricemath.unitsglue.kotlin` over the Java package, with a user page ([kotlin/README.md](kotlin/README.md)); build it from a checkout. It is not in a package registry.
- PHP package `RiceMath\UnitsGlue` (Composer name `ricemath/units-glue`) over the C library with PHP FFI, with a user page ([php/README.md](php/README.md)); use it from a checkout. It is not in a package registry.

## 0.1.2 (2026-12-14)

- Rust crate `ricemath-units-glue` 0.1.2 and Python package `pyrmathunitsglue` 0.1.2.
- JavaScript and TypeScript (npm) 0.1.2: 2026-12-17
- Go 0.1.2: 2026-12-17
- Perl (CPAN) 0.1.2: 2026-12-17
- C library archives 0.1.2: 2026-12-17
- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example: [docs/pages/functions.md](docs/pages/functions.md).
- No change to the functions or their results.

## 0.1.1 (2026-12-11)

- Python package `pyrmathunitsglue` 0.1.1 on PyPI (released 2026-12-11). See the [Python guide](docs/python.md).
- JavaScript and TypeScript package `@ricemath/units-glue` 0.1.1 on npm (released 2026-12-10). It uses a WebAssembly module. See the [JavaScript guide](docs/wasm.md).
- Rust crate `ricemath-units-glue` 0.1.1 on crates.io (released 2026-12-08).

## 0.1.0 (2026-12-08)

First release of the Rust crate `ricemath-units-glue` on crates.io.

- Exact unit algebra: `product`, `quotient`, `power`, `root`, `factor_value`, `conversion`.
- Symbol and prefix lookup: `find_unit`, `find_prefix`.
- Scalar and exact rational conversion: `convert`, `convert_exact`.
- Reusable and all-or-nothing slice conversion: `converter`, `convert_slice`.
- SI base formatting and table symbols: `format_base`, `symbol_of`.
- Argument-unit checks for other ricemath libraries: `arguments`, `find_argument`, `check_argument`.
- Unit-text parsing and conversion: `parse_unit`, `convert_text`.
- Shared exact `Rational`, checked `Dimension`, unit and error types.
  The crate works without the standard library (`no_std`), allocates nothing, and uses `libm` as its only dependency.
- Tables of 58 units, 25 prefixes and the argument units of other ricemath libraries.
- A [validation report](docs/validation-report.json) of 3,662 checks of exact, `f64` and `f32` results, including expected errors.
