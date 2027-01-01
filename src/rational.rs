//! The exact fraction of this crate: the shared [`Fraction`] of the number crate `ricemath-core`
//! (design point G4 of `PLAN.md`).
//!
//! A fraction from this crate is a `num_core::Fraction` with no conversion, so it goes directly into
//! the other exact libraries. It is always reduced and has an `i128` numerator and denominator.
//! Inside this crate the numerator `i128::MIN` is refused, as before: the helpers below keep the
//! rules and the errors of this library (`Error::InvalidInput`, `Error::NoValue`) where the core
//! type gives `None`. The old name [`Rational`] is a deprecated alias of [`Fraction`].

use crate::error::{Error, invalid, too_large};

///
/// # Examples
///
/// ```
/// use ricemath_units_glue::Fraction;
/// let half = Fraction::new(1, 2).unwrap();
/// assert_eq!(half.numer(), 1);
/// assert_eq!(half.denom(), 2);
/// assert_eq!(half.to_float::<f32>(), Some(0.5));
/// ```
pub use num_core::Fraction;

/// The old name of [`Fraction`], kept so that a type name in user code still builds.
///
/// The Rust API changed in release 0.2.0: the constructors and the checked operations of the shared
/// type give `Option` and not `Result`, and `Display` writes `p` for an integer.
#[deprecated(
    since = "0.2.0",
    note = "use `Fraction`, the shared type of ricemath-core"
)]
pub type Rational = Fraction;

/// The numerator `i128::MIN` is not used by this library.
pub(crate) fn refuse_min(f: Fraction) -> Result<Fraction, Error> {
    if f.numer() == i128::MIN {
        Err(too_large())
    } else {
        Ok(f)
    }
}

fn lift(f: Option<Fraction>) -> Result<Fraction, Error> {
    refuse_min(f.ok_or_else(too_large)?)
}

/// The fraction `num / den`, reduced, with the rules of this library.
///
/// # Usage
///
/// Use it at the edge of a function that takes numbers from a caller: it refuses the numerator `i128::MIN`, which the shared [`Fraction`] accepts.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `den` is 0; [`Error::NoValue`] when the reduced numerator is `i128::MIN`.
///
/// # Examples
///
///     use ricemath_units_glue::rational;
///     assert_eq!(rational::new(6, -4).map(|f| (f.numer(), f.denom())), Ok((-3, 2)));
///     assert!(rational::new(1, 0).is_err());
///     assert!(rational::new(i128::MIN, 1).is_err());
///
/// # See also
///
/// [`from_int`], [`Fraction::new`].
/// # References
///
/// - Method: `docs/methods/rational.md#rationalnew`.
pub fn new(num: i128, den: i128) -> Result<Fraction, Error> {
    if den == 0 {
        return Err(invalid("den", "must not be 0"));
    }
    lift(Fraction::new(num, den))
}

/// The integer `n` as a fraction.
///
/// # Usage
///
/// Use it for a whole number from a caller.
///
/// # Errors
///
/// [`Error::NoValue`] when `n` is `i128::MIN`.
///
/// # Examples
///
///     use ricemath_units_glue::rational;
///     assert_eq!(rational::from_int(-7).map(|f| f.numer()), Ok(-7));
///     assert!(rational::from_int(i128::MIN).is_err());
///
/// # See also
///
/// [`new`], [`Fraction::from_int`].
/// # References
///
/// - Method: `docs/methods/rational.md#rationalfrom_int`.
pub fn from_int(n: i128) -> Result<Fraction, Error> {
    new(n, 1)
}

/// The product `a * b`.
///
/// # Usage
///
/// The result is exact and reduced.
///
/// # Errors
///
/// [`Error::NoValue`] when the reduced result does not fit.
///
/// # Examples
///
///     use ricemath_units_glue::rational;
///     let half = rational::new(1, 2)?;
///     assert_eq!(rational::mul(half, half), rational::new(1, 4));
///     # Ok::<(), ricemath_units_glue::Error>(())
///
/// # See also
///
/// [`div`], [`Fraction::checked_mul`].
/// # References
///
/// - Method: `docs/methods/rational.md#rationalmul`.
pub fn mul(a: Fraction, b: Fraction) -> Result<Fraction, Error> {
    lift(a.checked_mul(b))
}

/// The reciprocal `1 / a`.
///
/// # Usage
///
/// The result is exact and reduced.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `a` is 0.
///
/// # Examples
///
///     use ricemath_units_glue::rational;
///     let two_thirds = rational::new(2, 3)?;
///     assert_eq!(rational::recip(two_thirds), rational::new(3, 2));
///     # Ok::<(), ricemath_units_glue::Error>(())
///
/// # See also
///
/// [`div`], [`Fraction::recip`].
/// # References
///
/// - Method: `docs/methods/rational.md#rationalrecip`.
pub fn recip(a: Fraction) -> Result<Fraction, Error> {
    if a.is_zero() {
        return Err(invalid("divisor", "must not be 0"));
    }
    lift(a.recip())
}

/// The quotient `a / b`.
///
/// # Usage
///
/// The result is exact and reduced.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `b` is 0; [`Error::NoValue`] when the reduced result does not fit.
///
/// # Examples
///
///     use ricemath_units_glue::rational;
///     let (a, b) = (rational::new(1, 2)?, rational::new(1, 4)?);
///     assert_eq!(rational::div(a, b), rational::new(2, 1));
///     # Ok::<(), ricemath_units_glue::Error>(())
///
/// # See also
///
/// [`mul`], [`recip`].
/// # References
///
/// - Method: `docs/methods/rational.md#rationaldiv`.
pub fn div(a: Fraction, b: Fraction) -> Result<Fraction, Error> {
    mul(a, recip(b)?)
}

const fn gcd(a: u128, b: u128) -> u128 {
    let (mut a, mut b) = (a, b);
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

/// The difference `a - b`.
///
/// # Usage
///
/// Each step is computed in `i128`; the first overflow ends the call.
///
/// # Errors
///
/// [`Error::NoValue`] when a step does not fit in `i128`.
///
/// # Examples
///
///     use ricemath_units_glue::rational;
///     let (a, b) = (rational::new(1, 2)?, rational::new(1, 3)?);
///     assert_eq!(rational::sub(a, b), rational::new(1, 6));
///     # Ok::<(), ricemath_units_glue::Error>(())
///
/// # See also
///
/// [`mul`], [`Fraction::checked_sub`].
/// # References
///
/// - Method: `docs/methods/rational.md#rationalsub`.
pub fn sub(a: Fraction, b: Fraction) -> Result<Fraction, Error> {
    let g = i128::try_from(gcd(a.denom().unsigned_abs(), b.denom().unsigned_abs()))
        .map_err(|_| too_large())?;
    let (bg, dg) = (a.denom() / g, b.denom() / g);
    let left = a.numer().checked_mul(dg).ok_or_else(too_large)?;
    let right = b.numer().checked_mul(bg).ok_or_else(too_large)?;
    let num = left.checked_sub(right).ok_or_else(too_large)?;
    let den = bg.checked_mul(b.denom()).ok_or_else(too_large)?;
    new(num, den)
}

/// The power `a^k`.
///
/// # Usage
///
/// `k` may be negative; `a^0` is 1.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `a` is 0 and `k < 0`; [`Error::NoValue`] when the result does not fit.
///
/// # Examples
///
///     use ricemath_units_glue::rational;
///     let two_thirds = rational::new(2, 3)?;
///     assert_eq!(rational::powi(two_thirds, 2), rational::new(4, 9));
///     # Ok::<(), ricemath_units_glue::Error>(())
///
/// # See also
///
/// [`mul`], [`Fraction::checked_powi`].
/// # References
///
/// - Method: `docs/methods/rational.md#rationalpowi`.
pub fn powi(a: Fraction, k: i32) -> Result<Fraction, Error> {
    if k < 0 && a.is_zero() {
        return Err(invalid("divisor", "must not be 0"));
    }
    lift(a.checked_powi(k))
}

#[cfg(test)]
mod tests {

    use super::{Fraction, div, from_int, mul, new, powi, recip, sub};
    use crate::Error;

    fn r(n: i128, d: i128) -> Fraction {
        new(n, d).unwrap_or(Fraction::ZERO)
    }

    #[test]
    fn reduced_form() {
        assert_eq!((r(6, -4).numer(), r(6, -4).denom()), (-3, 2));
        assert_eq!(r(0, -5), Fraction::ZERO);
        assert!(Fraction::ZERO.is_zero() && !Fraction::ONE.is_zero());
        assert!(r(1, 3).is_positive() && !r(-1, 3).is_positive());
        assert_eq!(from_int(-7), Ok(r(-14, 2)));
        assert!(matches!(
            new(1, 0),
            Err(Error::InvalidInput { name: "den", .. })
        ));
        assert!(matches!(new(i128::MIN, 1), Err(Error::NoValue { .. })));
        assert_eq!(r(i128::MIN, i128::MIN), Fraction::ONE);
        assert_eq!(r(i128::MAX, -i128::MAX), r(-1, 1));
    }

    #[test]
    fn arithmetic() {
        let (a, b) = (r(1, 2), r(-2, 3));
        assert_eq!(mul(a, b), Ok(r(-1, 3)));
        assert_eq!(div(a, b), Ok(r(-3, 4)));
        assert_eq!(sub(a, b), Ok(r(7, 6)));
        assert_eq!(recip(b), Ok(r(-3, 2)));
        assert!(recip(Fraction::ZERO).is_err());
        assert!(div(a, Fraction::ZERO).is_err());
        assert_eq!(mul(a, Fraction::ZERO), Ok(Fraction::ZERO));
        let big = r(i128::MAX, 1);
        assert!(matches!(mul(big, r(2, 1)), Err(Error::NoValue { .. })));
        assert_eq!(mul(big, r(1, i128::MAX)), Ok(Fraction::ONE));
        assert!(sub(big, r(-1, 1)).is_err());
    }

    #[test]
    fn powers() {
        assert_eq!(powi(r(2, 3), 3), Ok(r(8, 27)));
        assert_eq!(powi(r(2, 3), -2), Ok(r(9, 4)));
        assert_eq!(powi(r(-2, 1), 3), Ok(r(-8, 1)));
        assert_eq!(powi(r(5, 7), 0), Ok(Fraction::ONE));
        assert_eq!(powi(Fraction::ONE, i32::MIN), Ok(Fraction::ONE));
        assert_eq!(powi(r(2, 1), 126), Ok(r(1 << 126, 1)));
        assert!(powi(r(2, 1), 127).is_err());
        assert!(powi(Fraction::ZERO, -1).is_err());
        assert_eq!(powi(r(10, 1), 38).map(Fraction::numer), Ok(10_i128.pow(38)));
    }

    #[test]
    fn rounding_to_float() {
        assert_eq!(r(1, 10).to_float::<f64>(), Some(0.1));
        assert_eq!(r(1, 10).to_float::<f32>(), Some(0.1_f32));
        assert_eq!(r(-127, 5000).to_float::<f64>(), Some(-0.0254));
        assert_eq!(Fraction::ZERO.to_float::<f32>(), Some(0.0));
        let t = r((1 << 53) + 1, 1).to_float::<f64>();
        assert_eq!(t, Some(9_007_199_254_740_992.0));
        let t = r((1 << 53) + 3, 1).to_float::<f64>();
        assert_eq!(t, Some(9_007_199_254_740_996.0));
        assert_eq!(
            r(i128::MAX, 1).to_float::<f64>(),
            Some(1.701_411_834_604_692_3e38)
        );
        assert_eq!(r(i128::MAX, 1).to_float::<f32>(), Some(1.701_411_8e38));
        assert!(r(1, i128::MAX).to_float::<f64>().is_some());
        assert!(r(1, i128::MAX).to_float::<f32>().is_none());
    }
}
