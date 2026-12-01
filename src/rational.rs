//! Exact rational numbers with `i128` numerator and denominator: the factors and the offsets of
//! the units (design point G4 of `PLAN.md`).
//!
//! A [`Rational`] is always reduced: the denominator is greater than 0, the greatest common
//! divisor of the numerator and the denominator is 1, and both have a magnitude of at most
//! `i128::MAX` (the numerator `i128::MIN` is not used). Each operation reduces before it
//! multiplies and gives [`Error::NoValue`] when the reduced result does not fit.
//! [`Rational::to_float`] rounds a value to the nearest `f32` or `f64` (ties to even) by exact
//! integer division: one rounding.

use core::fmt;

use crate::error::{Error, invalid, too_large};
use crate::float::Float;

/// An exact rational number `numer / denom`, always reduced, `denom > 0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rational {
    num: i128,
    den: i128,
}

/// The greatest common divisor of `a` and `b` (`a` when `b` is 0).
const fn gcd(a: u128, b: u128) -> u128 {
    let (mut a, mut b) = (a, b);
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

/// `i128::MAX` as `u128`.
const LIMIT: u128 = i128::MAX.unsigned_abs();

/// The reduced value of `sign * a / b` (`b > 0`), checked against the magnitude limit.
fn from_parts(negative: bool, a: u128, b: u128) -> Result<Rational, Error> {
    let g = gcd(a, b);
    let (a, b) = if g > 1 { (a / g, b / g) } else { (a, b) };
    if a > LIMIT || b > LIMIT {
        return Err(too_large());
    }
    let num = i128::try_from(a).map_err(|_| too_large())?;
    let den = i128::try_from(b).map_err(|_| too_large())?;
    Ok(Rational {
        num: if negative { -num } else { num },
        den,
    })
}

impl Rational {
    /// 0.
    pub const ZERO: Self = Self { num: 0, den: 1 };
    /// 1.
    pub const ONE: Self = Self { num: 1, den: 1 };

    /// The value `num / den` of the generated tables, which the generator writes reduced with
    /// `den > 0`.
    pub(crate) const fn raw(num: i128, den: i128) -> Self {
        Self { num, den }
    }

    /// The integer `n`.
    ///
    /// # Errors
    ///
    /// [`Error::NoValue`] for `i128::MIN`.
    pub fn from_int(n: i128) -> Result<Self, Error> {
        Self::new(n, 1)
    }

    /// The reduced value of `num / den`.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] (`den`) when `den` is 0; [`Error::NoValue`] when a reduced part
    /// has the magnitude `2^127` (only with `i128::MIN`).
    pub fn new(num: i128, den: i128) -> Result<Self, Error> {
        if den == 0 {
            return Err(invalid("den", "must not be 0"));
        }
        from_parts(
            (num < 0) != (den < 0) && num != 0,
            num.unsigned_abs(),
            den.unsigned_abs(),
        )
    }

    /// The numerator (its sign is the sign of the value).
    #[must_use]
    pub const fn numer(self) -> i128 {
        self.num
    }

    /// The denominator (greater than 0).
    #[must_use]
    pub const fn denom(self) -> i128 {
        self.den
    }

    /// True for 0.
    #[must_use]
    pub const fn is_zero(self) -> bool {
        self.num == 0
    }

    /// True for a value greater than 0.
    #[must_use]
    pub const fn is_positive(self) -> bool {
        self.num > 0
    }

    /// `self * other`, reduced crosswise before the products.
    ///
    /// # Errors
    ///
    /// [`Error::NoValue`] when the reduced product does not fit.
    pub fn checked_mul(self, other: Self) -> Result<Self, Error> {
        let (a, b) = (self.num.unsigned_abs(), self.den.unsigned_abs());
        let (c, d) = (other.num.unsigned_abs(), other.den.unsigned_abs());
        if a == 0 || c == 0 {
            return Ok(Self::ZERO);
        }
        let (g1, g2) = (gcd(a, d), gcd(c, b));
        let num = (a / g1).checked_mul(c / g2).ok_or_else(too_large)?;
        let den = (b / g2).checked_mul(d / g1).ok_or_else(too_large)?;
        from_parts((self.num < 0) != (other.num < 0), num, den)
    }

    /// `1 / self`.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] (`divisor`) when `self` is 0.
    pub fn recip(self) -> Result<Self, Error> {
        if self.num == 0 {
            return Err(invalid("divisor", "must not be 0"));
        }
        from_parts(
            self.num < 0,
            self.den.unsigned_abs(),
            self.num.unsigned_abs(),
        )
    }

    /// `self / other`.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] (`divisor`) when `other` is 0; [`Error::NoValue`] when the
    /// reduced quotient does not fit.
    pub fn checked_div(self, other: Self) -> Result<Self, Error> {
        self.checked_mul(other.recip()?)
    }

    /// `self - other`, over the least common denominator.
    ///
    /// # Errors
    ///
    /// [`Error::NoValue`] when a step or the reduced difference does not fit.
    pub fn checked_sub(self, other: Self) -> Result<Self, Error> {
        let g = i128::try_from(gcd(self.den.unsigned_abs(), other.den.unsigned_abs()))
            .map_err(|_| too_large())?;
        let (bg, dg) = (self.den / g, other.den / g);
        let left = self.num.checked_mul(dg).ok_or_else(too_large)?;
        let right = other.num.checked_mul(bg).ok_or_else(too_large)?;
        let num = left.checked_sub(right).ok_or_else(too_large)?;
        let den = bg.checked_mul(other.den).ok_or_else(too_large)?;
        Self::new(num, den)
    }

    /// `self^k` for any `i32` exponent (`self^0` is 1; a negative `k` is the power of the
    /// reciprocal). Square and multiply; a reduced value stays reduced under a power.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] (`divisor`) for 0 to a negative power; [`Error::NoValue`] when
    /// the power does not fit.
    pub fn checked_powi(self, k: i32) -> Result<Self, Error> {
        let mut base = if k < 0 { self.recip()? } else { self };
        let mut n = k.unsigned_abs();
        let mut out = Self::ONE;
        while n > 0 {
            if n & 1 == 1 {
                out = out.checked_mul(base)?;
            }
            n >>= 1;
            if n > 0 {
                base = base.checked_mul(base)?;
            }
        }
        Ok(out)
    }

    /// The value rounded to the nearest value of `T` (ties to even), by exact integer
    /// division: one rounding. `None` when `|self|` is below the smallest normal value of `T`
    /// or the rounded value is not finite; 0 gives 0.
    #[must_use]
    pub fn to_float<T: Float>(self) -> Option<T> {
        if self.num == 0 {
            return Some(T::ZERO);
        }
        let (a, b) = (self.num.unsigned_abs(), self.den.unsigned_abs());
        let p = T::MANTISSA_DIGITS;
        // Keep p + 2 bits of the quotient (a round bit and a guard bit) and a sticky flag.
        let n = p + 2;
        let (mut q, mut r) = (a / b, a % b);
        let mut exp: i32 = 0;
        let bits = u128::BITS - q.leading_zeros();
        let sticky = if bits > n {
            let shift = bits - n;
            let lost = q & ((1_u128 << shift) - 1);
            q >>= shift;
            exp = i32::try_from(shift).ok()?;
            lost != 0 || r != 0
        } else {
            // q < 2^(n-1): add bits of the quotient one at a time (r < b <= 2^127, so 2r fits).
            while u128::BITS - q.leading_zeros() < n {
                r <<= 1;
                q <<= 1;
                if r >= b {
                    r -= b;
                    q |= 1;
                }
                exp -= 1;
            }
            r != 0
        };
        // The value is (q + rest) * 2^exp with 2^(n-1) <= q < 2^n.
        let top = exp + i32::try_from(n).ok()? - 1;
        if top < T::MIN_NORMAL_EXP {
            return None;
        }
        let mut m = q >> 2;
        let half = (q >> 1) & 1 == 1;
        let rest = q & 1 == 1 || sticky;
        if half && (rest || m & 1 == 1) {
            m += 1;
        }
        let mut e = exp + 2;
        if m >> p == 1 {
            m >>= 1;
            e += 1;
        }
        if e + i32::try_from(p).ok()? - 1 > T::MAX_FINITE_EXP {
            return None;
        }
        let v = T::from_mantissa(u64::try_from(m).ok()?).ldexp(e);
        Some(if self.num < 0 { -v } else { v })
    }
}

impl fmt::Display for Rational {
    /// `p/q`, also for an integer (`5/1`): the form of the fixtures.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.num, self.den)
    }
}

#[cfg(test)]
mod tests {
    use super::Rational;
    use crate::Error;

    fn r(n: i128, d: i128) -> Rational {
        Rational::new(n, d).unwrap_or(Rational::ZERO)
    }

    #[test]
    fn reduced_form() {
        assert_eq!((r(6, -4).numer(), r(6, -4).denom()), (-3, 2));
        assert_eq!(r(0, -5), Rational::ZERO);
        assert!(Rational::ZERO.is_zero() && !Rational::ONE.is_zero());
        assert!(r(1, 3).is_positive() && !r(-1, 3).is_positive());
        assert_eq!(Rational::from_int(-7), Ok(r(-14, 2)));
        assert!(matches!(
            Rational::new(1, 0),
            Err(Error::InvalidInput { name: "den", .. })
        ));
        assert!(matches!(
            Rational::new(i128::MIN, 1),
            Err(Error::NoValue { .. })
        ));
        assert_eq!(r(i128::MIN, i128::MIN), Rational::ONE);
        assert_eq!(r(i128::MAX, -i128::MAX), r(-1, 1));
    }

    #[test]
    fn arithmetic() {
        let (a, b) = (r(1, 2), r(-2, 3));
        assert_eq!(a.checked_mul(b), Ok(r(-1, 3)));
        assert_eq!(a.checked_div(b), Ok(r(-3, 4)));
        assert_eq!(a.checked_sub(b), Ok(r(7, 6)));
        assert_eq!(b.recip(), Ok(r(-3, 2)));
        assert!(Rational::ZERO.recip().is_err());
        assert!(a.checked_div(Rational::ZERO).is_err());
        assert_eq!(a.checked_mul(Rational::ZERO), Ok(Rational::ZERO));
        let big = r(i128::MAX, 1);
        assert!(matches!(
            big.checked_mul(r(2, 1)),
            Err(Error::NoValue { .. })
        ));
        assert_eq!(big.checked_mul(r(1, i128::MAX)), Ok(Rational::ONE));
        assert!(big.checked_sub(r(-1, 1)).is_err());
    }

    #[test]
    fn powers() {
        assert_eq!(r(2, 3).checked_powi(3), Ok(r(8, 27)));
        assert_eq!(r(2, 3).checked_powi(-2), Ok(r(9, 4)));
        assert_eq!(r(-2, 1).checked_powi(3), Ok(r(-8, 1)));
        assert_eq!(r(5, 7).checked_powi(0), Ok(Rational::ONE));
        assert_eq!(Rational::ONE.checked_powi(i32::MIN), Ok(Rational::ONE));
        assert_eq!(r(2, 1).checked_powi(126), Ok(r(1 << 126, 1)));
        assert!(r(2, 1).checked_powi(127).is_err());
        assert!(Rational::ZERO.checked_powi(-1).is_err());
        assert_eq!(
            r(10, 1).checked_powi(38).map(Rational::numer),
            Ok(10_i128.pow(38))
        );
    }

    #[test]
    fn rounding_to_float() {
        assert_eq!(r(1, 10).to_float::<f64>(), Some(0.1));
        assert_eq!(r(1, 10).to_float::<f32>(), Some(0.1_f32));
        assert_eq!(r(-127, 5000).to_float::<f64>(), Some(-0.0254));
        assert_eq!(Rational::ZERO.to_float::<f32>(), Some(0.0));
        // 2^53 + 1 is a tie: it rounds to the even 2^53; 2^53 + 3 rounds up to 2^53 + 4.
        let t = r((1 << 53) + 1, 1).to_float::<f64>();
        assert_eq!(t, Some(9_007_199_254_740_992.0));
        let t = r((1 << 53) + 3, 1).to_float::<f64>();
        assert_eq!(t, Some(9_007_199_254_740_996.0));
        // The largest value rounds into the range of f64 and out of the range of f32.
        assert_eq!(
            r(i128::MAX, 1).to_float::<f64>(),
            Some(1.701_411_834_604_692_3e38)
        );
        assert_eq!(r(i128::MAX, 1).to_float::<f32>(), Some(1.701_411_8e38));
        // 1 / i128::MAX is a normal f64 and below the smallest normal f32.
        assert!(r(1, i128::MAX).to_float::<f64>().is_some());
        assert!(r(1, i128::MAX).to_float::<f32>().is_none());
    }

    #[cfg(feature = "std")]
    #[test]
    fn display() {
        use std::string::ToString;
        assert_eq!(r(-3, 6).to_string(), "-1/2");
        assert_eq!(r(8, 2).to_string(), "4/1");
    }
}
