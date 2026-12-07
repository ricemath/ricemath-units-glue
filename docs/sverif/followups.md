KEY_TAIL: SVERIF-FIX-1-CHECK-REMAINING-STATEMENTS
TITLE: Unitsglue SVERIF fix 1: check the statements of dod.md that SVERIF 2 marked SKIPPED
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (grade B): D1.1, D1.2, D1.4, D1.11-D1.14, D2.1-D2.2, D2.4, D2.6-D2.14, D3.x, D4.x, D5.x, D6.1-D6.6, D7.1-D7.5 were not checked. Add tests to tests/sverif.rs for the statements that a Rust test can prove (fresh points for the other functions, error variants, table counts). Install numpy and scipy in a venv under target/ if a local copy exists and rerun tools/sverif/fresh_points.py with --upstream-src. It may change tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the fresh points file, when `cargo test --offline --test sverif` runs, then every function of src/lib.rs has at least 3 fresh rows and all pass.
2. Given docs/sverif/report.md, when it is read, then each statement of D1 to D4 is yes or no, and SKIPPED only with a named missing tool.
3. Given each binding replay test, when it is read, then the report names any function or error variant it does not cover.
4. Given a failing statement, when the tests run with --ignored, then one ignored test per grade C, D or F finding fails.
