//! The conversion of a value from one unit to another.
//!
//! Status: implemented. Row `SCALAR-CONVERT` writes this module and its test file
//! `tests/convert.rs`, and sets `status: implemented` in `spec/convert.yaml`. Nothing else is
//! in this file yet.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the rules, the
//! citations and the routes):
//!
//! ```text
//! pub fn convert<T: Float>(value: T, from: &Unit, to: &Unit) -> Result<T, Error>
//! pub fn convert_exact(value: Fraction, from: &Unit, to: &Unit) -> Result<Fraction, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/convert.yaml` | `convert`, `convert_exact` | `values.tsv convert` (and `values_f32.tsv`), `exact.tsv convert_exact` |
//!
//! `convert`, the method (design point G6 of `PLAN.md`), in this order:
//!
//! ```text
//! 1. value not finite: Error::InvalidInput { name: "value", .. }.
//! 2. c = crate::algebra::conversion(from, to)?  (DimensionMismatch, NoValue)
//! 3. r = T::from_fraction(c.ratio()); None: NoValue. When c.pi() != 0: r = r * T::pi_power(c.pi())
//!    (None: NoValue), and r must be finite and >= T::MIN_POSITIVE (else NoValue).
//! 4. z = T::from_fraction(c.zero()); None: NoValue (0 gives 0).
//! 5. y = (value - z) * r: two IEEE operations, in this order. y not finite: NoValue.
//! ```
//!
//! The stable form `(value - z) * r` gives exactly 0 at the zero point (`32 degF` is `0 degC`,
//! `273.15 K` is `0 degC` when `273.15` is the value of `T` nearest to the zero point of the
//! row). The form `value * r + c` does not. The bound of the fixtures is the condition bound
//! `k * (eps * |r| * (|value| + |zero|) + tiny)`, `k = 4` (`k = 8` when `pi != 0`).
//!
//! `convert_exact`: `(value - zero) * ratio` in `Fraction` (exact). Errors in this order:
//! `DimensionMismatch` and `NoValue` of `conversion`; `NoValue` when `c.pi() != 0` (the result
//! is not rational) or a step leaves `i128`.

use crate::algebra::conversion;
use crate::error::{invalid, not_finite};
use crate::{Error, Float, Fraction, Unit, rational};

/// Convert a finite value between units of the same dimension.
/// # Usage
///
/// Round the exact ratio and zero point to `T`, including the rounded power of pi
/// in the ratio when needed. Compute `(value - zero) * ratio` with separate IEEE
/// subtraction and multiplication, giving exact zero at the rounded zero point.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`value`) for NaN or infinity, checked first;
/// [`Error::DimensionMismatch`] for different dimensions; [`Error::NoValue`] if
/// the exact map overflows, the ratio or zero cannot be rounded to a normal value
/// (except zero), the power of pi is unavailable, the combined ratio is not
/// finite and normal, or the result is not finite. Subnormal results are accepted.
///
/// # Examples
///
/// ```
/// use ricemath_units_glue::convert::convert;
/// use ricemath_units_glue::UNITS;
/// let unit = |s: &str| UNITS.iter().find(|d| d.symbol == s).map(|d| d.unit).unwrap();
/// let zero = convert(32.0_f64, &unit("degF"), &unit("degC")).unwrap();
/// assert_eq!(zero.to_bits(), 0.0_f64.to_bits());
/// ```
/// # How it fits
/// Get the units from [`crate::find_unit`] or [`crate::parse_unit`]. For many values use [`crate::converter`] or [`crate::convert_slice`]. For unit text use [`crate::convert_text`]. The method is [conversion of units](https://en.wikipedia.org/wiki/Conversion_of_units).
///
/// # See also
/// [`convert_exact`].
/// # References
///
/// - Method: `docs/methods/convert.md#convert`.
/// - thompson2008 (Thompson, A., 2008): constants, locator Sec. 4.2.1.1 (T0 = 273.15 K, printed pp. 5-6); Appendix B.8, printed p. 48 (degree Celsius, degree Fahrenheit, degree Rankine entries); read directly.
pub fn convert<T: Float>(value: T, from: &Unit, to: &Unit) -> Result<T, Error> {
    if !value.is_finite() {
        return Err(invalid("value", "must be finite"));
    }
    let c = conversion(from, to)?;
    let mut r = T::from_fraction(c.ratio()).ok_or_else(not_finite)?;
    if c.pi() != 0 {
        r = r * T::pi_power(c.pi()).ok_or_else(not_finite)?;
        if !r.is_finite() || r < T::MIN_POSITIVE {
            return Err(not_finite());
        }
    }
    let z = T::from_fraction(c.zero()).ok_or_else(not_finite)?;
    let y = (value - z) * r;
    if !y.is_finite() {
        return Err(not_finite());
    }
    Ok(y)
}

/// Convert a rational value exactly between units of the same dimension.
/// # Usage
///
/// Compute `(value - zero) * ratio` with checked rational arithmetic. The exact
/// map must have no power of pi, even when the input would give a zero result.
///
/// # Errors
///
/// [`Error::DimensionMismatch`] for different dimensions, checked first;
/// [`Error::NoValue`] if the exact map overflows, its power of pi is nonzero,
/// or a subtraction or multiplication step leaves the `i128` range.
/// # Examples
///
///     use ricemath_units_glue::*; assert_eq!(convert_exact(Fraction::ONE, &Unit::ONE, &Unit::ONE).unwrap(), Fraction::ONE);
/// # How it fits
/// Use [`convert`] for an `f32` or `f64` result. The method uses [rational numbers](https://en.wikipedia.org/wiki/Rational_number), so nothing is rounded.
///
/// # See also
/// [`convert`].
/// # References
///
/// - Method: `docs/methods/convert.md#convert_exact`.
/// - thompson2008 (Thompson, A., 2008): constants, locator Sec. 4.2.1.1 (T0 = 273.15 K, printed pp. 5-6); Appendix B.8, printed p. 48 (degree Celsius, degree Fahrenheit, degree Rankine entries); read directly.
pub fn convert_exact(value: Fraction, from: &Unit, to: &Unit) -> Result<Fraction, Error> {
    let c = conversion(from, to)?;
    if c.pi() != 0 {
        return Err(Error::NoValue {
            reason: "the conversion contains a nonzero power of pi",
        });
    }
    let value = rational::refuse_min(value)?;
    rational::mul(rational::sub(value, c.zero())?, c.ratio())
}

#[rustfmt::skip]
#[path = "generated/convert.rs"]
mod forms;
pub use forms::*;
