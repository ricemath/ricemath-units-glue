# SVERIF recheck 1: code against docs/sverif/dod.md
Date: 2026-12-06. Recheck base: 6182817b0f7a75077d4528f649ae137e7f80a014.
Original audit base: 36a8f685b582a3b2dbeb5c71343737ba823aa1e3.

## Recheck evidence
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

## Findings
- F1 (grade B, OPEN, narrowed): the original missing-package blocker is CLOSED by the pinned O/S/X runs above.
  Full-table properties and several API/error checks are CLOSED with the tests named in the table.
  Remaining `no` rows identify proof gaps or obsolete documentation, not demonstrated numerical failures.
  D1.13 and the external signature citation part of D6.3 remain SKIPPED for unavailable source inputs.
  Full fresh per-function/per-binding checks and the remaining boundary/documentation matrices are still required.
  No grade C/D/F behavior defect was demonstrated, so there is no ignored failing regression test.
- Grade remains B: passing fixture replays alone do not close missing fresh or exhaustive checks.
  The follow-up file groups the remaining F1 work into six rows.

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
| D1.13 | SKIPPED | Pinned external public-name inventories and signature input spec repositories are not supplied; no network permitted. No complete upstream inventory claimed. |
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
| D3.3 | no | F1 proof gap: existing O/X fixtures and batch construction_errors_precede_apply_validation pass; independently constructed normal-boundary neighbor sweep absent. |
| D3.4 | yes | r2_boundary_matrix_both_types: MAX/-MAX metres to feet give the same NoValue on scalar/apply/slice/text, both types; slice bits unchanged at every position. |
| D3.5 | yes | r2_boundary_matrix_both_types: degF->K and degC->K zero points (both signs of zero) agree bitwise across scalar/apply/slice/text, both types. |
| D3.6 | no | F1 proof gap: retained algebra/parser cases pass; specified operand-name matrix for both binary operands, quotient and root is incomplete. |
| D3.7 | no | F1 proof gap: NoValue fixture replays pass; fresh independent Fraction proofs for each i128 boundary are not retained as Rust assertions. |
| D3.8 | yes | src/dimension.rs checked_exponents and rational_powers test both endpoints, exact endpoint results, nonintegral powers and zero denominator; gate passes. |
| D3.9 | no | F1 proof gap (narrowed): r2_algebra_obstructions_have_error_fields checks the power factor overflow (NoValue); the dimension exponent boundary and conversion pi +/-8 matrix remain. |
| D3.10 | no | F1 proof gap (narrowed): r2_algebra_obstructions_have_error_fields isolates a factor obstruction (ft, n=2) and a dimension obstruction (m, n=2); the pi obstruction remains. |
| D3.11 | no | F1 proof gap: parse_unit_replays passes; fresh dimensionless +/-99/100 and depth 8/9 position cases including leading zeros are not asserted. |
| D3.12 | no | F1 proof gap: 41 parser error fixture rows pass; no fresh malformed case per documented syntax rule. |
| D3.13 | no | F1 proof gap: lookup/parser fixture rows and prefix_rules_and_empty_symbol pass; full named adverse-symbol matrix is not retained as fresh tests. |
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
| D5.2 | no | F1 proof gap: C replay covers all 17 operations in both precisions against core bits; fresh independent O/X binding cases absent; affine construction skips and batch nonexports are explicit. |
| D5.3 | no | F1 proof gap: capi replay checks core codes and parameter mappings; smoke tests check helpers. Complete 1..10 mapping/adverse-call matrix not established. |
| D5.4 | no | F1 proof gap: capi sentinel/null-detail/thread tests pass; per-export read establishing output/detail write ordering and no stored state remains incomplete. |
| D5.5 | yes | wasm wrapper loads ABI args/call/call_f32/result/error/function/status/version exports; replay exercises both dispatch paths and metadata; gate builds and checks types. |
| D5.6 | no | F1 proof gap: wasm replay covers raw dispatch for 17 functions, both types; only convertText/factorValue/formatBase named adapters are compared; fresh O/X named-method checks absent. |
| D5.7 | no | F1 proof gap: STATUS declares 0..10 and BAD_CALL=100; native/Node tests cover core dispatch; full transport status and retained-field matrix absent. |
| D5.8 | no | F1 proof gap: Go module replay tests cover all 17 named functions, both generic types where applicable; fresh independent O/X cases absent. |
| D5.9 | yes | Go dimension/rational/unit/table test files compile and exercise typed methods, both rational float types, checked i128 bounds and Kind/Role strings. |
| D5.10 | yes | go/unitsglue_test.go TestErrors exercises all seven typed errors, errors.Is/errors.As and retained fields; module adverse-call fixture tests pass. |
| D5.11 | no | F1 proof gap: Python replay TABLE covers all 17 ordinary/_f32 functions; test_exports checks inventory; fresh independent O/X cases absent. |
| D5.12 | no | F1 proof gap: _errors.py maps all ten classes and inheritance; test_error_details covers selected native details only; full class/field/library-missing matrix remains. |
| D5.13 | no | F1 proof gap: C split-i128, wasm bigint, Python limbs and Go big.Int preserve fixture exact records; signed-limit cross-language record/role matrix incomplete. |
| D5.14 | yes | Present surfaces: C, wasm, Go, ctypes; pyo3/SIMD absent and excluded. Batch APIs absent from these binding inventories are excluded, while core batch remains graded. |
| D6.1 | no | F1 proof gap: check_fn_docs passes all scoped core function sections; item-by-item units checklist including binding names incomplete. |
| D6.2 | no | F1 proof gap: core Errors/Usage sections and endpoint tests present; full type/constant/binding range/failure/not-applicable checklist incomplete. |
| D6.3 | SKIPPED | SI/NIST citations truthfully retain missing/none; signature spec claims direct read of external spec inputs unavailable here; that claim cannot be independently confirmed. |
| D6.4 | no | F1 proof gap: core factor/scalar/batch docs describe target-type staged rounding; complete public float-method and binding precision checklist incomplete. |
| D6.5 | no | F1 proof gap: 52 core doctests and tests/doc_examples.rs pass; each public binding item/type/constant is not mapped to a compiling example. |
| D6.6 | no | F1 documentation gap: PLAN Later still defers Python/C/languages and seed notes claim no CI despite present bindings/workflow; these obsolete statements do not waive D5 checks. |
| D7.1 | yes | check_fixtures reports 10 hashes match; formulas -> rustgen/gen_fixtures constructs definitions and O/S/X values without calling crate code; main owns writes. |
| D7.2 | yes | Pinned oracle imports and units_rs checks ran at 60 digits; Fraction O, independent route_s, libmp rounding S, scipy calls X; no crate calls in those routes. |
| D7.3 | no | tests/common float_checks uses row k*(eps*scale+tiny), X adds abs(x-o), exact_checks requires text equality; numeric k inventory is 0.5/2 for factors and 4/8 for conversion; C/wasm/ctypes bit comparisons add no tolerance. F1: complete Go/binding-specific assertion-to-bound inventory is still missing. |
| D7.4 | yes | All seven module O/X/P test files inspected; tests/fixtures.rs rejects perturbed float/exact/error/position results; format/signature X counts legitimately zero; X_NONE excludes mmHg. |
| D7.5 | yes | Ignored-test inventory empty; --ignored runs zero tests; C replay skips nonexported batch rows and affine inputs unconstructible by linear Unit constructor; unavailable source checks named here. |
| D7.6 | yes | 24 SVERIF tests finish in 0.02 s including four new tests; every D1-D7 statement has a result and evidence/proof gap below. |
| D7.7 | SKIPPED | Run-local gate exits 1 at final Wine harness: wineserver cannot create its server directory in the read-only system runtime area. Every preceding step passes; GATE GREEN is not printed. |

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
SVERIF: B 2026-12-06 6182817b0f7a75077d4528f649ae137e7f80a014
