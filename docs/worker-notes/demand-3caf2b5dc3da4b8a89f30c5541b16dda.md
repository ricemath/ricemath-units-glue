Inspect the inherited format/unit mutation tests and report before changing them.
Verify the two listed mutations with focused Rust tests or cargo-mutants.
Keep production code unchanged and document equivalent mutations with checkable reasons.
Run the declared project gate and record the final result.
Inherited tests cover zero exponent, f32 subnormal rejection, infinity rejection, and minimum-normal acceptance. CodeGraph index has no symbols; direct source inspection confirms both targeted operators remain unchanged.
Focused Rust checks passed: three integration tests and exponent_sign_at_zero, all reporting 0.00 seconds. First mutation command needed the target directory; created it and restarted the 74-mutant run.
Gate passed fixture integrity, spec consistency, formatting, Clippy, and lint checks; workspace tests are running. Mutation baseline passes and the full mutant sweep is running.
Workspace tests and validation-report comparison passed. The inherited regression tests need no changes; continuing fresh no_std/gate and mutation verification.
- 2026-12-03T13:32:11Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/worker-notes/demand-3caf2b5dc3da4b8a89f30c5541b16dda.md.
Gate passed standard/no_std tests, rustdoc, and the thumbv7em-none-eabihf build. Go/Perl checks and the mutation sweep are still running; no production changes are needed.
Added reproducible focused-test commands to the mutant report. All four targeted regressions pass; full mutation and gate checks continue without source edits.
Go formatting, vet, staticcheck, and golangci-lint passed with zero issues. Waiting for Go race/cross builds, Perl checks, and cargo-mutants.
Go race tests passed; cross-platform Go builds are running. Mutation sweep has reported no MISSED or TIMEOUT lines so far.
Fresh cargo-mutants 27.1.0 sweep passed: 74 tested in six minutes, 66 caught, eight unviable, no MISSED/TIMEOUT output. Both requested mutations are caught; updated the report with fresh evidence.
Mutation verification is complete and git diff --check passes. Gate remains in Go cross builds; waiting for its required final GATE GREEN line.
Go cross builds passed. Perl syntax, documentation, perlcritic, and formatting checks passed; final Perl tests are running.
Complete: tools/gate.sh exited zero with final line GATE GREEN. Fresh mutation sweep caught both requested mutants; all 74 outcomes are 66 caught and eight unviable. Retained inherited tests and production code; changed only the mutation report and this required work record.
