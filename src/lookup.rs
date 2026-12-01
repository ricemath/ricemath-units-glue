//! The lookup of one unit symbol in the unit table, with the SI prefixes.
//!
//! Status: planned. Row `UNIT-LOOKUP` writes this module and its test file `tests/lookup.rs`,
//! and sets `status: implemented` in `spec/lookup.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the rules, the
//! citations and the routes):
//!
//! ```text
//! pub fn find_unit(symbol: &str) -> Result<Unit, Error>
//! pub fn find_prefix(symbol: &str) -> Result<&'static Prefix, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/lookup.yaml` | `find_unit`, `find_prefix` | `exact.tsv find_unit`, `find_prefix` |
//!
//! `find_unit`, the lookup rule (design point G5 of `PLAN.md`), in this order:
//!
//! ```text
//! 1. A row of crate::UNITS has exactly this symbol (case-sensitive): return its unit (the
//!    affine units degC and degF too).
//! 2. Else try the prefix "da" first, then each prefix of one character of crate::PREFIXES
//!    ("µ", U+00B5, is one character, two bytes): when the symbol starts with the prefix,
//!    the rest is not empty and the rest is exactly the symbol of a row of crate::UNITS:
//!    a. the row has prefixable = false: Error::PrefixNotAllowed { position: 0 };
//!    b. else the unit of the row with the factor times 10^exponent of the prefix (exact,
//!       Rational::checked_mul and checked_powi; NoValue when it leaves i128), the same
//!       dimension and power of pi, offset 0, built with Unit::new.
//!    When the rest is not a table symbol, go on with the next prefix.
//! 3. Else Error::UnknownUnit { position: 0 } (also for the empty symbol).
//! ```
//!
//! Exact symbols win: `min` is the minute, `cd` the candela, `Pa` the pascal, `mmHg` the
//! millimetre of mercury; `kg` is in the table and takes no prefix (`mkg` is
//! `PrefixNotAllowed`); the prefixes of mass go on `g` (`mg`, `Mg`). The position is 0: the
//! parser (`src/parse.rs`) adds the offset of the symbol in its text.
//!
//! `find_prefix`: the row of `crate::PREFIXES` with exactly this symbol; else
//! `Error::UnknownUnit { position: 0 }`.
