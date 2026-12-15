I will port conversion, formatting, and lookup into the existing Ada library.
I will read the Rust definitions and current Ada interfaces before adding tests.
I will keep changes in ada/ apart from this required progress record.
I will replay the applicable fixtures and run tools/gate.sh.
The algebra dependency exists; unit/prefix tables and all three public packages are absent. Added AUnit registration first to demonstrate the missing-package failure.
- 2026-12-15T05:58:50Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: ada/tests/test_convert_format_lookup.adb, ada/tests/test_convert_format_lookup.ads, ada/tests/test_runner.adb, docs/worker-notes/demand-deeecea00e514c9abcd8c9d9cdcedb11.md.
Implemented the three package pairs and mechanically transferred the generated Rust tables. The first library build found a missing Int128 operator visibility clause; corrected it. Next: full fixture replay and Rust property ports.
- 2026-12-15T06:00:22Z launcher: no commit for 60 s; 213 s elapsed. Files changed so far: ada/src/ricemath_units_glue-algebra.ads, ada/src/ricemath_units_glue-convert.adb, ada/src/ricemath_units_glue-convert.ads, ada/src/ricemath_units_glue-format.adb, ada/src/ricemath_units_glue-format.ads, ada/src/ricemath_units_glue-lookup.adb, ada/src/ricemath_units_glue-lookup.ads, ada/tests/test_convert_format_lookup.adb, ada/tests/test_convert_format_lookup.ads, ada/tests/test_runner.adb, docs/worker-notes/demand-deeecea00e514c9abcd8c9d9cdcedb11.md.
The library builds with warnings as errors. Added every exact/float replay family, coverage counts, and conversion/lookup/format properties in both precisions; fixing test compilation before running AUnit.
