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
