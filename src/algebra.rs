//! The unit algebra: products, quotients, integer powers and roots of units, the factor of a
//! unit as `f32` or `f64`, and the exact conversion map between two units.
//!
//! Status: implemented (seed). Spec: `spec/algebra.yaml`. The model for every function row:
//! the input checks come first, in the order of the signature; the exact parts are computed in
//! [`Fraction`] and checked [`Dimension`] arithmetic; a float result has one rounding where
//! the spec says so.
//!
//! Rules (design point G4 of `PLAN.md`): an affine unit (`degC`, `degF`) cannot enter a
//! product, a quotient, a power or a root (`InvalidInput` with the name of the argument);
//! `|pi| <= 4` for a unit (`NoValue` beyond); the factor of a unit fits in `i128` (`NoValue`
//! beyond).

use crate::dimension::Dimension;
use crate::error::{Error, invalid, too_large};
use crate::float::Float;
use crate::rational::{self, Fraction};
use crate::unit::{self, Conversion, Unit};

/// Refuses an affine operand with the name `name`.
fn linear(u: &Unit, name: &'static str) -> Result<(), Error> {
    if u.is_affine() {
        Err(invalid(
            name,
            "an affine unit (degC, degF) cannot enter a product, quotient, power or root",
        ))
    } else {
        Ok(())
    }
}

/// The linear unit of the parts, with the `f64` factor of [`factor_value`].
fn make(dimension: Dimension, factor: Fraction, pi: i32) -> Result<Unit, Error> {
    Unit::new(dimension, factor, pi)
}

/// The product unit `a * b`: the exponents add, the factors multiply, the powers of pi add.
///
/// # Usage
///
/// Use to combine two linear units, such as force and length. Use [`quotient`] for division.
/// Both inputs are units, not measured values; use `delta_degC` or `delta_degF` for
/// temperature differences. Resulting exponents must fit `i32`, the reduced factor
/// must fit `i128`, and the power of pi must remain in `-4..=4`.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`a`, then `b`) for an affine unit; [`Error::NoValue`] when an
/// exponent leaves `i32`, the factor leaves `i128` or `|pi| > 4`.
///
/// # Examples
///
/// ```
/// use ricemath_units_glue::{product, find_unit, Dimension};
/// let force = find_unit("N").unwrap();
/// let length = find_unit("m").unwrap();
/// let energy = product(&force, &length).unwrap();
/// assert_eq!(energy.dimension(), Dimension::ENERGY);
/// ```
///
/// # How it fits
/// Get the two units from [`find_unit`](crate::find_unit) or [`parse_unit`](crate::parse_unit). Divide with [`quotient`]. The method is [dimensional analysis](https://en.wikipedia.org/wiki/Dimensional_analysis): the exponents of the dimensions add.
///
/// # See also
///
/// [`quotient`] divides units; [`power`] repeats a unit factor.
/// # References
///
/// - Method: `docs/methods/algebra.md#product`.
pub fn product(a: &Unit, b: &Unit) -> Result<Unit, Error> {
    linear(a, "a")?;
    linear(b, "b")?;
    let d = a.dimension().mul(b.dimension())?;
    let f = rational::mul(a.factor(), b.factor())?;
    let pi = a.pi().checked_add(b.pi()).ok_or_else(too_large)?;
    make(d, f, pi)
}

/// The quotient unit `a / b`.
///
/// # Usage
///
/// Use to form a rate or ratio of linear units; use [`product`] to multiply them.
/// Inputs describe units, not measured values. Absolute `degC` and `degF` are
/// refused; use their `delta_` units for differences. Resulting exponents must fit
/// `i32`, the reduced factor must fit `i128`, and the power of pi must be in `-4..=4`.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`a`, then `b`) for an affine unit; [`Error::NoValue`] when an
/// exponent leaves `i32`, the reduced factor leaves `i128`, or `|pi| > 4`.
///
/// # Examples
///
/// ```
/// use ricemath_units_glue::{quotient, find_unit};
/// let speed = quotient(&find_unit("m").unwrap(), &find_unit("s").unwrap()).unwrap();
/// assert_eq!(speed, ricemath_units_glue::parse_unit("m/s").unwrap());
/// ```
///
/// # How it fits
/// Get the units from [`find_unit`](crate::find_unit) or [`parse_unit`](crate::parse_unit). Multiply with [`product`]. The exponents of the dimensions subtract, as in [dimensional analysis](https://en.wikipedia.org/wiki/Dimensional_analysis).
///
/// # See also
///
/// [`product`] multiplies units; [`power`] can form a reciprocal unit.
/// # References
///
/// - Method: `docs/methods/algebra.md#quotient`.
pub fn quotient(a: &Unit, b: &Unit) -> Result<Unit, Error> {
    linear(a, "a")?;
    linear(b, "b")?;
    let d = a.dimension().div(b.dimension())?;
    let f = rational::div(a.factor(), b.factor())?;
    let pi = a.pi().checked_sub(b.pi()).ok_or_else(too_large)?;
    make(d, f, pi)
}

/// Gives the unit that you get when you multiply a unit by itself `k` times, for example the square foot. Use it for areas, volumes and reciprocals.
///
/// The power unit `u^k` for any `i32` exponent (`u^0` is [`Unit::ONE`]).
///
/// # Usage
///
/// Use to raise a linear unit to an integer power; use [`root`] for an exact root.
/// `k` accepts every `i32`, including negative powers for reciprocals and zero for
/// [`Unit::ONE`]. The resulting exponents must fit `i32`, the reduced factor must
/// fit `i128`, and the power of pi must be in `-4..=4`. Even `k = 0` refuses
/// affine units: use temperature difference units instead of `degC` or `degF`.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`u`) for an affine unit; [`Error::NoValue`] when a resulting
/// exponent leaves `i32`, the reduced factor leaves `i128`, or `|pi| > 4`.
///
/// # Examples
///
/// ```
/// use ricemath_units_glue::{power, find_unit};
/// let area = power(&find_unit("ft").unwrap(), 2).unwrap();
/// assert_eq!(area, ricemath_units_glue::parse_unit("ft^2").unwrap());
/// ```
///
/// # How it fits
/// Undo it with [`root`]. Join two different units with [`product`]. The text `ft^2` in [`parse_unit`](crate::parse_unit) gives the same unit.
///
/// # See also
///
/// [`root`] takes exact roots; [`product`] combines distinct units.
/// # References
///
/// - Method: `docs/methods/algebra.md#power`.
pub fn power(u: &Unit, k: i32) -> Result<Unit, Error> {
    linear(u, "u")?;
    let d = u.dimension().powi(k)?;
    let f = rational::powi(u.factor(), k)?;
    let pi = u.pi().checked_mul(k).ok_or_else(too_large)?;
    make(d, f, pi)
}

/// The integer `n`-th root of `x` when it is exact (binary search), else `None`.
fn exact_root(x: u128, n: u32) -> Option<u128> {
    if n == 1 {
        return Some(x);
    }
    let bits = u128::BITS - x.leading_zeros();
    let (mut lo, mut hi) = (0_u128, 1_u128 << (bits / n + 1).min(127));
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        match mid.checked_pow(n) {
            Some(p) if p < x => lo = mid + 1,
            _ => hi = mid,
        }
    }
    (lo.checked_pow(n) == Some(x)).then_some(lo)
}

/// Gives the unit whose `n`-th power is the unit that you give, for example metre from square metre. Use it to go back after [`power`].
///
/// The root unit `u^(1/n)` (`n >= 1`): `(m^2)^(1/2)` is `m`, `(ft^2)^(1/2)` is `ft`.
///
/// # Usage
///
/// Use to recover a linear unit from an exact integer power; use [`power`] for
/// integer exponents. `n` is a dimensionless integer in `1..=i32::MAX`. Dimension
/// exponents and the power of pi must divide by `n`, and both parts of the factor
/// must have exact integer roots. A fractional dimension or an approximate factor
/// is refused (for example, the cube root of `gal`); affine units are also refused.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`u`) for an affine unit; (`n`) when `n < 1`; (`u`) when an
/// exponent or the power of pi is not a multiple of `n`, or the numerator or the denominator
/// of the factor is not an exact `n`-th power.
///
/// # Examples
///
/// ```
/// use ricemath_units_glue::{root, power, find_unit};
/// let foot = find_unit("ft").unwrap();
/// let area = power(&foot, 2).unwrap();
/// assert_eq!(root(&area, 2).unwrap(), foot);
/// ```
///
/// # How it fits
/// Call it after [`power`] to go back. Divide two different units with [`quotient`]. The method is the exact integer root of the factor and the division of each exponent, as in [dimensional analysis](https://en.wikipedia.org/wiki/Dimensional_analysis).
///
/// # See also
///
/// [`power`] forms integer powers; [`quotient`] divides distinct units.
/// # References
///
/// - Method: `docs/methods/algebra.md#root`.
pub fn root(u: &Unit, n: i32) -> Result<Unit, Error> {
    linear(u, "u")?;
    let k = u32::try_from(n)
        .ok()
        .filter(|&k| k >= 1)
        .ok_or_else(|| invalid("n", "must be 1 or greater"))?;
    let not_exact = || invalid("u", "the root of the unit is not exact");
    let d = u.dimension().pow_ratio(1, n).map_err(|_| not_exact())?;
    if u.pi() % n != 0 {
        return Err(not_exact());
    }
    let f = u.factor();
    let num = exact_root(f.numer().unsigned_abs(), k).ok_or_else(not_exact)?;
    let den = exact_root(f.denom().unsigned_abs(), k).ok_or_else(not_exact)?;
    let num = i128::try_from(num).map_err(|_| too_large())?;
    let den = i128::try_from(den).map_err(|_| too_large())?;
    make(d, rational::new(num, den)?, u.pi() / n)
}

/// Gives the number that changes a unit to its SI unit, for example 0.0254 for the inch. Use it to show the scale of a unit.
///
/// The factor of `u` as a value of `T`: the rational part rounded to nearest (one rounding,
/// [`Fraction::to_float`]); when `pi` is not 0, times `pi^pi` rounded to nearest, rounded.
///
/// # Usage
///
/// Use to evaluate the scale from `u` to coherent SI as `f32` or `f64`; use
/// [`crate::convert()`] to convert a measured value, including temperature offsets.
/// The factor must be normal and finite in the chosen type and `|pi| <= 4`.
/// Prefer `f64` when a scale is below the smallest normal `f32` (about `1.18e-38`).
/// This returns only the scale: it does not apply an affine unit's offset.
///
/// # Errors
///
/// [`Error::NoValue`] when an intermediate or final factor is not a finite normal
/// value of `T` (for `f32`: below about `1.18e-38`) or `|pi| > 4`.
///
/// # Examples
///
/// ```
/// use ricemath_units_glue::{factor_value, find_unit};
/// let inch = find_unit("in").unwrap();
/// let scale: f64 = factor_value(&inch).unwrap();
/// assert_eq!(scale, 0.0254);
/// ```
///
/// # How it fits
/// Use [`conversion`] for the exact rule between two units and [`crate::convert()`] for a measured value. The number is a rounded [rational number](https://en.wikipedia.org/wiki/Rational_number).
///
///
/// ```
/// use ricemath_units_glue::*;
/// assert_eq!(factor_value::<f32>(&ricemath_units_glue::Unit::ONE)?, 1.0_f32);
/// # Ok::<(), Error>(())
/// ```
/// # See also
///
/// [`conversion`] returns an exact map between units; [`Unit::value`] returns the stored `f64` scale.
/// # References
///
/// - Method: `docs/methods/algebra.md#factor_value`.
/// - Gap: the rounding of the float value has no source that was read.
pub fn factor_value<T: Float>(u: &Unit) -> Result<T, Error> {
    unit::factor_value(u.factor(), u.pi())
}

/// Gives the exact rule (ratio and zero point) that changes one unit to another. Use it to look at a conversion before you apply it.
///
/// The exact map from `from` to `to`: `v_to = (v_from - zero) * ratio * pi^pi` with
/// `ratio = f_from / f_to`, `pi = pi_from - pi_to` and
/// `zero = offset_to * f_to / f_from - offset_from` (the value in `from` that is 0 in `to`).
///
/// # Usage
///
/// Use to inspect an exact conversion between units of the same dimension; use
/// [`crate::convert()`] to apply it to a measured value. Both linear and affine
/// units are accepted. The ratio and zero point must fit [`Fraction`]; the pi
/// power difference is in `-8..=8`. Do not treat `ratio` alone as the map for
/// absolute temperatures: subtract `zero` first. An affine map with differing
/// pi powers has no rational zero point and is refused.
///
/// # Errors
///
/// [`Error::DimensionMismatch`] when the dimensions differ; [`Error::NoValue`] when a part
/// leaves `i128`, or when the powers of pi differ and one unit is affine (then the zero point
/// is not rational).
///
/// # Examples
///
/// ```
/// use ricemath_units_glue::{conversion, find_unit, Fraction};
/// let map = conversion(&find_unit("degF").unwrap(), &find_unit("degC").unwrap()).unwrap();
/// assert_eq!(map.ratio(), Fraction::new(5, 9).unwrap());
/// assert_eq!(map.zero(), Fraction::from_int(32));
/// ```
///
/// # How it fits
/// [`crate::convert()`], [`crate::convert_exact`] and [`crate::converter`] start from this rule. [`crate::check_argument`] calls it. The rule is the [conversion of units](https://en.wikipedia.org/wiki/Conversion_of_units).
///
/// # See also
///
/// [`crate::convert()`] applies a map to a float; [`crate::convert_exact`] converts a rational value;
/// [`factor_value`] evaluates only one unit's scale.
/// # References
///
/// - Method: `docs/methods/algebra.md#conversion`.
/// - thompson2008 (Thompson, A., 2008): constants, locator Sec. 4.2.1.1 (T0 = 273.15 K, printed pp. 5-6); Appendix B.8, printed p. 48 (degree Celsius, degree Fahrenheit, degree Rankine entries); read directly.
/// - Note: read in NIST SP 811: the zero points (273.15 K, 459.67 degF) and the degF and degR factors (5/9) agree with the code, no difference found; the other factors of the unit table were not compared with the document in this run
pub fn conversion(from: &Unit, to: &Unit) -> Result<Conversion, Error> {
    if from.dimension() != to.dimension() {
        return Err(Error::DimensionMismatch {
            from: from.dimension(),
            to: to.dimension(),
        });
    }
    let ratio = rational::div(from.factor(), to.factor())?;
    let pi = from.pi().checked_sub(to.pi()).ok_or_else(too_large)?;
    if pi != 0 && (from.is_affine() || to.is_affine()) {
        return Err(Error::NoValue {
            reason: "the zero point of the conversion is not rational",
        });
    }
    let zero = rational::mul(to.offset(), to.factor())?;
    let zero = rational::div(zero, from.factor())?;
    let zero = rational::sub(zero, from.offset())?;
    Ok(Conversion::new(ratio, pi, zero))
}

#[cfg(test)]
mod tests {
    use super::exact_root;

    #[test]
    fn exact_roots() {
        assert_eq!(exact_root(0, 2), Some(0));
        assert_eq!(exact_root(1, 5), Some(1));
        assert_eq!(exact_root(1_000_000, 3), Some(100));
        assert_eq!(exact_root(999_999, 3), None);
        let big = 10_u128.pow(38);
        assert_eq!(exact_root(big, 2), Some(10_u128.pow(19)));
        assert_eq!(exact_root(big, 19), Some(100));
        assert_eq!(exact_root(u128::MAX, 1), Some(u128::MAX));
        assert_eq!(exact_root(u128::MAX, 2), None);
    }
}
