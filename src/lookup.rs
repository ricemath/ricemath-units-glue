//! The lookup of one unit symbol in the unit table, with the SI prefixes.
//!
//! Status: implemented. Row `UNIT-LOOKUP` writes this module and its test file `tests/lookup.rs`,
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
//!       Fraction::checked_mul and checked_powi; NoValue when it leaves i128), the same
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

use crate::{Error, PREFIXES, Prefix, UNITS, Unit, rational};

/// Finds one case-sensitive unit symbol, matching the unit table before any prefix.
/// # Usage
///
/// Tries `da` before single-character SI prefixes (including both `µ` and `u`).
/// A prefixed symbol must name a table unit that permits prefixes. Its exact factor is
/// multiplied by the checked rational power `10^exponent`, retaining its dimension and
/// power of pi, with zero offset, through [`Unit::new`].
///
/// # Errors
///
/// [`Error::PrefixNotAllowed`] at position 0 when a prefix precedes a unit that refuses it;
/// [`Error::UnknownUnit`] at position 0 when no match exists, including an empty symbol;
/// [`Error::NoValue`] when the exact prefixed factor leaves `i128`.
///
/// # Examples
///
/// ```
/// use ricemath_units_glue::lookup::find_unit;
/// use ricemath_units_glue::{Dimension, Fraction};
/// let kilometre = find_unit("km").unwrap();
/// assert_eq!(kilometre.dimension(), Dimension::LENGTH);
/// assert_eq!(kilometre.factor(), Fraction::new(1000, 1).unwrap());
/// ```
/// # How it fits
/// [`crate::parse_unit`] calls it for each symbol. [`find_prefix`] looks up the prefix alone. The prefixes are the [SI prefixes](https://en.wikipedia.org/wiki/Metric_prefix).
///
/// # See also
/// [`crate::parse_unit`].
/// # References
///
/// - Method: `docs/methods/lookup.md#find_unit`.
/// - bipm2019 (Bureau International des Poids et Mesures, 2019): constants, locator missing; not read.
/// - thompson2008 (Thompson, A., 2008): constants, locator missing; not read.
/// - Gap: the unit and prefix table comes from the SI Brochure and NIST SP 811; no source text was read.
pub fn find_unit(symbol: &str) -> Result<Unit, Error> {
    if let Some(row) = UNITS.iter().find(|row| row.symbol == symbol) {
        return Ok(row.unit);
    }
    let prefixes = PREFIXES
        .iter()
        .filter(|p| p.symbol == "da")
        .chain(PREFIXES.iter().filter(|p| p.symbol.chars().count() == 1));
    for prefix in prefixes {
        let Some(rest) = symbol.strip_prefix(prefix.symbol).filter(|s| !s.is_empty()) else {
            continue;
        };
        let Some(row) = UNITS.iter().find(|row| row.symbol == rest) else {
            continue;
        };
        if !row.prefixable {
            return Err(Error::PrefixNotAllowed { position: 0 });
        }
        let scale = rational::powi(rational::new(10, 1)?, prefix.exponent)?;
        let factor = rational::mul(row.unit.factor(), scale)?;
        return Unit::new(row.unit.dimension(), factor, row.unit.pi());
    }
    Err(Error::UnknownUnit { position: 0 })
}

/// Finds the SI prefix table row with exactly this case-sensitive symbol.
/// # Usage
///
/// Compares the whole symbol against [`PREFIXES`], including `da`, `µ` and `u`;
/// an empty symbol or a symbol with additional text does not match.
///
/// # Errors
///
/// [`Error::UnknownUnit`] at position 0 when the symbol is absent from the prefix table.
/// # Examples
///
///     use ricemath_units_glue::*; assert_eq!(find_prefix("k").unwrap().exponent, 3);
/// # How it fits
/// [`find_unit`] uses the same table. The prefixes are the [SI prefixes](https://en.wikipedia.org/wiki/Metric_prefix).
///
/// # See also
/// [`find_unit`].
/// # References
///
/// - Method: `docs/methods/lookup.md#find_prefix`.
/// - bipm2019 (Bureau International des Poids et Mesures, 2019): constants, locator missing; not read.
/// - Gap: the prefix table comes from the SI Brochure; no source text was read.
pub fn find_prefix(symbol: &str) -> Result<&'static Prefix, Error> {
    PREFIXES
        .iter()
        .find(|prefix| prefix.symbol == symbol)
        .ok_or(Error::UnknownUnit { position: 0 })
}
