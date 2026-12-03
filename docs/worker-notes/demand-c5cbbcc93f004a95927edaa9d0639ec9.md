Refactor gen_fixtures.py to clear its lint baseline without changing arithmetic or generated fixtures.
Inspect the generator, callers, lint configuration, and project gate before edits.
Update only the generator checksum in MANIFEST; do not run fixture generation.
Validate with focused lint and fixture checks, then the full project gate.
Confirmed 80 Ruff findings; the baseline contains 16 generator-specific lint pairs. CodeGraph status matches this checkout.
Refactored annotations, docstrings, exception messages, signature helpers, and route X evaluation; remaining lint fixes are targeted comprehensions and grouping.
Focused Ruff and fixture-integrity checks pass; 16 Ruff baseline pairs removed. Added Rust tests that isolate numeric helpers without importing oracle dependencies.
Focused Rust tests pass and fail against the original generator. Review found eval strips leading spaces and tabs; preserved that behavior and added a regression case.
Gate passed Rust, no_std, documentation and fixture replay checks, then staticcheck failed because its default cache is read-only. Rerun with writable target caches; arithmetic AST comparison confirms every original binary expression is preserved.
Final Rust expression tests pass with whitespace coverage; both new tests fail against the original generator. The rerun has passed Rust, Ruff, Clippy, replay and no_std checks and is rebuilding Go caches inside target/.
- 2026-12-03T11:06:09Z launcher: no commit for 60 s; 391 s elapsed. Files changed so far: docs/worker-notes/demand-c5cbbcc93f004a95927edaa9d0639ec9.md, tests/fixtures/MANIFEST, tests/gen_fixtures.rs, tools/lint/ruff-baseline.toml, tools/oracle/gen_fixtures.py.
Writable caches resolved staticcheck. Go lint reports zero issues; Go race tests pass. Gate is completing cross-platform builds and Perl checks.
Completed: all 80 generator lint findings cleared, all 16 generator baseline pairs removed, and only its MANIFEST checksum updated. Fixture data and public APIs are unchanged. The complete project gate passed with GATE GREEN using writable target caches; the two new Rust tests pass in 0.15 seconds.
