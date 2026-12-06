# Expansion after release 0.1: scoped candidates

Status: plan only. No code is written by this row. Crate: `ricemath-units-glue` (catalog shelf row MEAS-2).
Sources read: PLAN.md ("Later, not in 0.1"), spec/, the `pub use` lines of src/lib.rs, PROVENANCE.md.
No upstream source was read and nothing was downloaded; every unit definition is as commonly known
(SI Brochure, NIST SP 811) and needs a citation read before it is stated as checked.
SKIPPED: download of upstream sources (not needed; the units libraries of PROVENANCE.md are "not read").

Oracle routes as in spec/: O = exact oracle (Fraction, mpmath), X = independent package (scipy.constants),
P = property test. Size = rows of size m for the Rust function with spec, oracle and fixtures; each
done-bar binding (C, wasm, Go, ctypes, pyo3) adds work. Licences: the sources named here are BSD-3-Clause or
MIT OR Apache-2.0 and are not read; the unit definitions are facts, not code.

## Candidates

| # | Kind | Name and sketch | Why a user wants it (source) | Source and licence | Oracle | Size | Needs |
|---|---|---|---|---|---|---|---|
| 1 | Convenience | `convert_many_to(values: &[T], from: &Unit, to: &str) -> Result<Vec<T>, Error>` | Convert a column of data to a unit given as text (frequent use) | own; none | O, P | 1 row; +5 bindings | none |
| 2 | Convenience | `convert_back(value: T, from: &Unit, to: &Unit) -> Result<T, Error>` | Find the source value for a known target value (inverse form; frequent use) | own; none | O, P | 1 row; +5 bindings | none |
| 3 | Convenience | `best_prefix(value: T, u: &Unit) -> Result<(T, String), Error>` | Show 0.0000032 m as 3.2 um (frequent use in display) | own; none | O, P | 1 to 2 rows | rule for ties and for prefixes of kg |
| 4 | Convenience | `convert_text_batch(values: &[T], from: &str, to: &str)` | Same as 1 when both units are text | own; none | O, P | 1 row | merge with 1 |
| 5 | Convenience | `convert_exact_text(value: Rational, from: &str, to: &str) -> Rational` | Exact conversion from text for tests and tables | own; none | O | 1 row | none |
| 6 | Sibling | More units: yard, nautical mile, knot, short ton, kgf, inH2O, ftH2O, thermochemical calorie, eV, therm. Reason in PLAN.md: kept the table small for 0.1. Still holds only for the water heads (conventions differ) | Common in US, marine and pressure work (NIST SP 811) | NIST SP 811 (public domain, not read); scipy.constants BSD-3-Clause for route X | O, X | 2 rows (one per 5 units) | citation read; choice of the water-head convention |
| 7 | Sibling | `parse_unit` accepts decimal factors, `1e3*m`. Reason in PLAN.md: the grammar was kept exact and small. Still holds, but a decimal reads exactly as a rational, so it can go | Users write `1e3*m` and `0.001*s` (frequent use) | own grammar | O | 1 to 2 rows | owner decision on `0.1*m` (exact decimal) |
| 8 | Sibling | Rational exponents of dimensions (`Dimension` with fractions, `m^(1/2)`). Reason in PLAN.md: i32 exponents were enough. Still holds for 0.1 users; needed for noise densities (V/Hz^0.5) | Spectral densities (textbook topic) | own | O, P | 2 rows (changes `Dimension` type) | owner decision: breaking change of the public type |
| 9 | Sibling | `uom` feature: generated `uom` wrappers from the function specs (D-U1). Reason: the feature lives outside the 0.1 core. Still holds | Typed units for Rust users (MEAS-2 scope text) | uom, MIT OR Apache-2.0, not read | P | 3 rows | a generator in tools/oracle; lint checker for generated code |
| 10 | Sibling | Python pint adapter (D-U1). Reason as 9 | pint users get the exact factors (MEAS-2 scope text) | pint, BSD-3-Clause, not read | P | 2 rows | Python package gate; a rule for no Python tests (this repository has none) |
| 11 | Sibling | Spec units of more crates (D-U8) | Check that the argument units of other ricemath crates are valid units | own spec files | P | 1 row | owner list of the crates |
| 12 | Adjacent | `temperature_difference` conversion (K, degC and degF as deltas; no offset) | Users confuse a difference with a point (frequent use) | SI Brochure, not read | O | 1 row | owner choice: new Kind or a flag |
| 13 | Adjacent | Dimension names: `dimension_name(&Dimension) -> Option<&str>` ("pressure", "energy") | Show a quantity kind in a UI (frequent use) | own | P | 1 row | table of names; names are not unique (torque and energy) |
| 14 | Adjacent | Logarithmic units: dB, Np, dBm (a log conversion, not a linear map) | Acoustics and radio (textbook topic) | ISO 80000-3, not read | O, P | 2 rows | new Kind; owner check that it is in the scope; maybe a crate of its own |
| 15 | Adjacent | Currency and time of day | Not a unit table: out of scope | none | none | none | none; listed to record the decision |
| 16 | Adjacent | Gas amount units (mol, standard cubic metre, SCFM) with stated reference state | HVAC and gas flow (frequent use) | own; reference state to be cited | O | 2 rows | owner: crate ricemath-psychro or ht-hx should own it |
| 17 | Adjacent | Data units (bit, byte, KiB vs kB) | Software users (frequent use) | IEC 80000-13, not read | O | 1 row | licence check of the standard text; owner scope check |
| 18 | Adjacent | Angle units (turn, arcminute, arcsecond, gradian) with the pi power of `Unit` | Geometry and astronomy (textbook topic) | SI Brochure, not read | O, X | 1 row | check that the pi power covers them |
| 19 | Adjacent | Uncertainty carry: convert a value with its standard uncertainty | Lab data (textbook topic) | GUM (JCGM 100), not read | O, P | 2 rows | owner: crate for statistics should own it |
| 20 | Adjacent | Unit-aware dimensional check for a formula string | Catch a wrong formula before a run | own | P | 3 rows | parser for expressions; likely another crate |

## Draft specs

Drafts are in docs/sverif/proposed/ (`status: proposed`): convert_many_to.yaml (1), convert_inverse.yaml (2),
format_with_prefix.yaml (3), extra_units.yaml (6), decimal_factor_text.yaml (7).

## Ranked list (best use for size first)

1. convert_many_to.yaml: one row, no new tool. Decide first: the error for a failing item (whole call or per item).
2. convert_inverse.yaml: one row. Decide: the name (`convert_back`) and the offset rule.
3. extra_units.yaml: two rows, the table only. Decide: the water-head convention and the calorie name.
4. decimal_factor_text.yaml: one to two rows. Decide: whether `0.1*m` as an exact decimal is allowed.
5. format_with_prefix.yaml: one to two rows. Decide: the rule at the decade edges and for kg.

Candidates 8 to 20 have no draft: each needs an owner decision first (a type change, a new Kind, or
another crate that owns the topic).
