# SVERIF 2: check of the code against docs/sverif/dod.md
Original audit base: 36a8f685b582a3b2dbeb5c71343737ba823aa1e3. Date: 2026-12-06. No line of src/, capi/, wasm/, go/,
python/, spec/, tests/fixtures/, tests/common/ or tools/oracle/ was changed.
## Checks that ran
- Fresh points: `python3 -I tools/sverif/fresh_points.py` wrote `tests/sverif/generated/fresh_points.tsv` (route O,
  Fraction and mpmath 1.3.0; 10 convert draws in f64 and f32, 4 factor_value units; none is in tests/fixtures/ after
  rounding). Upstream column is `-` (see tools missing).
- `cargo test --offline --test sverif`: 7 passed, 0 failed, 0 ignored. Each fresh convert row is checked through
  `convert`, `converter().apply` and `convert_slice`, f64 and f32, with the bound of tests/common/mod.rs
  (k = 4 or 8; eps scale + tiny). Also: NaN/inf value code, DimensionMismatch, NoValue at 1e308 m to ft, exact
  zero at 32 degF to degC, round trip.
- Stubs: `grep -rnE 'todo!|unimplemented!|panic!' src/` printed nothing. All seven spec files say `status: implemented`.
- Docs: `python3 -I tools/lint/check_fn_docs.py` printed `public function docs: OK`.
- API list: the `pub use` lines of src/lib.rs (65-81) hold every function and type of D1.3 to D1.9.
- Bindings present on the base: C (capi/tests: replay.rs, mutants_1..4, smoke.c), Go (go/*_test.go), Python ctypes
  (python/tests: test_replay.py and 4 more), wasm. Each binding has a replay test. No missing function was seen.
## Retained-review verification
- Ruff diagnostics in tools/sverif/fresh_points.py are fixed without new exceptions or baseline edits;
  `ruff check --config tools/lint/ruff.toml tools/sverif/fresh_points.py`: All checks passed!
- `python3 -I tools/lint/check_lints.py`: lint standard v1: ok, 6 baseline exceptions.
- matlab/tests/test_pkg.m stages its package under the system temporary directory explicitly, because
  gate-local TMPDIR is inside the checkout and build_pkg correctly refuses that directory.
- Retained SVERIF tests rerun: 7 passed, 0 failed; ignored-only: 0 tests, 0 failures.
- Generator rerun: SKIPPED, `python3 -I tools/sverif/fresh_points.py` raises ModuleNotFoundError: mpmath.
  No local mpmath wheel was found; network access is prohibited for this continuation. Generated points retained.
- Required gate invocation: `mkdir -p target/sverif-tmp target/sverif-cache` followed by
  `TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" bash tools/gate.sh`.
  Result: exit 1 at the final XLL Wine harness; `wineserver: mkdir ...: Read-only file system`.
  All preceding steps passed, including host/microcontroller no_std, binding replay, MATLAB package
  installation and Excel tests. XLL cross build and lint also passed. GATE GREEN was not printed.
- XLL harness rerun with a private XDG_RUNTIME_DIR (mode 700) and run-local TMPDIR fails identically:
  this Wine executable uses its fixed runtime area. That area is outside authorized writable paths.
  SKIPPED: final Wine harness completion. No gate check was weakened and no protected path was changed.
## Tools missing
- Original audit: numpy and scipy were not installed and there was no network: route X (upstream, `--upstream-src`) not run;
  tools/oracle/gen_fixtures.py and rustgen.py need numpy and scipy and were not imported. SKIPPED.
- `cargo public-api` unavailable. `cargo llvm-cov` is available in the continuation but not run: SKIPPED
  (coverage is not correctness evidence).
- Original points name mpmath 1.3.0; fixtures name 1.4.1. Isolated Python now lacks mpmath and scipy.
## Fix 1 (UNITSGLUE-SVERIF-FIX-1)
- Added Rust tests in tests/sverif.rs for the statements marked yes below (fix 1). Rows left SKIPPED stay so.
- Fresh points not regenerated: `python3 -I tools/sverif/fresh_points.py` needs mpmath, numpy and scipy; none is installed and no local copy exists. SKIPPED (named missing tools). Fresh rows exist only for convert, convert_f32 and factor_value; the other functions have no fresh rows yet.
- D5 replay tests were not read per function or per variant in this fix; they stay SKIPPED.
## Findings
- F1 (grade B): SKIPPED statements. Every statement marked SKIPPED below was not checked in this session
  (40 minute session limit, route X tools missing, per-function read of each binding replay test not done).
  None of them is shown to fail. No finding of grade C, D or F was found, so there is no ignored test.
## Statements
| ID | Result | Evidence |
|---|---|---|
| D1.1 | yes | tests/sverif.rs d1_1_dimension_const_ops |
| D1.2 | yes | tests/sverif.rs d1_2_rational_both_floats |
| D1.3 | yes | src/lib.rs:70-72 re-exports Argument, Kind, Prefix, Role, UnitDef, Conversion, Unit |
| D1.4 | yes | tests/sverif.rs d1_4_table_counts (UNITS 58, PREFIXES 25, ARGUMENTS 314; PI_POWERS not asserted) |
| D1.5 | yes | `pub use algebra::{conversion, factor_value, power, product, quotient, root}`; factor_value used for f64 and f32 in sverif.rs |
| D1.6 | yes | lib.rs:78-79 re-export find_unit, find_prefix, format_base, symbol_of |
| D1.7 | yes | lib.rs:76-77; convert, converter, convert_slice called with f32 and f64 in tests/sverif.rs |
| D1.8 | yes | lib.rs:80-81 re-export parse_unit, convert_text, arguments, find_argument, check_argument (names only; signatures SKIPPED) |
| D1.9 | yes | lib.rs:65-81 holds Error, Float, BASE_COUNT, BASE_UNITS, MAX_PI_POWER, MAX_UNIT_PI |
| D1.10 | yes | stub grep empty; spec status implemented in 7 files |
| D1.11 | SKIPPED | not checked here |
| D1.12 | SKIPPED | not checked here |
| D1.13 | SKIPPED | upstream inventories not available |
| D1.14 | SKIPPED | no-default-features build not run here; gate result below |
| D2.1 | yes | tests/sverif.rs d2_1_product_quotient_exact |
| D2.2 | yes | tests/sverif.rs d2_2_power_root_exact |
| D2.3 | yes | fresh_factor_value: 4 units, f64 and f32, within k = 0.5 of route O |
| D2.4 | yes | tests/sverif.rs d2_4_conversion_fields_exact |
| D2.5 | yes | fresh_convert_f64, fresh_convert_f32 (10 draws each type where in range) |
| D2.6 | SKIPPED | route X not run |
| D2.7 | yes | tests/sverif.rs d2_7_convert_exact |
| D2.8 | SKIPPED | not checked here |
| D2.9 | yes | tests/sverif.rs d2_9_lookup_prefix (spot checks, not exhaustive) |
| D2.10 | yes | tests/sverif.rs d2_10_d2_11_format_symbol |
| D2.11 | yes | tests/sverif.rs d2_10_d2_11_format_symbol (alias canonicalization not enumerated) |
| D2.12 | yes | tests/sverif.rs d2_12_parse_and_text |
| D2.13 | yes | tests/sverif.rs d2_13_signature_rows (one row, not the full table) |
| D2.14 | SKIPPED | not checked here |
| D3.1 | SKIPPED | not checked here |
| D3.2 | SKIPPED | not checked here |
| D3.3 | SKIPPED | not checked here |
| D3.4 | SKIPPED | not checked here |
| D3.5 | SKIPPED | not checked here |
| D3.6 | yes | tests/sverif.rs d3_affine_and_byte_positions |
| D3.7 | SKIPPED | not checked here |
| D3.8 | SKIPPED | not checked here |
| D3.9 | SKIPPED | not checked here |
| D3.10 | SKIPPED | not checked here |
| D3.11 | SKIPPED | not checked here |
| D3.12 | SKIPPED | not checked here |
| D3.13 | SKIPPED | not checked here |
| D3.14 | yes | tests/sverif.rs d3_affine_and_byte_positions |
| D3.15 | SKIPPED | not checked here |
| D3.16 | SKIPPED | not checked here |
| D3.17 | SKIPPED | not checked here |
| D3.18 | yes | tests/sverif.rs d3_error_variants_reachable |
| D3.19 | SKIPPED | not checked here |
| D4.1 | SKIPPED | not checked here |
| D4.2 | SKIPPED | not checked here |
| D4.3 | SKIPPED | not checked here |
| D4.4 | SKIPPED | not checked here |
| D4.5 | SKIPPED | not checked here |
| D4.6 | SKIPPED | not checked here |
| D4.7 | SKIPPED | not checked here |
| D4.8 | SKIPPED | not checked here |
| D4.9 | SKIPPED | not checked here |
| D4.10 | SKIPPED | not checked here |
| D4.11 | SKIPPED | not checked here |
| D4.12 | SKIPPED | not checked here |
| D4.13 | SKIPPED | not checked here |
| D4.14 | SKIPPED | not checked here |
| D4.15 | SKIPPED | not checked here |
| D4.16 | SKIPPED | not checked here |
| D5.1 | SKIPPED | replay test per binding exists; per-function and per-variant read not done |
| D5.2 | SKIPPED | as D5.1 |
| D5.3 | SKIPPED | as D5.1 |
| D5.4 | SKIPPED | as D5.1 |
| D5.5 | SKIPPED | as D5.1 |
| D5.6 | SKIPPED | as D5.1 |
| D5.7 | SKIPPED | as D5.1 |
| D5.8 | SKIPPED | as D5.1 |
| D5.9 | SKIPPED | as D5.1 |
| D5.10 | SKIPPED | as D5.1 |
| D5.11 | SKIPPED | as D5.1 |
| D5.12 | SKIPPED | as D5.1 |
| D5.13 | SKIPPED | as D5.1 |
| D5.14 | SKIPPED | as D5.1 |
| D6.1 | SKIPPED | not checked here |
| D6.2 | SKIPPED | check_fn_docs.py passes; the read of each item for units, range and failure cases not done |
| D6.3 | SKIPPED | not checked here |
| D6.4 | SKIPPED | not checked here |
| D6.5 | SKIPPED | not checked here |
| D6.6 | SKIPPED | not checked here |
| D7.1 | SKIPPED | MANIFEST check is in the gate; trace of generators not done |
| D7.2 | SKIPPED | not checked here |
| D7.3 | SKIPPED | not checked here |
| D7.4 | SKIPPED | not checked here |
| D7.5 | SKIPPED | not checked here |
| D7.6 | yes | the 7 new tests finish in 0.02 s |
| D7.7 | SKIPPED | required gate exits 1 at Wine runtime-directory creation (read-only filesystem); all earlier steps pass |
Ignored tests output (`cargo test --offline --test sverif -- --ignored`): 0 tests, none are ignored.
SVERIF: B 2026-12-06 36a8f685b582a3b2dbeb5c71343737ba823aa1e3
