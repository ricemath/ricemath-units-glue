# SVERIF rechecks: code against docs/sverif/dod.md
Current recheck: 2026-12-31. Assigned base: 18efdfab54704e87a3c3e2317a3fc762fe4790eb.
Earlier dated sections below are historical; the statement table and recheck 5 findings are current.
Original audit base: 36a8f685b582a3b2dbeb5c71343737ba823aa1e3.

## Recheck evidence
History of recheck 1. Current findings and evidence are in recheck 5 at the end.
- `cargo test --offline --locked -j 2 --test sverif`: 24 passed, 0 failed, 0 ignored, 0.02 s.
  `-- --ignored`: 0 tests. No ignore attribute needed removal. Fresh convert checks now include convert_text.
  New tests cover float input errors, signed zeros/extremes, subnormal identity neighbors and all allowed prefixes.
- Isolated system Python: `ModuleNotFoundError: No module named 'mpmath'`. The permitted fallback interpreter
  imports mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1. No package source was read and nothing was downloaded.
- `<oracle-python> -I tools/sverif/fresh_points.py --out target/sverif-fresh-points.tsv`: exit 0.
  All numeric rows equal the retained generated file (only the header package version differs).
  The generated file is outside this row's allowed paths and was left unchanged.
- Independent oracle check imports gen_fixtures, calls units_rs() without writing its returned text, and compares
  every fresh convert row through x_convert(src,dst,value,text=False) and text=True with route O within B.
  Output: `O/S: 58 table definitions, both type roundings and pi powers agree`;
  `Fresh scipy route X: scalar/text 16 rows agree with O within B`.
  Rust fresh O assertions plus these X comparisons imply the required B + abs(x-o) comparison.
  fresh_points.py's upstream column remains `-`; its --upstream-src switch only imports a version.
- Gate checks already passed: fixture hashes, 7 specs/19 implemented functions, public function docs, Rust
  workspace tests, 52 core doctests, no_std host tests, rustdoc and microcontroller build. Final gate result is recorded below.
- Required gate invocation: `mkdir -p target/sverif-tmp target/sverif-cache` then
  `TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" bash tools/gate.sh`
  (run with nice priority 10). Exit 1 at the final Wine harness; final diagnostic, with path elided:
  `wineserver: mkdir <system runtime directory>: Read-only file system`. GATE GREEN was not printed.
  C smoke: 943 checks; wasm/MATLAB: 3662 rows each, zero differences; ctypes: 3135 passed;
  Perl: 8305 checks; Excel: 20 passed, 2186 replay rows; XLL cross build and lint passed.
  The same fixed-runtime failure was recorded in the preceding report, including a private-runtime retry.
  No protected runtime directory or gate step was changed to bypass it.
- No source implementation, protected fixture, spec, manifest, dependency, task plan or Petri net changed.
  No board/service reads, remote writes or publishing. No new dependency or lint exception.

## Historical findings (recheck 3)

For the current repair dispositions, see the final section and docs/sverif/followups.md.
Historical state at recheck 3; superseded by the current statement table and recheck 5.
- F1 (grade B, OPEN, narrowed to documentation). No numerical or binding defect was shown, so no test is ignored.
  - CLOSED in recheck 3: D5.2, D5.3, D5.4, D5.8, D5.13 (evidence in the table).
  - CLOSED before and still passing: D3.3, D3.6, D3.7, D3.9, D3.10 (r3_d3_* tests), D7.3 (r3_3 tolerance test).
  - OPEN, grade B: D6.1 (Perl, MATLAB/Octave and Excel item checklists absent), D6.2 (Prefix and Float::from_mantissa
    text), D6.4 (docs/c-api.md has no staged Rational/pi reference), D6.5 (items without an own example),
    D6.6 (obsolete PLAN sentences).
- SKIPPED: D1.13 and the external citation part of D6.3 (inputs not supplied).
- Grade B: the open statements above are not met. docs/sverif/followups.md groups them into six R4 rows.

## Statement results
`yes` means the named check passed. `no` means the stated proof obligation is not fully met, with its exact
remaining gap recorded; it does not assert that the implementation returned an incorrect value.
All previously SKIPPED statements were reconsidered against the available tests, oracle and source records.

| ID | Result | Evidence |
|---|---|---|
| D1.1 | yes | tests/sverif.rs d1_1_dimension_const_ops |
| D1.2 | yes | tests/sverif.rs d1_2_rational_both_floats |
| D1.3 | yes | src/lib.rs:70-72 re-exports Argument, Kind, Prefix, Role, UnitDef, Conversion, Unit |
| D1.4 | yes | tests/sverif.rs d1_4_table_counts; src/generated/units.rs PI_POWERS_F64/F32 each cover -8..8 (17 entries). |
| D1.5 | yes | `pub use algebra::{conversion, factor_value, power, product, quotient, root}`; factor_value used for f64 and f32 in sverif.rs |
| D1.6 | yes | lib.rs:78-79 re-export find_unit, find_prefix, format_base, symbol_of |
| D1.7 | yes | lib.rs:76-77; convert, converter, convert_slice called with f32 and f64 in tests/sverif.rs |
| D1.8 | yes | src/lib.rs re-exports; tests/parse.rs both convert_text instantiations and tests/signature.rs compile all three signature APIs. |
| D1.9 | yes | lib.rs:65-81 holds Error, Float, BASE_COUNT, BASE_UNITS, MAX_PI_POWER, MAX_UNIT_PI |
| D1.10 | yes | stub grep empty; spec status implemented in 7 files |
| D1.11 | yes | Cargo.toml core dependency is libm only; src/lib.rs has no typed wrappers or pint adapter; D-U1 exclusions retained. |
| D1.12 | yes | PLAN Later excludes extra units, decimal factors, rational exponents, calculators, platform matrix and more spec units; present bindings remain graded under D5. |
| D1.13 | SKIPPED | LIMIT L1 (grade B): original pinned upstream public-name inventories and signature input specs remain absent; inspected repository source inventory and extraction headers again. Local generated names cannot prove upstream completeness. No outside source was requested or read. |
| D1.14 | yes | Gate host no-default-features tests and thumbv7em-none-eabihf build pass; src audit has forbid(unsafe_code), no production allocation, libm-only dependency. |
| D2.1 | yes | tests/sverif.rs d2_1_product_quotient_exact |
| D2.2 | yes | tests/sverif.rs d2_2_power_root_exact |
| D2.3 | yes | fresh_factor_value: 4 units, f64 and f32, within k = 0.5 of route O |
| D2.4 | yes | tests/sverif.rs d2_4_conversion_fields_exact |
| D2.5 | yes | fresh_convert_f64, fresh_convert_f32 (10 draws each type where in range) |
| D2.6 | yes | Pinned scipy 1.18.1: gen_fixtures.x_convert scalar/text calls on all 16 fresh convert rows agree with O within B; fresh_convert_f64/f32 now also assert convert_text against O. |
| D2.7 | yes | tests/sverif.rs d2_7_convert_exact |
| D2.8 | yes | fresh_convert_f64/f32 check scalar, prepared apply and slice against fresh O; tests/batch.rs both-precision fixture O/X replays pass. |
| D2.9 | yes | tests/sverif.rs d2_9_lookup_prefix (spot checks, not exhaustive) |
| D2.10 | yes | tests/sverif.rs d2_10_d2_11_format_symbol |
| D2.11 | yes | tests/format.rs every_table_unit_has_its_first_equal_symbol enumerates every equal-row alias class. |
| D2.12 | yes | tests/sverif.rs d2_12_parse_and_text |
| D2.13 | yes | tests/signature.rs every_argument_is_found, argument_runs_cover_the_table, stated_units_have_identity_maps check the full table; fixture replays pass. |
| D2.14 | yes | Pinned oracle gen_fixtures.units_rs() checks 58 O/S definitions and both type roundings; distinct mmHg/torr definitions retained; no protected output written. |
| D3.1 | yes | recheck_float_edges_both_types covers every float entry path, both types, finite signs/zeros and nonfinite error names; fresh negative conversions cover nonidentity maps. |
| D3.2 | yes | tests/sverif.rs r2_boundary_matrix_both_types: both types, scalar/apply/slice/text, overflow, mismatch and zero-point inputs with full error fields and unchanged slices. |
| D3.3 | yes | r3_d3_3_normal_boundary_neighbor_sweep: fresh factors a/(b*2^k) on both sides of 2^-126 and 2^-120*pi^p (p in -4..=4); factor_value, convert, converter and convert_slice give the exact f64 bits, the host-rounded f32 bits, or in f32 NoValue with its reason where f64 succeeds. |
| D3.4 | yes | r2_boundary_matrix_both_types: MAX/-MAX metres to feet give the same NoValue on scalar/apply/slice/text, both types; slice bits unchanged at every position. |
| D3.5 | yes | r2_boundary_matrix_both_types: degF->K and degC->K zero points (both signs of zero) agree bitwise across scalar/apply/slice/text, both types. |
| D3.6 | yes | r3_d3_6_operand_name_matrix: a 7x7 matrix of linear, delta and affine units through product and quotient gives InvalidInput a or b with its reason, or the Fraction factor and dimension; power and root of an affine unit name u, root with n < 1 names n; five text compounds give AffineInCompound with the byte position. |
| D3.7 | yes | r3_d3_7_i128_boundaries_against_fraction: an independent test Fraction (own gcd, checked u128) decides each power k in -14..=14 of g, Qm, qm, mi, ft, in, gal, lb and each product, quotient and conversion of Qm, qm, Gm, nm, m, ft, mi; Qm^2, g^13 and Qm to qm give NoValue (too large) on every path, also convert and convert_exact. |
| D3.8 | yes | src/dimension.rs checked_exponents and rational_powers test both endpoints, exact endpoint results, nonintegral powers and zero denominator; gate passes. |
| D3.9 | yes | r3_d3_9_dimension_exponent_and_conversion_pi: exponents at i32::MAX and i32::MIN overflow to NoValue and their neighbors succeed; deg^k is exact for abs(k) <= 4 and NoValue for abs(k) = 5 (also through product and quotient); every conversion pi -8..=8 between deg powers has exact fields, f64 and f32 values within the bound, and convert_exact refuses pi. |
| D3.10 | yes | r3_d3_10_root_pi_obstruction: with factor 1 and dimension 0, pi alone blocks the root (InvalidInput u, not exact) or gives pi/n; roots of deg^2 and deg^4 succeed, the square root of deg^3 fails; the cube root of gal fails on the factor and (gal^3)^(1/3) is gal. |
| D3.11 | yes | tests/sverif.rs text_exponent_and_nesting_boundaries proves signed 99/100, leading zeros and depths 8/9 with typed byte positions. |
| D3.12 | yes | tests/sverif.rs text_malformed_grammar_positions isolates each documented syntax rule and UTF-8 byte offsets. |
| D3.13 | yes | tests/sverif.rs text_and_lookup_adverse_symbols checks empty/unknown/case/forbidden-prefix failures directly and after a UTF-8 token. |
| D3.14 | yes | tests/sverif.rs d3_affine_and_byte_positions |
| D3.15 | yes | tests/format.rs one_byte_short_fails and text_bytes_and_buffer_boundaries include i32 endpoints; format_base_replays includes empty buffers. |
| D3.16 | yes | tests/signature.rs lookup_errors_follow_signature_order isolates every invalid component; check_argument_replays asserts DimensionMismatch. |
| D3.17 | yes | r2_boundary_matrix_both_types asserts DimensionMismatch {from,to} on convert, converter, convert_text, conversion, convert_exact and convert_slice (slice unchanged); the signature path is covered by tests/signature.rs. |
| D3.18 | yes | tests/sverif.rs d3_error_variants_reachable |
| D3.19 | yes | tests/sverif.rs recheck_every_permitted_prefix exhaustively checks allowed table/prefix pairs, exact-symbol precedence, factors, dimensions, pi, offset and prefix rows. |
| D4.1 | yes | tests/algebra.rs algebra_properties checks commutativity and exponent sums for 100 fresh pairs. |
| D4.2 | yes | tests/algebra.rs algebra_properties checks quotient against product with reciprocal on the same 100 pairs. |
| D4.3 | yes | tests/algebra.rs algebra_properties checks exact root(power) for representable powers 1..3; excluded overflow intermediates are explicit. |
| D4.4 | yes | tests/algebra.rs conversion_properties checks exact reverse ratio, pi and affine zero composition including temperatures. |
| D4.5 | yes | r2_round_trip_and_exact_agreement_both_types: 200 fresh values, m<->ft and psi<->Pa, f32 and f64, within 2 eps. |
| D4.6 | yes | same_unit_preserves_bits and recheck_float_edges_both_types cover both types and signed zeros through scalar/apply/slice/text. |
| D4.7 | yes | r2_round_trip_and_exact_agreement_both_types: float result against convert_exact within k=4 of B, both types. |
| D4.8 | yes | tests/batch.rs slices_match_apply_both_types and fresh_convert_f64/f32 check all methods; source methods use the same arithmetic order. |
| D4.9 | yes | r2_overflow_and_nan_placements_preserve_slice_bits: lengths 1..5, every position, MAX/-MAX/NaN (with payload)/inf; slice bits unchanged. |
| D4.10 | yes | recheck_every_permitted_prefix covers all allowed pairs with exact decimal multiplication; existing every_unit/prefix_finds_its_own_row covers the unprefixed inventories. |
| D4.11 | yes | tests/parse.rs base_form_parses_back checks coherent dimensions/factor/pi; parsed linear base symbols have zero offsets. |
| D4.12 | yes | tests/parse.rs spaces_do_not_change_the_unit and operators_go_left_to_right pass fresh exact properties. |
| D4.13 | yes | tests/parse.rs every_table_symbol_parses; tests/format.rs every_table_unit_has_its_first_equal_symbol enumerate the full table. |
| D4.14 | yes | tests/signature.rs every_argument_is_found, argument_runs_cover_the_table and stated_units_have_identity_maps pass full-table checks. |
| D4.15 | yes | tests/algebra.rs stored_values_follow_the_method compares all 58 cached f64 values bitwise. |
| D4.16 | yes | r2_ordered_and_zero_neighbor_maps_are_nondecreasing: 5 unit pairs incl. affine, 100 ordered values plus 33 zero-point neighbors, both types. |
| D5.1 | yes | capi/tests/replay.rs dispatch lists all 17 operations for both precisions; gate compares all 37 header/export names and compiles C99/C++11 headers. |
| D5.2 | yes | tests/sverif.rs r3_2_fresh_c_exports_against_oracle_and_core: 34 C functions in f64 and f32 equal the core record; fresh convert and factor_value bits meet the route O digits within the row bound (route X agrees with O, see D2.6). capi replay passes the fixture rows. Batch nonexports and affine inputs the C unit struct refuses are explicit. |
| D5.3 | yes | Real C calls give core error kinds and null pointer kind 8 (capi/src/lib.rs probe tests, capi/tests/smoke.c adverse, capi/tests/mutants_1_detail_fault.rs, capi/tests/replay.rs compares core codes); the helpers map kinds 0-10 and unknown codes to the stated numbers and names (smoke.c main, all_exported_kind_codes_and_names_are_exact). PANIC (9) and UNKNOWN_ERROR (10) are shown through the helpers and a read of capi/src/lib.rs run and error_code; no panic is forced. |
| D5.4 | yes | Boundary read of capi/src/lib.rs: every export goes through the export macro and run: null checks, then the core call, put only after success, then finish writes the detail once (zero on success, skipped when null); arguments checks every row before it writes; format_base checks the length before it writes (src/format.rs); field is a C parameter name or empty; the only static is the version text. r3_2 C driver sentinels and the capi tests pass. |
| D5.5 | yes | wasm wrapper loads ABI args/call/call_f32/result/error/function/status/version exports; replay exercises both dispatch paths and metadata; gate builds and checks types. |
| D5.6 | yes | wasm/tests/replay.mjs namedAdapters inventories and compares all 17 adapters with raw dispatch in both modes; freshOracles checks independent exact O, generated fresh O floats and fresh inputs using propagated generated SciPy X factors. See wasm recheck below. |
| D5.7 | yes | replay.mjs checks every STATUS constant, native status_name (also parameter-encoded codes), UnitsGlueError constructor fields/message, actual core kinds 1-7 and BAD_CALL failures, and injected 8/9/10 through the real load throw path in both modes. |
| D5.8 | yes | tests/sverif.rs r3_2_fresh_go_against_oracle_and_core: 17 Go functions, float64 and float32 where generic, equal the core on every fresh input; convert and factor_value meet route O (route X as D2.6). go/replay_test.go replays the fixtures in the gate. |
| D5.9 | yes | Go dimension/rational/unit/table test files compile and exercise typed methods, both rational float types, checked i128 bounds and Kind/Role strings. |
| D5.10 | yes | go/unitsglue_test.go TestErrors exercises all seven typed errors, errors.Is/errors.As and retained fields; module adverse-call fixture tests pass. |
| D5.11 | yes | capi/tests/replay.rs ctypes_binding_checker_passes_fresh_numeric_exception_and_limit_checks drives the package over the built C library: all 17 functions in both ordinary and _f32 forms are checked against values from the unit definitions (km/m factors, exponents, Fraction results, 1e-12 / 1e-6 relative bounds), not against core output. |
| D5.12 | yes | Same test: all ten classes (InvalidInput, UnitSyntax, UnknownUnit, PrefixNotAllowed, AffineInCompound, DimensionMismatch, NoValue, NullPointer, Panic, UnknownError) have the stated names and bases (ValueError; ArithmeticError for NoValue), status/position/name/reason and the five marked native detail fields appear only when their set bit is on; unknown code 77 maps to UnknownErrorError; a missing library raises LibraryNotFoundError (an OSError naming the path). Four real C failures (mismatch, unknown unit, syntax, invalid input) are raised in both precisions. |
| D5.13 | yes | tests/sverif.rs r3_2 tests for C, Go, wasm and Python ctypes compare unit, conversion, rational, prefix and argument records (both roles) with the core; signed i128 limits: r3_2_fresh_go_against_oracle_and_core (Go), capi replay (C), wasm boundaryRecords, ctypes limit round trip. |
| D5.14 | yes | Present surfaces: C, wasm, Go, ctypes; pyo3/SIMD absent and excluded. Batch APIs absent from these binding inventories are excluded, while core batch remains graded. |
| D6.1 | yes | CLOSED F1a: repaired_binding_item_checklists checks every scalar item in Perl, MATLAB/Octave, Excel and XLL guides; inspected explicit units, dimensionless metadata and SI/IP signature summaries. Other scoped item maps remain in the audit below. |
| D6.2 | yes | CLOSED F1b: repaired_range_and_precision_documentation checks Prefix is not table-validated and Float::from_mantissa states rounding at/above 2^MANTISSA_DIGITS; read both policies including staged f64-to-f32 rounding. |
| D6.3 | SKIPPED | LIMIT L2 (grade B): signature.yaml still claims historical direct read of pinned external specs; original specs are absent, so this cannot be independently confirmed. Read states and locators were not changed; no new citation is inferred. |
| D6.4 | yes | CLOSED F1c: repaired_range_and_precision_documentation checks docs/c-api.md staged rounding, ties to even, source-unit zero and cached double policy; read the exact Rational versus caller-type pi arithmetic explanation. |
| D6.5 | yes | CLOSED F1d: repaired_core_item_examples, repaired_c_and_go_examples_have_no_gaps and r3_3_c_and_go_items_map_to_example_or_gap; 96 Rust doctests, all 17 Go scalar Examples and C static/shared examples rerun. Current example maps contain no gap rows. |
| D6.6 | no | OPEN F1e (grade B): PLAN still says no code exists, no CI workflow, and defers present bindings; compared the proposed corrections with PLAN and present files. Owner standing rule forbids changing an accepted plan. Historical deferrals do not waive any D5 check. |
| D7.1 | yes | check_fixtures reports 10 hashes match; formulas -> rustgen/gen_fixtures constructs definitions and O/S/X values without calling crate code; main owns writes. |
| D7.2 | yes | Pinned oracle imports and units_rs checks ran at 60 digits; Fraction O, independent route_s, libmp rounding S, scipy calls X; no crate calls in those routes. |
| D7.3 | yes | tests/sverif.rs r3_3_fixture_row_tolerance_matches_spec_bound: every float row of values.tsv and values_f32.tsv has k = 0.5/2 (factor_value) or 4/8 (conversions) by pi, error rows have no k, exact.tsv has no k column. float_checks adds abs(x-o) only for X; Go, ctypes, wasm and C binding bounds are listed in the R3-3 D7.3 section. |
| D7.4 | yes | All seven module O/X/P test files inspected; tests/fixtures.rs rejects perturbed float/exact/error/position results; format/signature X counts legitimately zero; X_NONE excludes mmHg. |
| D7.5 | yes | Ignored-test inventory empty; --ignored runs zero tests; C replay skips nonexported batch rows and affine inputs unconstructible by linear Unit constructor; unavailable source checks named here. |
| D7.6 | yes | Current SVERIF suite and guide/example tests rerun with zero ignored tests; each executed test finishes under one minute. Current nonpassing statements retain named limits or a specific unavailable explanation. |
| D7.7 | SKIPPED | Current-head full gate belongs to factory merge tests and is explicitly forbidden in this session. Earlier GATE GREEN runs are historical, not proof for this head. Focused recheck commands are recorded below; factory must run tools/gate.sh and require exit 0 with final line GATE GREEN. |

## R2-1 core numeric additions (D3.2-D3.7, D3.9-D3.10, D3.17, D4.5, D4.7, D4.9, D4.16, D6.1-D6.5)
- New tests in tests/sverif.rs: r2_algebra_and_conversion_exact_fields, r2_conversion_fields_and_factor_values,
  r2_boundary_matrix_both_types, r2_algebra_obstructions_have_error_fields,
  r2_round_trip_and_exact_agreement_both_types, r2_ordered_and_zero_neighbor_maps_are_nondecreasing,
  r2_overflow_and_nan_placements_preserve_slice_bits. Expected values use exact unit definitions and `convert_exact`.
- tests/sverif/generated/fresh_points.tsv and tools/sverif/fresh_points.py are unchanged: the oracle needs mpmath,
  which this machine's isolated Python lacks, and a generated row is never typed by hand.
- No defect was found, so there is no new failing regression test. No tolerance was widened.
- Still open (item names): D3.3 normal-boundary neighbor sweep; D3.6 operand-name matrix of product/quotient/root;
  D3.7 i128 boundary proofs of Rational/power/conversion; D3.9 dimension exponent and conversion pi +/-8;
  D3.10 pi obstruction of root.
- D6.1-D6.5: not re-run in this row beyond the checks recorded above (check_fn_docs, 52 core doctests,
  tests/doc_examples.rs); the per-item units/range/rounding checklist and binding items stay as the gap in each row.

Ignored SVERIF tests: none (24 active tests; --ignored selects zero).


## R2-2 core text and sources audit (2026-12-06)

This section supersedes only the text/source/documentation findings of recheck 1.
The report contract test now verifies every root re-export name, all three pinned source
commits and the named audit sections; this is an inventory check, not proof of unavailable sources. The
remaining numerical and D5 findings above remain open. No ignored test was enabled;
there are now 28 active SVERIF tests. Production code, PLAN, source citations and the
protected oracle outputs were not changed. No upstream units library was read or run.

### Fresh parser and API evidence

`tests/sverif.rs::text_exponent_and_nesting_boundaries` proves successful dimensionless
powers 99, +99 and -99, with leading zeros, and Syntax at the integer's first byte for
100, +100 and -100, also with leading zeros. Eight nested parentheses succeed; the
ninth opening parenthesis fails at its byte position.
`text_malformed_grammar_positions` isolates empty text, leading operator, missing right
operand, duplicate operator, empty group, unclosed group, extra closing delimiter,
adjacent operands, missing exponent, sign without digit, whitespace after sign, repeated
power, digit in symbol, tab/newline whitespace, Greek mu (U+03BC, outside the grammar),
and failures following U+00B5. Each assertion matches Error::Syntax and its byte position.
`text_and_lookup_adverse_symbols` covers empty lookup, unknown name, case mismatches
(pa, MOL, Kg), mkg/kft/kdegC forbidden prefixes and the unknown double prefix damkg;
embedded errors after `µm / ` assert byte 6. Empty parser text is Syntax, as the grammar
requires, whereas empty lookup is UnknownUnit. Empty/unknown/case/whitespace prefix
queries assert UnknownUnit at zero. These close D3.11-D3.13 without changing their contracts.

`tools/sverif/fresh_points.py` now requires mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1.
The retained output is generated, never hand-edited. The generator rejects an exact key
already in tests/fixtures/exact.tsv; the Rust test independently checks that freshness.
`fresh_text_and_signature_exact_o_and_x` requires at least three exact O rows each for
find_unit, find_prefix, format_base, symbol_of, parse_unit, arguments, find_argument and
check_argument. All valid prefix symbols already occur in the old fixtures, so the three
fresh prefix rows are adverse queries evaluated by the independent oracle. The old full
valid-prefix inventory still runs. Signature expectations come from tools/glue/signatures.tsv
and Fraction conversions, never from the Rust table or functions under test. This checks
extraction-to-API consistency, not the unavailable original source extraction.

Applicable X values are retained for fresh lookup and parser unit factors (8 eps), and
for factor_value, convert and convert_text in both precisions (B + abs(x-o)). Formatting,
symbol canonicalization, prefix text metadata and signature tables have no independent
scipy text/table equivalent; X is not applicable to those exact records. Fraction exact
text equality remains required even when X exists. All fresh float paths also retain O
bounds. The generator uses only permitted oracle value calls, not scipy source.

### D1.13 and D6.3 source inventory and missing inputs

| Permitted input | Available local evidence and classification | Missing input / disposition |
|---|---|---|
| ricemath-psychro e24a87679ddd97def8fa84e8f1ab7d02153f86d4 | tools/glue/signatures.tsv records 45 spec files, 314 rows, si/ip. Every retained name is a signature-table input, not an implementation of that external function. | Original pinned spec/**/*.yaml and public-name inventory at this commit. Cannot confirm completeness or direct-read extraction; SKIPPED. |
| ricemath-fluid-friction dd9d40860a3c75115575ed37d668c92254339555 | Extraction header records 38 specs with no stated units, zero signature rows; D-U8 explicitly documents this gap. | Original 38 pinned specs and public-name inventory. Cannot classify unlisted names; SKIPPED. |
| ricemath-ht-hx 11b949c9e4d5273c56b61bb6de2b5a7b885978f2 | Extraction header records 9 specs with no stated units, zero signature rows; D-U8 applies. | Original 9 pinned specs and public-name inventory. Cannot classify unlisted names; SKIPPED. |
| mpmath 1.4.1, numpy 2.5.5, scipy 1.18.1 | Installed value interfaces support O/S/X; they are oracle dependencies, not core API additions. | Pinned documentation inventories were not supplied in the checkout. Imports establish versions, not a complete public-name list. |
| Python 3.14.4 and PyYAML 6.0.3 documentation | Generator infrastructure, not scoped Rust unit functions. | Pinned documentation inventories absent; no upstream API completeness claim. |
| SI Brochure / NIST SP 811 | PROVENANCE explicitly says not read. Algebra, convert, batch and lookup specs keep locator missing/read none; format and parse use stated conventions, missing/none. | Source text is not permitted for reading under current provenance; no fabricated section/page. |
| Signature spec citation | spec/signature.yaml names the three pinned repositories, locator spec/**/*.yaml, read direct by the generator. | Truthfulness of the historical direct-read claim cannot be independently certified from extracted rows. Retain SKIPPED D6.3 for this part. |
| pint, astropy.units, sympy.physics.units, uom | PROVENANCE forbids reading/running/porting them. uom wrappers and pint adapters are explicitly excluded by D-U1. | No permitted pinned public inventories supplied. Do not infer inventories from prohibited source or tests. |

No network fetch is authorized in this session and no additional provenance permission was
added. D1.13 remains SKIPPED with the exact missing inventories above; availability of an
installed oracle package does not close a documentation inventory obligation. Every local
root name in the following checklist is in scope; excluded functionality remains the exact
PLAN Later list apart from the obsolete binding deferrals identified below.

### D6.1-D6.5 public item checklist

Historical pre-repair checklist: gap wording below describes recheck 2, not the current statement results. Recheck 5 independently checks the subsequent repairs.

In this table “doctest” means the item's Rustdoc Examples block, compiled by the gate.
A prose audit and an ordinary test are distinguished from a compiling documented example.
N/A means a dimensionless control, exact metadata or an error type, not an omitted scale.
The checklist records gaps rather than changing public docs in this tests-only row.

| Named public item(s) and documentation | D6.1 units / D6.2 range and failures | D6.4 type policy / D6.5 compiling example or specific gap |
|---|---|---|
| algebra::product | Unit operands, exponent sums; linear only, i32/i128 and pi +/-4, a then b errors explicit. | Exact operation; doctest product. |
| algebra::quotient | Unit quotient; same linear and representation limits, operand errors explicit. | Exact; doctest quotient. |
| algebra::power | Unit power, dimensionless i32 k; affine refused even at zero, overflow limits explicit. | Exact; doctest power. |
| algebra::root | Unit root, dimensionless positive n; integral exponents and exact integer factor roots, u/n errors explicit. | Exact; doctest root. |
| algebra::factor_value | Scale to coherent SI, excludes offset; finite normal factor required. | Rational once to T, staged rounded pi in T; doctest is f64 only, documented f32 example gap. Fresh tests exercise both types. |
| algebra::conversion | Exact map from source to target, source zero, ratio and pi meaning; mismatch/i128/nonrational affine limits. | Exact; doctest conversion. |
| convert::convert | Source value to target value with same dimensions; finite inputs, normal ratio, finite result, stated B. | Arithmetic in T, rounded zero/ratio; own doctest plus both-type SVERIF checks. No f64 coefficient-only policy. |
| convert::convert_exact | Rational source to target; excludes irrational pi ratio and overflow, dimensions checked. | Exact Fraction-style map, float N/A; own doctest. |
| batch::Converter, converter, convert_slice | Prepared source-to-target map; finite values, normal coefficients, transactional slice failure. | T-rounded coefficients and apply arithmetic; function doctests; Converter type has no standalone Examples block. |
| Converter::ratio, zero, apply | Ratio includes pi, zero is in source unit, apply returns target value; apply finite input/result failures. | Rounded T accessors and arithmetic; method doctests compiled. |
| lookup::find_unit | Case-sensitive symbols and exact-prefix precedence; empty/unknown/prefix errors, exact factor limits. | Exact returned Unit plus cached f64 scale; own doctest. |
| lookup::find_prefix | Text to exact symbol/name/decimal exponent; absent/empty names fail. | Exact metadata, f32 N/A; own doctest. |
| format::format_base | Dimension to coherent base text in SI base order, dimensionless 1; inadequate byte buffer fails. | Integer/text operation; own doctest. |
| format::symbol_of | First equal table unit's symbol, not arbitrary expression; no match gives InvalidInput u. | Exact comparison, f32 N/A; own doctest. |
| parse::parse_unit | Text to Unit, explicit grammar and affine rule; byte errors, depth 8, exponent 99, algebra overflow. | Exact algebra plus stored f64 scale; own doctest. |
| parse::convert_text | Source text/value to target text/value; finite check, from then to parse errors and conversion errors. | Delegates to T conversion; own doctest is f64, f32 documented example gap. Fresh tests cover both. |
| signature::arguments | Static run for exact crate/function/variant; ordered InvalidInput names. | Text/table metadata, f32 N/A; own doctest. Returned rows carry units; function summary could explicitly name stated SI/IP semantics (documentation gap). |
| signature::find_argument | First named argument in run; preceding key errors then name error. | Exact metadata; own doctest. Unit semantics refer to Argument fields/module rather than own summary (gap). |
| signature::check_argument | Exact caller-unit to stated-unit map; mismatch and exact arithmetic errors. | Exact; own doctest, no independent package table X. |
| Dimension; new, is_dimensionless, mul, div, powi, pow_ratio | Seven i32 exponents kg,m,s,A,K,mol,cd; checked arithmetic and integral rational powers. | Exact; method doctests. Type-level standalone example gap. |
| Dimension::{DIMENSIONLESS,MASS,LENGTH,TIME,CURRENT,TEMPERATURE,AMOUNT,LUMINOUS_INTENSITY,AREA,VOLUME,SPEED,FORCE,PRESSURE,ENERGY,POWER} | Named dimensions, units from base exponent order; constants cannot fail. | Exact metadata; no documented example per constant (D6.5 gap). |
| Rational; ZERO, ONE, from_int, new, numer, denom, is_zero, is_positive, checked_mul, recip, checked_div, checked_sub, checked_powi, to_float | Reduced signed i128 num/positive den; denominator, overflow and reciprocal errors documented. Physical units N/A. | to_float rounds once to chosen type, returns None outside normal range; method doctests; type/ZERO/ONE standalone example gaps. |
| Unit; ONE, new, dimension, factor, pi, offset, value, is_affine | SI=(v+offset)*factor*pi^pi; positive exact factor, finite cached value, pi +/-4; constructor errors explicit. | value is stored f64; factor_value<T> is target policy. Method doctests; type and ONE standalone example gaps. |
| Conversion; ratio, pi, zero | Map target=(source-zero)*ratio*pi^pi; zero in source unit, exact ratio, pi +/-8. | Exact getters; method doctests; type standalone example gap. |
| UnitDef::{symbol,name,kind,prefixable,unit} | Symbol, name, classification, prefix permission and Unit documented; plain record cannot fail. | Exact metadata and Unit cached f64; no record example (D6.5 gap). |
| Prefix::{symbol,name,exponent} | Factor 10^exponent explicit; exact metadata, record construction unrestricted. | f32 N/A; no record example or explanation that arbitrary constructed exponents are not table-validated (D6.2/D6.5 gap). |
| Argument::{krate,function,variant,role,name,stated,expression,unit} | External spec names and original/normalized unit text distinguished; record cannot fail. | Exact fields plus Unit; no complete record example (D6.5 gap). |
| Kind::{SiBase,SiDerived,SiAccepted,Customary,Temperature}; Role::{Input,Output} | Categories and input/output semantics explicit; physical numeric range N/A. | Exact enums; no documented example per enum/variant (D6.5 gap). |
| Error::{InvalidInput,Syntax,UnknownUnit,PrefixNotAllowed,AffineInCompound,DimensionMismatch,NoValue}; Display | Names, reasons, zero-based byte positions and from/to dimensions documented. | Non-numeric; no enum/variant compiling example (D6.5 gap); d3_error_variants_reachable exercises behavior. |
| Float; ZERO, ONE, EPSILON, MAX, MIN_POSITIVE, MANTISSA_DIGITS, MIN_NORMAL_EXP, MAX_FINITE_EXP; from_f64, to_f64, from_mantissa, abs, ldexp, is_finite, pi_power | Sealed f32/f64; numerical constants, exactness limits, ldexp range and pi table +/-8 described. Physical units inherited from caller. | Target type and libm stated; no trait-item examples (D6.5 gap). from_mantissa out-of-contract behavior is unspecified. |
| BASE_COUNT, BASE_UNITS, MAX_PI_POWER, MAX_UNIT_PI, VERSION | 7/order, pi limits 8/4, Cargo version documented; no physical quantity or failure. | Exact metadata; individual documented example gaps. |
| UNITS, PREFIXES, ARGUMENTS | Generated counts, unit/prefix/argument meaning and source headers; immutable static metadata. | Exact records with cached f64 unit scale. Individual table example gaps; inventory tests compile and count them. |
| generated::units::{PI_POWERS_F64,PI_POWERS_F32} | Rounded pi table covers -8..8; dimensionless scale. | Separate target precision arrays; individual documented example gaps. |

D6.1/D6.2/D6.4/D6.5 remain `no` where the named gaps above prevent a universal claim.
The compiling-example gate does not by itself prove every constant/record/trait item has
an example. `tests/doc_examples.rs` checks README and guide bodies and indexes root names;
it does not waive those missing item examples.

### Binding text audit (D5 remains in force)

For all 17 scalar functions above, the C names are `rm_unitsglue_<Rust name>` and
`rm_unitsglue_<Rust name>_f32`; Python names are `<Rust name>` and `<Rust name>_f32`.
The mappings apply individually to product, quotient, power, root, factor_value, conversion,
convert, convert_exact, find_unit, find_prefix, format_base, symbol_of, parse_unit,
convert_text, arguments, find_argument and check_argument. C has three additional helpers:
rm_unitsglue_error_kind, rm_unitsglue_error_kind_name and rm_unitsglue_version. Their
physical units are N/A; docs/c-api.md Codes and details names their status semantics.

| Named surface / docs | Units, limits, precision and compiling evidence / gaps |
|---|---|
| C 17 pairs; RmUnitsglueI128, Rational, Unit, Conversion, Prefix, Argument, Text, ErrorDetail and f32 record counterparts in capi/include/ricemath_unitsglue.h | docs/c-api.md Names, arguments and ownership / Function table maps every operation to core meaning; describes UTF-8 lengths, byte capacities, ownership and output ordering. Unit and Conversion equations and base order explicit. double/float distinction stated. Affine record-input limitation explicit. C99/C++11 header checks and capi/examples/example.c compile in gate. A documented compiling call per scalar pair/type/helper is missing; shared example is not per-item D6.5 proof. Precision text should explicitly describe staged Rational/pi conversion by reference to core factor_value<T>. |
| wasm f64/f32: product, quotient, power, root, factorValue, conversion, convert, convertExact, findUnit, findPrefix, formatBase, symbolOf, parseUnit, convertText, arguments, findArgument, checkArgument; load, STATUS, UnitsGlueError | docs/wasm.md Rules, ABI and wrapper tables describe exact bigint fields, typed arithmetic, max ABI list length, errors/traps. Named JS records mirror C fields; units are inherited via those definitions. node wasm/tests/check-types.mjs and wasm/js/example.mjs compile/run in gate. Per named record/method documented example mapping remains incomplete; raw ABI metadata functions have prose but no individual compiling examples. |
| Go Product, Quotient, Power, Root, FactorValue, NewConversion, Convert, ConvertExact, FindUnit, FindPrefix, FormatBase, SymbolOf, ParseUnit, ConvertText, Arguments, FindArgument, CheckArgument | docs/go.md API table maps each scalar name; Float supports float32/64 and underlying named types. Dimension, Rational, Unit, Conversion, UnitDef, Prefix, Argument, Kind, Role and typed errors are listed. Exact record equations and i128 checked limits stated. Gate builds/vets/tests module including examples. D6.5 needs individual documented example coverage for each table/type/constant; tests alone are not that mapping. |
| Python 17 pairs; __version__, Dimension, Rational, Unit, Conversion, Prefix, Argument, Role, ErrorKind, UnitsGlueError and ten mapped errors, LibraryNotFoundError | docs/python.md function/type/error tables and precision rules: Python float widens binary32, exact fields are ints, precision-specific records must match. C limitations inherited and described. Gate runs python/examples/example.py and binding tests. Missing individual compiling example per exact record/error/function pair remains a D6.5 gap. |

This row does not assert fresh binding O/X coverage or close any D5 behavior finding.
The ordinary C/Node/Go/Python gate checks are evidence of compiling examples only to their
actual coverage. No pyo3/SIMD surface is inferred from old or future plans.

### D6.6 proposed corrections (PLAN left untouched)

| Existing PLAN location | Precise proposed replacement / classification |
|---|---|
| Later, not in 0.1: “a Python package ... a C ABI and other languages” | Replace this fragment with “additional bindings beyond the present unpublished C, ctypes Python, WebAssembly, Go, Perl, MATLAB/Octave, Excel Office.js and XLL surfaces”. Keep calculator pages and D-U1 uom/pint deferrals. Documentation gap; present D5 surfaces remain required. |
| Not measured or not done in the seed: “The tolerances of the stub functions are not yet met ... (no code exists)” | Prefix the section with “Historical seed limitations; superseded by the completed rows above.” Replace this bullet with “All seven function modules are implemented; current numerical evidence is docs/validation-report.json and the named gate tests. Remaining SVERIF proof gaps are in docs/sverif/report.md.” |
| Same section: “No CI workflow file: adding one is an owner step. Speed is not measured.” | Replace first sentence with “.github/workflows/ci.yml invokes the offline gate with pinned actions and declared prerequisites.” Replace speed sentence with “No general performance guarantee; per-test durations are recorded by each verification run.” |
| Same section: unread references and signature direct-read exception | Retain the distinction: SI/NIST remain missing/none, signature generator claims direct access to pinned specs. Add “independent confirmation requires original pinned inputs; extracted TSV alone does not establish this claim.” |

These are proposed documentation corrections, not modifications of the accepted plan.
D6.6 remains a documentation finding until the owner authorizes a plan/documentation row.


## Wasm named-method and status recheck

The tests-only wasm row changes `wasm/tests/replay.mjs`; no implementation, generator, fixture or
signature table is changed. `node wasm/tests/replay.mjs` passes all 3662 transcript rows and the
checks below in both precisions (approximately 0.5 s). `node wasm/tests/check-types.mjs` passes
three value exports and all 18 Functions members. No ignored test was enabled or added.

- Given both precision objects, `namedAdapters` compares every named adapter with raw dispatch using
  separately written ABI encoders. Membership assertions reject an adapter or dispatch name omitted
  from the matrix. Unit/rational/conversion/argument/prefix/text outputs are encoded independently;
  comparison requires every ABI value's exact bits.
- Given fresh inputs, `freshOracles` checks unit algebra, rational conversion, dimensions, formatting,
  prefixes and coherent signature units against definitions/exact properties. It consumes all applicable
  retained Fraction/mpmath fresh O points from `tests/sverif/generated/fresh_points.tsv`, including
  affine temperatures through convertText; scalar unit calls exclude affine inputs as documented.
- Fresh inputs -77.125 and 13.375 convert ft/mi/deg to m/m/rad using independent definition O values
  and X factors read from the generated SciPy columns, never from native/crate outputs. X is a fresh
  evaluation using retained reference factors, not a new SciPy invocation. Algebra product/power/root/
  quotient and parsed-unit values also use propagated X factors. Exact structural/text APIs have no
  numeric X route; their exact O/property assertions apply instead. Signature assertions check transport
  and coherent units, not independently unavailable external specification citations.
- Float checks use the type's eps and minimum normal value: B = k*(eps*scale+tiny), k = 0.5 for
  rational factors, 2 for pi factors, 4 for linear conversions and 8 for pi conversions. Only X gets
  B + abs(x-o). Exact fields have no tolerance; widened f32/raw comparisons require equal bits.
- `adverseCalls` checks full parameter-encoded statuses (257 and 513), native input/reason byte copies,
  every reachable core kind, malformed ABI and named inputs, out-of-range bigint limbs and BAD_CALL.
  Errors retain their fields after a successful subsequent call. Statuses 8/9/10 cannot be requested by
  ordinary safe wrapper inputs: an export shim injects each through the real `load` error-reading path,
  with actual module memory/name exports. This proves transport, not a native panic/null-pointer event.
- `boundaryRecords` round trips +/-(2^127-1), multi-limb signed values and reduced i128::MIN/2;
  unreduced i128::MIN is correctly rejected by the rational symmetric magnitude rule. Factors and
  denominators near i128::MAX remain exact across product, quotient and conversion; dimensions cover
  both i32 endpoints and all seven distinct ordered slots. Pi, affine output offsets, both argument
  roles, text fields, frozen records and copied data after memory growth are checked. Nonzero affine
  offsets are output-only in this ABI; they cannot be round-tripped as input units.

### Wasm public-item documentation and executable-example map (D6.1-D6.5)

Paths/section titles below are locators read in this checkout. `docs/wasm.md` sections **Rules**,
**Module ABI**, **JavaScript wrapper**, and its executable Node block describe the shared contract.
That block and `wasm/js/example.mjs` are existing documented examples; the named replay functions
below are executable assertions that exercise each listed public item in both precisions.

| Public item(s) | Units, ranges, failures and precision documented/reviewed | Executable example/check |
|---|---|---|
| load | JavaScript wrapper / Use from Node: bytes, typed view or compiled Module; Promise of independent instance; no physical units. Invalid module is a WebAssembly error. | replay module load; docs Node block checks all source forms |
| Loaded; version, exports, functionNames, f64, f32 | JavaScript wrapper: metadata and two precision objects; version/names dimensionless text, exports Module ABI. | replay initialization, namedAdapters membership; check-types.mjs |
| Functions.call | Module ABI and wrapper: numeric records/UTF-8; max 16777216 values; malformed calls BAD_CALL; f32 rounds float inputs/operations, exact limbs unchanged. | transcript loop; namedAdapters; adverseCalls |
| product | Wrapper/ABI tables: multiply dimensions/scales; zero-offset inputs; i128/i32/pi limits from PLAN D-U5/D-U7; overflow/affine failure. | namedAdapters; freshOracles; boundaryRecords |
| quotient | Same contract with divided dimensions/scales. | namedAdapters; freshOracles; boundaryRecords |
| power | Unit to integer k; checked dimensions/factors/pi, affine/overflow failures; caller precision factor value. | namedAdapters; freshOracles |
| root | Unit and positive integer n; exact factor/dimension/pi root required; invalid n and inexact root errors. | namedAdapters; freshOracles; adverseCalls; example.mjs root error |
| factorValue | Unit scale as number; rational rounds once in selected type, pi multiplication staged in that type (PLAN G1/G4); no physical quantity input. | namedAdapters; freshOracles; example.mjs |
| conversion | Same-dimension units to exact ratio/pi/zero, value map as PLAN G6; mismatch/overflow errors. | namedAdapters; freshOracles; boundaryRecords |
| convert | Input source-unit quantity to target-unit quantity; finite/in-range result; caller-type staged arithmetic. | namedAdapters; freshOracles; adverseCalls; example.mjs |
| convertExact | Rational source quantity to exact target quantity; rational conversion requires representable i128 result and no pi contribution. | namedAdapters; freshOracles; boundaryRecords |
| formatBase | Seven SI exponents to text; buffer size in bytes; insufficient capacity fails. No floating computation. | namedAdapters; freshOracles; adverseCalls; example.mjs |
| symbolOf | Exact unit to canonical symbol text; no numeric result/rounding. | namedAdapters; freshOracles |
| findUnit | Symbol text to exact scale/dimensions, with caller-type value; prefix/unknown symbol failures. | namedAdapters; freshOracles; boundaryRecords; example.mjs |
| findPrefix | Prefix text to dimensionless exponent/symbol/name; unknown symbol fails. No float precision choice. | namedAdapters; freshOracles; docs Node block |
| parseUnit | Grammar text to unit; PLAN G7 and D-U5/D-U7 limits; syntax/prefix/affine/overflow failures; caller-type value. | namedAdapters; freshOracles; adverseCalls; example.mjs |
| convertText | Source/target unit expressions, quantity in/out; affine scales supported; parser and convert errors; caller-type arithmetic. | namedAdapters; freshOracles including temperatures; adverseCalls; example.mjs |
| arguments | Crate/function/variant keys to exact metadata/units; role is 0 input or 1 output; lookup errors. Only unit.value varies with precision. | namedAdapters; freshOracles; boundaryRecords; docs Node block |
| findArgument | Same keys plus name to one row; lookup errors, same record precision. | namedAdapters; freshOracles; boundaryRecords; docs Node block |
| checkArgument | Sends argument.unit and supplied unit; exact same-dimension conversion; affine-input/mismatch errors. Other row metadata is not an input to the ABI. | namedAdapters; freshOracles; docs Node block |
| Rational.num, den | Wrapper records/Module ABI: signed i128 bigint limbs; dimensionless components or quantity in enclosing API. Core src/rational.rs documents reduced positive denominator and symmetric magnitude limit. | convertExact cases in freshOracles/boundaryRecords |
| Unit.exponents, pi, factor_num, factor_den, offset_num, offset_den, value | Wrapper records/Module ABI: kg,m,s,A,K,mol,cd order; rational scale/offset; pi exponent; selected-type cached factor. Offsets must be zero on input. | independent unit codec; freshOracles; boundaryRecords |
| Conversion.ratio, pi, zero | Wrapper records/Module ABI plus PLAN G6: exact target/source ratio, pi exponent, source-unit zero point; bigint fractions unaffected by precision. | independent conversion codec; freshOracles; boundaryRecords |
| Prefix.symbol, name, exponent | Wrapper records: text labels and dimensionless decimal exponent; no float rounding. | independent prefix codec; freshOracles |
| Argument.krate, function, variant, name, stated, expression, role, unit | Wrapper records: counted UTF-8 strings, role 0/1, unit scale/dimension metadata; read-only copied/frozen records. | independent row codec; freshOracles; boundaryRecords |
| STATUS.OK, INVALID_INPUT, SYNTAX, UNKNOWN_UNIT, PREFIX_NOT_ALLOWED, AFFINE_IN_COMPOUND, DIMENSION_MISMATCH, NO_VALUE, NULL_POINTER, PANIC, UNKNOWN_ERROR, BAD_CALL | Module ABI / wrapper / declarations: dimensionless kinds 0..10, BAD_CALL 100, full C parameter codes retained. Native unknown name is 'unknown'. | literal mapping matrix, status_name and constructor assertions; adverseCalls; injected transport statuses |
| UnitsGlueError constructor; status, code, input, reason | Wrapper error paragraph: full status, kind name, C input field and reason; no physical units; constructor also accepts unreachable-kind test data. | constructor matrix, adverseCalls, injected transport statuses; docs Node block/example.mjs |
| ABI memory, args, call, call_f32, result_ptr, result_len, error_ptr | Module ABI call order: u32 addresses, f64 arrays, 208-byte error detail; reacquire views after calls/memory growth. | raw transcript; independent codecs; native error bytes; boundaryRecords |
| ABI function_count, function_name, status_name, version; FUNCTION_NAMES; RM_UNITSGLUE_WASM_BAD_CALL | Module ABI metadata names and status 100; dimensionless counts/text/constants; no float algorithm. | initialization/name membership, mapping matrix, check-types.mjs |

Documentation limitations remain explicit: `docs/wasm.md` Tests section still describes only three
named comparisons and its missing-tool SKIPPED wording predates the current gate prerequisites.
The binding document delegates detailed mathematical limits to the core/PLAN rather than repeating
all per-method errors; Rational's excluded unreduced i128::MIN is stated in core rustdoc, not its
TypeScript interface. The map records those locations; it does not claim the binding prose alone
is exhaustive. SI/NIST sources remain locator missing/read none; this row read no external source
and introduces no citation. D6.3's unavailable external signature citation remains SKIPPED.
Non-wasm D5.13/D6/D7.3 proof gaps are unchanged.

## Go binding inventory (F1: D5.8, D5.13 Go part, D6.1-D6.5 Go part)
Fresh checks: go/replay_test.go `TestFreshChecksBothFloats` (float64 and float32) and `TestFreshExactRecords` compute
expected values with exact `math/big` arithmetic from stated definitions (km = 1000 m, ft = 0.3048 m, min = 60 s),
round once to the target type, and allow 4 eps of the result plus the smallest normal number. No fixture row is read.
Exact-record checks: go/unit_test.go `TestUnitSignedBoundaryRecords` (factor, ratio, zero and offset at +/-(2^127-1),
exact conversion overflow) and `TestUnitPrefixAndRoleValues` (prefix exponents, role values, Role(2) text).
Compiling examples: go/example_test.go ExampleProduct, ExampleConvert, ExampleParseUnit, Example_errors;
go/docs_test.go checks the Go example text and that the docs name every function.
Units: all items work in coherent SI, SI = (v+offset)*factor*pi^pi. Range: factors are signed 128-bit rationals.
Failure: the seven typed errors (go/unitsglue_test.go TestErrors).
Precision: float items round the ratio and zero to the target type first, then multiply.

| Item | Units | Range | Failure | Precision | Fresh check | Example |
|---|---|---|---|---|---|---|
| Product, Quotient, Power, Root | exact SI map | i128 factor, dimension exponents | NoValue, InvalidInput, DimensionMismatch | exact | freshUnits | ExampleProduct |
| FactorValue[T] | factor*pi^pi | normal finite T | NoValue | one rounding to T | freshUnits | none |
| NewConversion, ConvertExact | ratio, pi, zero | i128 | DimensionMismatch, NoValue | exact | freshUnits, boundary test | none |
| Convert[T], ConvertText[T] | source to target value | finite T | InvalidInput, DimensionMismatch, NoValue | ratio and zero rounded to T | freshUnits, both types | ExampleConvert |
| FindUnit, FindPrefix, SymbolOf | table symbol | table symbols, prefix 10^n | UnknownUnit, PrefixNotAllowed | exact | TestFreshExactRecords | none |
| ParseUnit | text grammar | exponent up to 99 | Syntax, UnknownUnit, AffineInCompound | exact | freshUnits (km/min) | ExampleParseUnit |
| FormatBase | dimension to text | caller buffer | InvalidInput on short buffer | not applicable | TestFreshExactRecords | none |
| Arguments, FindArgument, CheckArgument | stated SI map | signature table | InvalidInput, DimensionMismatch | exact | TestFreshExactRecords | none |
| Rational, Dimension, Unit, Conversion, Kind, Role, Prefix, UnitDef, Argument | field records | signed i128 | NoValue, InvalidInput | exact | TestUnitSignedBoundaryRecords | Example_errors |

Gaps left open: items with example `none` have no compiling example of their own. The final Wine step of the gate
still needs a writable runtime area, as recorded above.

## ctypes recheck (F1)

Per-item evidence for the public ctypes items. Each item is exercised by the Rust test named in D5.11 (the checker runs product, quotient, power, root, factor_value, conversion, convert, convert_exact, format_base, symbol_of, find_unit, find_prefix, parse_unit, convert_text, arguments, find_argument and check_argument, each also as _f32).

| Item | Documentation | Example evidence |
|---|---|---|
| 17 operations and _f32 forms | each has a generated docstring "Call the C <name> operation (<parameters>)" and a signature | one call per operation with a checked result |
| Rational, Conversion, Unit, Prefix, Argument records | frozen dataclasses built from the C field list | fields read back in the checks above |
| UnitsGlueError, ErrorKind and ten error classes | class docstring "C error kind N: Name" | raised and inspected in the ten-kind loop |
| LibraryNotFoundError | module docstring in _native.py | raised in a child process with a missing path |
| arguments, find_argument, check_argument | affine argument units are refused by the C layer by design (InvalidInput), so the checker uses the first linear run | row count and name compared with the core table |

Limits: the test adds no tolerance beyond 1e-12 (f64) and 1e-6 (f32) relative; D6.1, D6.2, D6.4 and D6.5 for the ctypes names are covered by the table above, where an item has a docstring and an executed call. Go and C documentation checklists remain open.

## Recheck 2 (R3)

- `cargo test --offline --test sverif`: 35 passed, 0 failed, 0 ignored. No ignored test existed, so no `#[ignore]` was removed.
- mpmath imports with `python3 -I`; SKIPPED D1.13 and D6.3 still lack the pinned external inventories (no network), SKIPPED D7.7: the gate again stops at the Wine harness (all earlier steps pass, GATE GREEN not printed).
- No finding changed state in this row: no new proof was added. F1 stays open (grade B) with the rows D3.3, D3.6, D3.7, D3.9, D3.10, D5.2, D5.3, D5.4, D5.8, D5.13, D6.1, D6.2, D6.4-D6.6, D7.3 still `no`. No defect shown.
- followups.md now has three R3 rows. Only tests/sverif.rs (the key prefix check), report.md and followups.md changed.

## Fix R3-2: fresh per-export checks of the C library

- New test `r3_2_fresh_c_exports_against_oracle_and_core` (`tests/sverif.rs`) builds the C library into the test's private target folder, compiles a C driver with `cc`, and runs it on every fresh O point of `tests/sverif/generated/fresh_points.tsv` and on the fresh `find_argument`/`check_argument` signature rows.
- Exports reached: all 34 functions with a unit, value, text or signature argument (17 operations, f64 and f32). Each output line (return kind, unit record with split-i128 limbs, conversion and rational limbs, value bits, texts) equals the line built from the core in the same test (D5.2, D5.13 C part).
- D5.2: the C `convert`/`convert_text` bits of each fresh O point meet the oracle digits within the row bound (f64 rows wide, f32 rows narrow).
- D5.4: before each call the driver fills the output with 0xA5 and the detail with 0x5A. On success the detail is all zero; on error the output is unchanged, `detail.code` equals the return code and `field`/`reason` are 0 ended.
- D5.3: the kinds reached are those the fresh points produce (OK, InvalidInput, UnknownUnit and others), each equal to the core kind; the full 1..10 matrix (NULL_POINTER, PANIC, UNKNOWN_ERROR) is not added here.
- Go (D5.8, D5.13 Go part): `r3_2_fresh_go_against_oracle_and_core` runs the 17 functions on the same fresh inputs, with `float64` and `float32` where generic, and compares each line with the core. Signed 128 bit values at and near the limits pass through `RationalFromInt` and `ConvertExact` with the same result or error as the core.
- wasm and Python ctypes (D5.13): `r3_2_fresh_wasm_against_oracle_and_core` and `r3_2_fresh_python_ctypes_against_oracle_and_core` run the 17 operations in f64 and f32 and compare the exact records with the core.
- All four drivers also take the inputs of every fresh exact row. Convert and factor_value results meet the oracle digits within the row bound. The other operations equal the core, and `fresh_text_and_signature_exact_o_and_x` compares the core with the oracle rows. Product, quotient, power, root, conversion and convert_exact have no oracle row: their reference is the core.
- Not covered: the compiled pyo3 module (it needs a maturin build), and the C kinds NULL_POINTER, PANIC and UNKNOWN_ERROR (D5.3). The row states stay as in Recheck 2 until a recheck grades them. No defect shown.
- The tests need `cc`, `go`, `node`, `python3` and the `wasm32-unknown-unknown` target.

## R3-3 documentation and tolerance closure (D6.1-D6.6, D7.3, D7.7)

### C public-item example map (D6.5 C part)

Each name declared in capi/include/ricemath_unitsglue.h maps to a file that calls it and compiles in the gate.
`tests/sverif.rs` `r3_3_c_and_go_items_map_to_example_or_gap` reads the header, docs/go.md and each named file. It fails on a missing item, a false example or a false exercise file.
Units, ranges, failures and precision of these items are in the binding text audit and the core checklist above (D6.1, D6.2, D6.4).

| C item | Compiling example or gap |
|---|---|
| rm_unitsglue_arguments | capi/examples/example.c |
| rm_unitsglue_arguments_f32 | capi/examples/example.c |
| rm_unitsglue_check_argument | capi/examples/example.c |
| rm_unitsglue_check_argument_f32 | capi/examples/example.c |
| rm_unitsglue_conversion | capi/examples/example.c |
| rm_unitsglue_conversion_f32 | capi/examples/example.c |
| rm_unitsglue_convert | capi/examples/example.c |
| rm_unitsglue_convert_exact | capi/examples/example.c |
| rm_unitsglue_convert_exact_f32 | capi/examples/example.c |
| rm_unitsglue_convert_f32 | capi/examples/example.c |
| rm_unitsglue_convert_text | capi/examples/example.c |
| rm_unitsglue_convert_text_f32 | capi/examples/example.c |
| rm_unitsglue_convert_table | capi/examples/example.c |
| rm_unitsglue_convert_table_f32 | capi/examples/example.c |
| rm_unitsglue_convert_ratio | capi/examples/example.c |
| rm_unitsglue_convert_i64 | capi/examples/example.c |
| rm_unitsglue_convert_text_ratio | capi/examples/example.c |
| rm_unitsglue_convert_text_i64 | capi/examples/example.c |
| rm_unitsglue_error_kind | capi/examples/example.c |
| rm_unitsglue_error_kind_name | capi/examples/example.c |
| rm_unitsglue_factor_value | capi/examples/example.c |
| rm_unitsglue_factor_value_f32 | capi/examples/example.c |
| rm_unitsglue_find_argument | capi/examples/example.c |
| rm_unitsglue_find_argument_f32 | capi/examples/example.c |
| rm_unitsglue_find_prefix | capi/examples/example.c |
| rm_unitsglue_find_prefix_f32 | capi/examples/example.c |
| rm_unitsglue_find_unit | capi/examples/example.c |
| rm_unitsglue_find_unit_f32 | capi/examples/example.c |
| rm_unitsglue_format_base | capi/examples/example.c |
| rm_unitsglue_format_base_f32 | capi/examples/example.c |
| rm_unitsglue_parse_unit | capi/examples/example.c |
| rm_unitsglue_parse_unit_f32 | capi/examples/example.c |
| rm_unitsglue_power | capi/examples/example.c |
| rm_unitsglue_power_f32 | capi/examples/example.c |
| rm_unitsglue_product | capi/examples/example.c |
| rm_unitsglue_product_f32 | capi/examples/example.c |
| rm_unitsglue_quotient | capi/examples/example.c |
| rm_unitsglue_quotient_f32 | capi/examples/example.c |
| rm_unitsglue_root | capi/examples/example.c |
| rm_unitsglue_root_f32 | capi/examples/example.c |
| rm_unitsglue_symbol_of | capi/examples/example.c |
| rm_unitsglue_symbol_of_f32 | capi/examples/example.c |
| rm_unitsglue_bulk_find | capi/examples/example.c |
| rm_unitsglue_bulk_shape | capi/examples/example.c |
| rm_unitsglue_call_batch | capi/examples/example.c |
| rm_unitsglue_call_batch_stats | capi/examples/example.c |
| rm_unitsglue_stats_merge | capi/examples/example.c |
| rm_unitsglue_summary_count | capi/examples/example.c |
| rm_unitsglue_summary_failed | capi/examples/example.c |
| rm_unitsglue_summary_init | capi/examples/example.c |
| rm_unitsglue_summary_max | capi/examples/example.c |
| rm_unitsglue_summary_mean | capi/examples/example.c |
| rm_unitsglue_summary_merge | capi/examples/example.c |
| rm_unitsglue_summary_min | capi/examples/example.c |
| rm_unitsglue_summary_std_dev | capi/examples/example.c |
| rm_unitsglue_version | capi/examples/example.c |

### Go public-item example map (D6.5 Go part)

| Go item | Compiling example or gap |
|---|---|
| Product | go/example_test.go |
| Quotient | go/example_test.go |
| Power | go/example_test.go |
| Root | go/example_test.go |
| FactorValue | go/example_test.go |
| NewConversion | go/example_test.go |
| Convert | go/example_test.go |
| ConvertExact | go/example_test.go |
| FindUnit | go/example_test.go |
| FindPrefix | go/example_test.go |
| FormatBase | go/example_test.go |
| SymbolOf | go/example_test.go |
| ParseUnit | go/example_test.go |
| ConvertText | go/example_test.go |
| Arguments | go/example_test.go |
| FindArgument | go/example_test.go |
| CheckArgument | go/example_test.go |

### D7.3 row tolerance check

`tests/sverif.rs` `r3_3_fixture_row_tolerance_matches_spec_bound` reads every float row of tests/fixtures/values.tsv
and values_f32.tsv. It requires k = 0.5 (2 when the unit has pi) for factor_value and k = 4 (8 when the conversion
has pi) for convert, converter, convert_slice and convert_text, taken from the fixture header rule, and k = `-`
only on error rows. It requires that tests/fixtures/exact.tsv has no k column, so exact rows use text equality.
The shared checker tests/common/mod.rs float_checks uses the row k with B = k*(eps*scale+tiny) and adds
abs(x-o) only for route X. Binding bounds: Go fresh checks use 4 eps plus the smallest normal (go/replay_test.go),
ctypes 1e-12 (f64) and 1e-6 (f32) relative (ctypes recheck above), wasm k = 0.5/2/4/8 as above; the C and wasm
replays compare bits. These binding bounds are read from the named tests; the Rust test checks the fixture rows only.

### R3-3 gate and SKIPPED retry

- `cargo test --offline --locked -j 2 --test sverif`: 37 passed, 0 failed, 0 ignored.
- The gate with run-local TMPDIR and XDG_CACHE_HOME exits 0 and prints GATE GREEN; the Wine step starts in this run
  (XLL replay 2186 rows, 0 differences). tools/gate.sh was not changed. D7.7 is yes.
- D1.13 and D6.3 retried: the pinned external inventories and signature spec repositories are still not supplied
  (no network), so both stay SKIPPED.

## Recheck 3

Date: 2026-12-08. Base: 8d048d5df40537c93fba54ab6d878ba944b16c78.

- `cargo test --offline --test sverif`: 46 passed, 0 failed, 0 ignored. No `#[ignore]` existed.
- `cargo build --offline --release -p ricemath-units-glue-capi`, then
  `cargo test --offline -p ricemath-units-glue-capi`: 47 tests pass, 0 fail. Without the release build the ctypes
  checker fails because the library is not there.
- `python3 -I -c 'import mpmath'` imports 1.3.0. `python3 -I tools/sverif/fresh_points.py` stops with
  "fresh oracle requires pinned mpmath/numpy/scipy versions". The pinned fallback interpreter was not permitted in
  this session, so the oracle points were NOT regenerated. The evidence uses the committed
  tests/sverif/generated/fresh_points.tsv, which is unchanged.
- D6.1, D6.2, D6.4, D6.5, D6.6: no change since R3-3 (that row was limited to tests). Read again: `Prefix` in
  src/table.rs states no table validation; docs/c-api.md names the exact rational fields and the pi exponent but has no text on the staged rounding; PLAN.md still defers
  "a Python package ... a C ABI and other languages", says "no code exists" and "No CI workflow file" although
  .github/workflows/ci.yml exists. The example gaps are the C and Go maps above.
- D1.13 and D6.3: the external inventories and signature spec inputs are still not supplied. SKIPPED.
- The contract test in tests/sverif.rs now requires the `SVERIF-FIX-R4-` key prefix.
- `bash tools/gate.sh` exits 0 and its last line is GATE GREEN.

Follow-on check on base 867bf6721d300588e2ebec1ee0ce8bc60736a067 (it adds a macOS runner change to the gate,
the workflows and the wheel document; no source of the library or of a binding changed):

- `cargo test --offline --locked -j 2 --test sverif`: 46 passed, 0 failed, 0 ignored, 11.31 s.
- The oracle points were not regenerated: the session did not permit the pinned fallback interpreter, and the
  system interpreter is refused by the version check of tools/sverif/fresh_points.py.
- No statement changed state. The grade stays B.
- Second follow-on run, same base: `cargo test --offline --test sverif`: 46 passed, 0 failed, 0 ignored.
  `bash tools/gate.sh` (default temporary and cache folders) ends with GATE GREEN. The pinned fallback
  interpreter was again not permitted, so the oracle points stay as committed.

SVERIF: B 2026-12-08 867bf6721d300588e2ebec1ee0ce8bc60736a067


## Open-finding repair dispositions

Historical repair author statements, independently reassessed in recheck 5 below.

This section records repairs, not a new grade. Earlier dated sections remain historical evidence.
`docs/sverif/followups.md` gives the disposition of every currently open or skipped statement.

- D6.1 repaired: docs/perl.md, docs/matlab.md, docs/excel.md and docs/excel-xll.md
  now have an operation-by-operation units checklist, including dimensionless metadata and
  the measured temperature conversion. Signature item docs now state SI/IP unit semantics.
- D6.2 repaired: Prefix construction is explicitly not table-validated; Float::from_mantissa
  documents staged f64-to-target rounding above its exact-integer range, including double
  rounding for f32. `repaired_range_and_precision_documentation` checks both descriptions.
- D6.4 repaired: docs/c-api.md states exact Rational operations, staged rational/pi rounding,
  source-unit zero and caller-type arithmetic, distinguishing the cached double scale.
- D6.5 repaired: the C example calls all header exports, including both precision forms and
  column/statistics helpers; silent calls preserve the documented printed output. The Go
  example file gives each of the seventeen scalar operations an executable Example.
  Rustdoc examples cover the missing core types, enums and variants, constants, Float items,
  table re-exports and pi tables. f32 examples now accompany factor_value and convert_text.
  Fraction is the current shared exact type; the old Rational alias is deprecated.
- D6.6 cannot be closed by editing PLAN: the owner's standing rule prohibits changing an
  accepted plan. The proposed correction table above remains the precise list of obsolete
  historical sentences. None waives a D5 binding check.
- D1.13 cannot be closed here: the pinned upstream inventories/spec inputs are absent from
  this offline checkout. The retained extraction metadata is not the missing source text.
- D6.3 external-source confirmation cannot be closed here: original pinned signature inputs
  are absent. Historical direct-read provenance is not independent confirmation. No citation
  locator or read state has been invented or changed by this repair.

No numerical implementation changed; no test was ignored or unignored, and no fixture changed.
The next independent check determines statement results. Full-gate execution belongs to the
factory; this session runs focused tests only.

Focused repair validation: 51 SVERIF tests, 45 guide/example tests and 96 Rust doctests
passed with zero ignored tests. Go tests/vet, strict C99 example build/run, clang-tidy,
cppcheck, strict Rust Clippy, page validation, bibliography, fixture hashes, specs,
public-function documentation, basics and lint-baseline checks passed. The new example-map
assertion failed on the pre-repair gap entries and passes after the examples were added.
The factory must verify the full gate on this head; no GATE GREEN is claimed for this run.

## Findings (recheck 5)

Grade B is the lowest grade of the open findings and source limits. No numerical defect
was demonstrated. Source limits retain B rather than receiving an unsupported A.
D7.7 is pending factory validation, separate from the scientific/documentation grade.
Closed findings below were checked by commands and source inspection, not by accepting
the earlier repair dispositions. No implementation or accepted plan was changed.

| Finding | Grade | State | Statements | Evidence |
|---|---|---|---|---|
| F1a | B | CLOSED | D6.1 | repaired_binding_item_checklists; read the four operation-by-operation binding checklists and signature SI/IP summaries. |
| F1b | B | CLOSED | D6.2 | repaired_range_and_precision_documentation; Prefix construction and large-mantissa rounding policies explicitly state their limits. |
| F1c | B | CLOSED | D6.4 | repaired_range_and_precision_documentation; C guide distinguishes exact Rational fields from staged caller-type pi rounding and cached double. |
| F1d | B | CLOSED | D6.5 | repaired_core_item_examples, repaired_c_and_go_examples_have_no_gaps, r3_3_c_and_go_items_map_to_example_or_gap; Rust doctests, Go Examples and strict C99 static/shared examples executed. |
| F1e | B | OPEN | D6.6 | PLAN retains obsolete sentences at lines 197-209; proposed corrections above remain applicable. Standing rule prohibits changing an accepted task plan. Present D5 surfaces remain required. |
| L1 | B | LIMIT | D1.13 | Only extracted signature metadata is present; pinned upstream public inventories and original specs are absent. Permitted upstream sources cannot be retrieved offline. No completeness claim is made. |
| L2 | B | LIMIT | D6.3 | The original pinned signature inputs needed to confirm the historical direct-read claim are absent. Independent confirmation requires those permitted inputs; prohibited unit-library sources or paid standards would not substitute for them. |

## Independent recheck 5 evidence

Assigned base: 18efdfab54704e87a3c3e2317a3fc762fe4790eb. Inspected checkout head:
d076d620536ced96efe6ccd3323aed12f6271076. The assigned base is retained in the
footer as required by this task; the focused checks execute on this checkout with
the verification document/test changes. Earlier gate successes are not reused as
current-head gate evidence.

- System isolated Python imports mpmath 1.3.0; the fresh oracle rejects its versions.
  The permitted pinned interpreter imports mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1.
  `<oracle-python> -I tools/sverif/fresh_points.py --out target/sverif-recheck-points.tsv`
  exits 0. No protected reference output was overwritten and no package source was read.
- The grade/footer regression `final_recheck_grade_matches_open_findings` failed before
  the report update because no current findings section existed. It checks the final
  footer against every OPEN/LIMIT grade, date and assigned base after the update.
- `recheck_report_and_followup_contract` now reads the current final footer instead of
  the historical grade before the repair section. `repaired_followups_cover_every_open_statement`
  requires a follow-up for each current no/SKIPPED statement rather than retaining closed work.
- Full `tools/gate.sh` was not run: the session expressly delegates it to factory merge
  tests. D7.7 is SKIPPED for this head until exit 0 and final line GATE GREEN are observed.

### Focused command results for this recheck

- `nice -n 10 cargo test --offline --locked -j 2 --test sverif --test doc_examples`:
  52 SVERIF tests passed in 20.59 s and 45 guide/example tests passed in 0.03 s;
  zero failed and zero ignored. The suite includes all repaired_* assertions,
  fresh C/Go/wasm/ctypes comparisons and the final grade/footer contract.
- `nice -n 10 cargo test --offline --locked -j 2 --doc`: 96 passed,
  zero failed and zero ignored; all doctests executed in 0.96 s.
- `nice -n 10 go test ./...` in go/: passed, including executable Examples.
- `nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-units-glue-capi`:
  passed. Both C examples compiled with `cc -std=c99 -Wall -Wextra -Werror -pedantic`
  and the include/link options of the gate's static/shared example step. Both exited 0;
  all six output lines exactly match the expected output block in docs/c-api.md.
- Pinned fresh generation reproduced all 47 noncomment rows of
  tests/sverif/generated/fresh_points.tsv exactly. Calling the independent generator's
  `units_rs()` without writing its return checked 58 O/S definitions, both type roundings
  and pi powers. `x_convert` with both scalar and text modes agreed with O within B
  for all 16 fresh conversion rows. No generated reference file was modified.
- `python3 -I tools/check_fixtures.py`: 10 files match MANIFEST.
  `python3 -I tools/bibliography.py --check`: 50 public functions, ok.
  `python3 -I tools/check_pages.py`: pages correct. `cargo fmt --all --check`: passed.
- The first guide-test run had one failure because the generated bibliography page was
  absent. Running the declared `python3 -I tools/bibliography.py --write` prerequisite
  generated it; the complete focused rerun above passed. No hand edit was made to that page.
- The required `mw-test tests/sverif.rs tests/doc_examples.rs` attempt failed before
  collecting Rust tests because it passed unsupported `--collect-only` to cargo.
  The native focused cargo command above supplied the actual test evidence.

- `nice -n 10 cargo clippy --offline --locked -j 2 --lib --test sverif -- -D warnings`:
  passed after using assert_ne! for nonempty evidence. `python3 -I tools/lint/check_lints.py`:
  lint standard v1 ok; no exception added.

SVERIF: B 2026-12-31 18efdfab54704e87a3c3e2317a3fc762fe4790eb
