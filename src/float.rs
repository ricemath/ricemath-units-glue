//! The float trait of the crate: the operations that the methods need, for `f32` and `f64`.
//!
//! Design point G1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it. The
//! one operation that is not plain IEEE 754 arithmetic, `ldexp`, goes through the crate `libm`,
//! so a function gives the same bits on every platform. The powers of pi come from the generated
//! tables of `src/generated/units.rs` (each value rounded to nearest by the oracle).

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

use crate::generated::units::{PI_POWERS_F32, PI_POWERS_F64};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// The largest `|k|` of the tables of `pi^k`.
pub const MAX_PI_POWER: i32 = 8;

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The largest finite value.
    const MAX: Self;
    /// The smallest positive normal value.
    const MIN_POSITIVE: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;
    /// The binary exponent of the smallest positive normal value (`-126` or `-1022`).
    const MIN_NORMAL_EXP: i32;
    /// The binary exponent of the largest finite value (`127` or `1023`).
    const MAX_FINITE_EXP: i32;

    /// The value nearest to `v`.
    #[must_use]
    fn from_f64(v: f64) -> Self;
    /// The value as `f64` (exact).
    #[must_use]
    fn to_f64(self) -> f64;
    /// The integer `m` as a value of the type; exact for `m < 2^MANTISSA_DIGITS`.
    #[must_use]
    fn from_mantissa(m: u64) -> Self;
    /// The absolute value.
    #[must_use]
    fn abs(self) -> Self;
    /// `self * 2^e` (libm `ldexp`): exact unless the result overflows or is subnormal.
    #[must_use]
    fn ldexp(self, e: i32) -> Self;
    /// True when the value is neither infinite nor NaN.
    #[must_use]
    fn is_finite(self) -> bool;
    /// `pi^k` rounded to nearest, for `|k| <= 8`; `None` for other `k`.
    #[must_use]
    fn pi_power(k: i32) -> Option<Self>;
}

/// The `f64` value of an integer `m < 2^53` (exact: two exact parts of 32 bits).
fn u64_to_f64(m: u64) -> f64 {
    let hi = u32::try_from(m >> 32).unwrap_or(u32::MAX);
    let lo = u32::try_from(m & 0xffff_ffff).unwrap_or(u32::MAX);
    f64::from(hi) * 4_294_967_296.0 + f64::from(lo)
}

/// The table index of `pi^k`, or `None` when `|k| > 8`.
fn pi_index(k: i32) -> Option<usize> {
    if k.unsigned_abs() > MAX_PI_POWER.unsigned_abs() {
        return None;
    }
    usize::try_from(k + MAX_PI_POWER).ok()
}

macro_rules! impl_float {
    ($t:ty, $bits:ty, $from:path, $to:path, $ldexp:path, $table:ident, $emin:expr, $emax:expr) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const EPSILON: Self = <$t>::EPSILON;
            const MAX: Self = <$t>::MAX;
            const MIN_POSITIVE: Self = <$t>::MIN_POSITIVE;
            const MANTISSA_DIGITS: u32 = <$t>::MANTISSA_DIGITS;
            const MIN_NORMAL_EXP: i32 = $emin;
            const MAX_FINITE_EXP: i32 = $emax;

            #[inline]
            fn from_f64(v: f64) -> Self {
                $from(v)
            }
            #[inline]
            fn to_f64(self) -> f64 {
                $to(self)
            }
            #[inline]
            fn from_mantissa(m: u64) -> Self {
                $from(u64_to_f64(m))
            }
            #[inline]
            fn abs(self) -> Self {
                <$t>::from_bits(self.to_bits() & !(1 << (<$bits>::BITS - 1)))
            }
            #[inline]
            fn ldexp(self, e: i32) -> Self {
                $ldexp(self, e)
            }
            #[inline]
            fn is_finite(self) -> bool {
                <$t>::is_finite(self)
            }
            #[inline]
            fn pi_power(k: i32) -> Option<Self> {
                pi_index(k).and_then(|i| $table.get(i).copied())
            }
        }
    };
}

/// The `f32` nearest to `v` (IEEE 754 round to nearest, even on a tie).
#[expect(
    clippy::cast_possible_truncation,
    reason = "the narrowing to f32 is the purpose of this function"
)]
fn f32_from_f64(v: f64) -> f32 {
    v as f32
}

/// The identity: the `f64` value itself.
fn f64_from_f64(v: f64) -> f64 {
    v
}

impl_float!(
    f32,
    u32,
    f32_from_f64,
    f64::from,
    libm::ldexpf,
    PI_POWERS_F32,
    -126,
    127
);
impl_float!(
    f64,
    u64,
    f64_from_f64,
    f64_from_f64,
    libm::ldexp,
    PI_POWERS_F64,
    -1022,
    1023
);

#[cfg(test)]
mod tests {
    use super::Float;

    fn same<T: Float>(a: T, b: T) -> bool {
        a.to_f64().to_bits() == b.to_f64().to_bits()
    }

    #[test]
    fn libm_and_tables_are_used() {
        assert!(same(Float::ldexp(0.75_f64, 4), 12.0));
        assert!(same(Float::ldexp(0.5_f32, 129), f32::INFINITY));
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
        assert!(same(Float::abs(-2.5_f32), 2.5));
        assert!(same(
            <f64 as Float>::pi_power(1).unwrap_or(0.0),
            core::f64::consts::PI
        ));
        assert!(same(
            <f32 as Float>::pi_power(1).unwrap_or(0.0),
            core::f32::consts::PI
        ));
        assert!(same(<f64 as Float>::pi_power(0).unwrap_or(0.0), 1.0));
        assert!(<f64 as Float>::pi_power(9).is_none());
        assert!(<f32 as Float>::pi_power(-9).is_none());
        assert!(<f32 as Float>::pi_power(-8).is_some());
    }

    #[test]
    fn conversions_constants_and_flags() {
        assert!(same(<f32 as Float>::from_f64(0.1), 0.1_f32));
        assert!(same(<f64 as Float>::from_f64(0.1), 0.1_f64));
        assert!(same(<f32 as Float>::to_f64(0.5_f32), 0.5));
        assert!(same(
            <f64 as Float>::from_mantissa((1 << 53) - 1),
            9_007_199_254_740_991.0
        ));
        assert!(same(
            <f32 as Float>::from_mantissa((1 << 24) - 1),
            16_777_215.0
        ));
        assert!(!Float::is_finite(f64::NAN));
        assert!(!Float::is_finite(f32::INFINITY));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
        assert!(same(<f64 as Float>::MAX, f64::MAX));
        assert!(same(<f32 as Float>::MIN_POSITIVE, f32::MIN_POSITIVE));
        assert!(same(<f32 as Float>::EPSILON, f32::EPSILON));
        assert!(same(
            <f64 as Float>::ONE + <f64 as Float>::ZERO,
            <f64 as Float>::ONE
        ));
        assert!(same(
            <f64 as Float>::MIN_POSITIVE,
            Float::ldexp(1.0, <f64 as Float>::MIN_NORMAL_EXP)
        ));
        assert!(same(
            <f32 as Float>::MIN_POSITIVE,
            Float::ldexp(1.0_f32, <f32 as Float>::MIN_NORMAL_EXP)
        ));
        assert_eq!(<f64 as Float>::MAX_FINITE_EXP, f64::MAX_EXP - 1);
        assert_eq!(<f32 as Float>::MAX_FINITE_EXP, f32::MAX_EXP - 1);
    }
}
