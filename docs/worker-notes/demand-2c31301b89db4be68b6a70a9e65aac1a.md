# R3-2 binding fresh checks
- Found: the C driver (test r3_2_*) already exists from an earlier attempt; report says Go (D5.8), wasm/Python records (D5.13), and the D5.3 1..10 matrix remain.
- Plan: add Go, wasm and Python fresh drivers in tests/sverif.rs, comparing with the same core lines/oracle digits; update report.md.
- 2026-12-09T00:35:37Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/gate-prerequisites.mjs, .github/workflows/npm.yml, .github/workflows/release.yml, .github/workflows/wheels.yml, .gitignore, .mypy_cache/3.13/cache.3.db, Cargo.toml, README.md, capi/tests/replay.rs, docs/mutants/4-rational-float.md, docs/mutants/5-rational-float.md.
- Fixed committed merge markers in tests/sverif.rs; added Go/wasm/Python drivers; sverif 46/46 pass; report updated. Next: gate.
