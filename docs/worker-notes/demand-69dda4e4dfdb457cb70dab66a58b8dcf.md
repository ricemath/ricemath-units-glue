Check the ten named language gaps against existing bindings and coverage tests.
Document existing names or technical exclusions; implement only actual missing bindings.
Regenerate gap lists and run focused language and parity checks; full gate belongs to factory.
Confirmed existing C# and Java table exclusions; merge bindings need name documentation. Implement table calls for Fortran, MATLAB and R and the Fortran bulk shape query.
Fortran replay test failed on absent table type and bulk-shape binding, as expected. Added native table wrappers for Fortran and R; MATLAB next.
MATLAB replay failed on the missing public table helper. Added native MEX table command and helper; Fortran tests also check mixed rows, empty input, length mismatch and atomic whole-call failure.
All ten target gaps removed by the generator, with no checker weakening. MATLAB table replay passed; parity and native language suites are running.
Fortran scalar/table replay passed (506 rows); full suite needed its measured-data environment. Fixed page wording and MATLAB line length; mw-test requires --full for Rust selection.
Fortran suite and seven Rust parity tests passed. R exposed a null allocation for an empty source array; allocated a sentinel slot. Fixing MEX pointer casts required by clang-tidy.
R empty-array allocation fixed; strict MEX casts fixed. MATLAB package test overlapped source edits, so its source-tree timestamp check must be rerun without writes. Added installed table-helper coverage.
Fortran suite passed: 506 ordinary rows, 1875 measured rows, bulk and statistics tests. R package installed and all testthat files passed, including table replay and edge cases.
MATLAB suite passed after source edits stopped: 3662 ordinary rows, 1875 measured rows, bulk statistics, table replay and installed-package table coverage. C# suite passed, including 3662 replay rows and merge checks.
Parity checker, self-test and C exports checks passed. Base comparison removed exactly 2/3/1/2/2 names from C#/Fortran/Java/MATLAB/R lists and added none. Rust parity: 7 passed; focused language lint, page check, fixture manifest and rustfmt passed. Full gate is reserved for factory merge tests.
Final: Java binding checks passed (42 exports, bulk/statistics and four threads); Rust clippy passed with warnings denied. Joined parts regenerated. All task work is written; factory must run tools/gate.sh for criterion 4.
