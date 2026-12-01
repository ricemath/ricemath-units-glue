//! The unit algebra: products, quotients, integer powers and roots of units, the factor of a
//! unit as `f32` or `f64`, and the exact conversion map between two units.
//!
//! Status: implemented (seed). Spec: `spec/algebra.yaml`. The model for every function row:
//! the input checks come first, in the order of the signature; the exact parts are computed in
//! [`Rational`] and checked [`Dimension`] arithmetic; a float result has one rounding where
//! the spec says so.
//!
//! Rules (design point G4 of `PLAN.md`): an affine unit (`degC`, `degF`) cannot enter a
//! product, a quotient, a power or a root (`InvalidInput` with the name of the argument);
//! `|pi| <= 4` for a unit (`NoValue` beyond); the factor of a unit fits in `i128` (`NoValue`
//! beyond).

use crate::dimension::Dimension;
use crate::error::{Error, invalid, too_large};
use crate::float::Float;
use crate::rational::Rational;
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
fn make(dimension: Dimension, factor: Rational, pi: i32) -> Result<Unit, Error> {
    Unit::new(dimension, factor, pi)
}

/// The product unit `a * b`: the exponents add, the factors multiply, the powers of pi add.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`a`, then `b`) for an affine unit; [`Error::NoValue`] when an
/// exponent leaves `i32`, the factor leaves `i128` or `|pi| > 4`.
///
/// # Examples
///
/// ```
/// use ricemath_units_glue::algebra::{power, product};
/// use ricemath_units_glue::{Dimension, UNITS};
/// let unit = |s: &str| UNITS.iter().find(|d| d.symbol == s).map(|d| d.unit);
/// let (lbf, inch) = (unit("lbf").unwrap(), unit("in").unwrap());
/// let psi = product(&lbf, &power(&inch, -2).unwrap()).unwrap();
/// assert_eq!(psi.dimension(), Dimension::PRESSURE);
/// assert_eq!(Some(psi), unit("psi"));
/// ```
pub fn product(a: &Unit, b: &Unit) -> Result<Unit, Error> {
    linear(a, "a")?;
    linear(b, "b")?;
    let d = a.dimension().mul(b.dimension())?;
    let f = a.factor().checked_mul(b.factor())?;
    let pi = a.pi().checked_add(b.pi()).ok_or_else(too_large)?;
    make(d, f, pi)
}

/// The quotient unit `a / b`.
///
/// # Errors
///
/// As [`product`].
pub fn quotient(a: &Unit, b: &Unit) -> Result<Unit, Error> {
    linear(a, "a")?;
    linear(b, "b")?;
    let d = a.dimension().div(b.dimension())?;
    let f = a.factor().checked_div(b.factor())?;
    let pi = a.pi().checked_sub(b.pi()).ok_or_else(too_large)?;
    make(d, f, pi)
}

/// The power unit `u^k` for any `i32` exponent (`u^0` is [`Unit::ONE`]).
///
/// # Errors
///
/// [`Error::InvalidInput`] (`u`) for an affine unit; [`Error::NoValue`] as [`product`].
pub fn power(u: &Unit, k: i32) -> Result<Unit, Error> {
    linear(u, "u")?;
    let d = u.dimension().powi(k)?;
    let f = u.factor().checked_powi(k)?;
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

/// The root unit `u^(1/n)` (`n >= 1`): `(m^2)^(1/2)` is `m`, `(ft^2)^(1/2)` is `ft`.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`u`) for an affine unit; (`n`) when `n < 1`; (`u`) when an
/// exponent or the power of pi is not a multiple of `n`, or the numerator or the denominator
/// of the factor is not an exact `n`-th power.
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
    make(d, Rational::new(num, den)?, u.pi() / n)
}

/// The factor of `u` as a value of `T`: the rational part rounded to nearest (one rounding,
/// [`Rational::to_float`]); when `pi` is not 0, times `pi^pi` rounded to nearest, rounded.
///
/// # Errors
///
/// [`Error::NoValue`] when the factor is not a normal value of `T` (for `f32`: below
/// `1.18e-38`) or `|pi| > 4`.
pub fn factor_value<T: Float>(u: &Unit) -> Result<T, Error> {
    unit::factor_value(u.factor(), u.pi())
}

/// The exact map from `from` to `to`: `v_to = (v_from - zero) * ratio * pi^pi` with
/// `ratio = f_from / f_to`, `pi = pi_from - pi_to` and
/// `zero = offset_to * f_to / f_from - offset_from` (the value in `from` that is 0 in `to`).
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
/// use ricemath_units_glue::algebra::conversion;
/// use ricemath_units_glue::{Rational, UNITS};
/// let unit = |s: &str| UNITS.iter().find(|d| d.symbol == s).map(|d| d.unit).unwrap();
/// let c = conversion(&unit("degF"), &unit("degC")).unwrap();
/// assert_eq!(c.ratio(), Rational::new(5, 9).unwrap()); // (F - 32) * 5/9
/// assert_eq!(c.zero(), Rational::new(32, 1).unwrap());
/// ```
pub fn conversion(from: &Unit, to: &Unit) -> Result<Conversion, Error> {
    if from.dimension() != to.dimension() {
        return Err(Error::DimensionMismatch {
            from: from.dimension(),
            to: to.dimension(),
        });
    }
    let ratio = from.factor().checked_div(to.factor())?;
    let pi = from.pi().checked_sub(to.pi()).ok_or_else(too_large)?;
    if pi != 0 && (from.is_affine() || to.is_affine()) {
        return Err(Error::NoValue {
            reason: "the zero point of the conversion is not rational",
        });
    }
    let zero = to
        .offset()
        .checked_mul(to.factor())?
        .checked_div(from.factor())?
        .checked_sub(from.offset())?;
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
