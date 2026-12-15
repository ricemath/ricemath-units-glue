I will inspect the existing Ada conversion, formatting, and lookup implementation and its tests.
The requested correction is to reduce the reported 725 lines to the 400-line budget.
I will reuse existing Ada helpers and preserve the public API, fixture coverage, and error order.
I will run the focused Ada checks and the project gate after the reduction.
Baseline AUnit run passes all 12 tests; the reduction will retain every fixture and property assertion.
The library builds with warnings as errors after replacing repeated SI exponent arrays with named dimensions and reducing wrapped declarations.
The replay now uses one generic procedure instead of a package with a one-method dispatcher; all 12 tests pass after reduction.
The first full gate stopped at staticcheck because its default cache is read-only; rerunning with a writable cache under target/.
The eight task files total 381 lines; every original assertion call remains, and the final Ada build and 12 AUnit tests pass.
With a writable cache, Go lint and race tests pass; the gate next fails at the unchanged standalone Go tar-copy step. I am checking that environment failure.
Finished: 381 lines in the eight task Ada files, all 12 AUnit tests pass; full gate is blocked by invalid archive input at the unchanged Go standalone-copy step.
- 2026-12-15T06:43:54Z launcher: no commit for 60 s; 575 s elapsed. Files changed so far: ada/src/ricemath_units_glue-algebra.adb, ada/src/ricemath_units_glue-algebra.ads, ada/src/ricemath_units_glue-convert.adb, ada/src/ricemath_units_glue-convert.ads, ada/src/ricemath_units_glue-format.adb, ada/src/ricemath_units_glue-format.ads, ada/src/ricemath_units_glue-lookup.adb, ada/src/ricemath_units_glue-lookup.ads, ada/tests/test_convert_format_lookup.adb, ada/tests/test_convert_format_lookup.ads, ada/tests/test_runner.adb, docs/worker-notes/demand-deeecea00e514c9abcd8c9d9cdcedb11.md.
- 2026-12-15T06:44:55Z launcher: no commit for 60 s; 636 s elapsed. Files changed so far: ada/src/ricemath_units_glue-algebra.adb, ada/src/ricemath_units_glue-algebra.ads, ada/src/ricemath_units_glue-convert.adb, ada/src/ricemath_units_glue-convert.ads, ada/src/ricemath_units_glue-format.adb, ada/src/ricemath_units_glue-format.ads, ada/src/ricemath_units_glue-lookup.adb, ada/src/ricemath_units_glue-lookup.ads, ada/tests/test_convert_format_lookup.adb, ada/tests/test_convert_format_lookup.ads, ada/tests/test_runner.adb, docs/worker-notes/demand-deeecea00e514c9abcd8c9d9cdcedb11.md.
Formatting correction supersedes the earlier 381-line count: the eight formatted task files total 484 lines. All 12 AUnit tests pass; further reduction is needed to meet 400. The full gate remains blocked at the unchanged Go archive step.
