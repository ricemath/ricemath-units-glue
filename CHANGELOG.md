# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1).
- Shared API: the sealed `Float` trait (f32, f64, libm `ldexp`, tables of `pi^k`), `Error` (one
  `#[non_exhaustive]` enum with byte positions), `Rational` (`i128`, exact, checked, rounding to a float
  with one rounding), `Dimension` (7 SI base exponents, `const fn` arithmetic), `Unit`, `Conversion` and
  the row types of the tables.
- Generated tables: `UNITS` (58 rows), `PREFIXES` (25 rows), the powers of pi, and `ARGUMENTS` (314 rows
  from the specs of ricemath-psychro).
- `algebra`: `product`, `quotient`, `power`, `root`, `factor_value`, `conversion`; replay of every
  fixture row and property tests.
- Stub modules and specs for the other 13 functions; fixtures for all 19 functions from a `Fraction`
  oracle with an independent second route and `scipy.constants`; fixture and spec checks in the gate.
