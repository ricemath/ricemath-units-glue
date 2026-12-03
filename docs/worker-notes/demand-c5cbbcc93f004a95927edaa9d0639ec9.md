I will fix the reported generator type error and reduce added function count to the budget.
I will preserve arithmetic order and fixture bytes, updating only the generator checksum.
I will run focused lint and integrity checks, then the project gate.
- 2026-12-03T11:09:32Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-c5cbbcc93f004a95927edaa9d0639ec9.md, tests/fixtures/MANIFEST, tests/gen_fixtures.rs, tools/lint/ruff-baseline.toml, tools/oracle/gen_fixtures.py.
Reproduced the type error. Narrowed numeric constants, removed three function definitions, and extended rejected constant cases; fixture bytes remain untouched.
Focused tests, Ruff, manifest integrity, Clippy, and Rust gate stages passed. Pyright reports only missing oracle imports. The gate hit a read-only staticcheck cache; retrying with writable cache environment.
Extended regression coverage confirms signature error precedence and shared conversion paths. The writable-cache gate passed Rust checks and Go lint; remaining port checks are running.
Verified exactly three named functions removed; fixture data, generated tables and public API paths match the dependency base. Isolated Pyright check of the evaluator passes with zero errors. Gate is finishing Go cross-builds.
