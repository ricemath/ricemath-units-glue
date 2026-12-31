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
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_units_glue::MAX_PI_POWER, 8);
/// use ricemath_units_glue::generated::units::{PI_POWERS_F32, PI_POWERS_F64};
/// assert_eq!(PI_POWERS_F32.len(), 17);
/// assert_eq!(PI_POWERS_F64.len(), 17);
/// ```
pub const MAX_PI_POWER: i32 = 8;

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
///
/// # Examples
///
/// ```
/// use ricemath_units_glue::{Float, Fraction};
/// assert_eq!(<f32 as Float>::ZERO, 0.0);
/// assert_eq!(<f64 as Float>::ONE, 1.0);
/// assert_eq!(<f32 as Float>::EPSILON, f32::EPSILON);
/// assert_eq!(<f64 as Float>::MAX, f64::MAX);
/// assert_eq!(<f32 as Float>::MIN_POSITIVE, f32::MIN_POSITIVE);
/// assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
/// assert_eq!(<f64 as Float>::MIN_NORMAL_EXP, -1022);
/// assert_eq!(<f64 as Float>::MAX_FINITE_EXP, 1023);
/// let value = <f32 as Float>::from_f64(-2.0);
/// assert_eq!(Float::to_f64(Float::abs(value)), 2.0);
/// assert_eq!(<f64 as Float>::from_mantissa(3), 3.0);
/// assert_eq!(Float::ldexp(1.0_f32, 2), 4.0);
/// assert!(Float::is_finite(value));
/// assert_eq!(<f32 as Float>::pi_power(0), Some(1.0));
/// assert_eq!(<f64 as Float>::from_fraction(Fraction::ONE), Some(1.0));
/// ```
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
    + num_core::measured::MeasuredFloat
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
    /// For `m` at or above `2^MANTISSA_DIGITS`, first round to `f64` (ties to even),
    /// then round that value to the target type. Thus `f32` can undergo two roundings;
    /// callers requiring exactness must keep `m` below the stated limit.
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
    /// The fraction rounded to nearest (ties to even), one rounding; `None` when it does not fit.
    #[must_use]
    fn from_fraction(x: crate::rational::Fraction) -> Option<Self>;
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
            fn from_fraction(x: crate::rational::Fraction) -> Option<Self> {
                x.to_float::<$t>()
            }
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

/// Round a significand right by `shift` bits (1..=53), to nearest with ties to even.
fn round_significand(significand: u64, shift: u64) -> u64 {
    let whole = significand >> shift;
    let remainder = significand & ((1 << shift) - 1);
    let halfway = 1 << (shift - 1);
    whole + u64::from(remainder > halfway || (remainder == halfway && whole & 1 != 0))
}

/// The `f32` nearest to `v` (IEEE 754 round to nearest, even on a tie).
fn f32_from_f64(v: f64) -> f32 {
    let bits = v.to_bits();
    let sign = u32::from(v.is_sign_negative()) << 31;
    let exponent = (bits >> 52) & 0x7ff;
    let fraction = bits & ((1 << 52) - 1);
    let magnitude = if exponent == 0x7ff {
        // Retain the high payload bits of a NaN and set its quiet bit, as narrowing does.
        let payload = if fraction == 0 {
            0
        } else {
            (fraction >> 29) | 0x0040_0000
        };
        0x7f80_0000 | payload
    } else if exponent >= 1151 {
        // Unbiased exponent >= 128: overflow, including the carry from rounding below.
        0x7f80_0000
    } else if exponent < 873 {
        // Magnitudes below 2^-150 round to zero, including every f64 subnormal.
        0
    } else {
        let significand = (1 << 52) | fraction;
        let (base, shift) = if exponent < 897 {
            // Subnormal f32: its least significant bit represents 2^-149.
            (0, 926 - exponent)
        } else {
            // Normal f32: keep 24 bits; the hidden bit supplies one exponent unit.
            ((exponent - 897) << 23, 29)
        };
        // A rounding carry naturally reaches the next exponent, or infinity at the top.
        base + round_significand(significand, shift)
    };
    // The magnitude uses at most 31 bits, including infinities and quiet NaN payloads.
    f32::from_bits(sign | u32::try_from(magnitude).unwrap_or(0))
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
    fn narrowing_has_no_lint_exception() {
        // Given the float module, when inspected, then its narrowing exception and baseline are gone.
        assert!(
            !include_str!("float.rs").contains(concat!("clippy::", "cast_possible_truncation"))
        );
    }

    #[cfg(feature = "std")]
    #[test]
    fn narrowing_has_no_baseline_line() {
        // The baseline is a joined file: its text comes from the tool at run time. A package has no tool.
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        if !root.join("tools/parts.py").is_file() {
            return;
        }
        let shown = std::process::Command::new("python3")
            .args(["-I", "tools/parts.py", "--show", "tools/lint/baseline.txt"])
            .current_dir(root)
            .output()
            .unwrap();
        assert!(shown.status.success());
        assert!(
            !core::str::from_utf8(&shown.stdout)
                .unwrap()
                .lines()
                .any(|line| line.starts_with("src/float.rs "))
        );
    }

    #[test]
    fn narrowing_rounds_midpoints_and_their_neighbors() {
        // Given adjacent finite f32 values, when narrowing around their midpoint, then round to even.
        for exponent in 0..255_u32 {
            for fraction in [0, 1, 2, 0x003f_ffff, 0x007f_fffe, 0x007f_ffff] {
                let lower_bits = (exponent << 23) | fraction;
                let lower = f32::from_bits(lower_bits);
                let upper = f32::from_bits(lower_bits + 1);
                if !upper.is_finite() {
                    continue;
                }
                // Each half is exact in f64, including half the smallest f32 subnormal.
                let half_lower = f64::from(lower) * 0.5;
                let midpoint = half_lower + f64::from(upper) * 0.5;
                let tie = if lower_bits & 1 == 0 {
                    lower_bits
                } else {
                    lower_bits + 1
                };
                for (input, expected) in [
                    (f64::from_bits(midpoint.to_bits() - 1), lower_bits),
                    (midpoint, tie),
                    (f64::from_bits(midpoint.to_bits() + 1), lower_bits + 1),
                ] {
                    assert_eq!(<f32 as Float>::from_f64(input).to_bits(), expected);
                    assert_eq!(
                        <f32 as Float>::from_f64(-input).to_bits(),
                        expected | (1 << 31)
                    );
                }
            }
        }
    }

    #[test]
    fn narrowing_preserves_extremes_and_nan_payloads() {
        // Given extreme values, when narrowing, then preserve signs, overflow and NaN payload bits.
        let overflow_tie = f64::from(f32::MAX) + f64::from(Float::ldexp(1.0_f32, 103));
        for (input, expected) in [
            (0.0, 0),
            (f64::from_bits(1), 0),
            (f64::MIN_POSITIVE, 0),
            (f64::MAX, f32::INFINITY.to_bits()),
            (f64::INFINITY, f32::INFINITY.to_bits()),
            (
                f64::from_bits(overflow_tie.to_bits() - 1),
                f32::MAX.to_bits(),
            ),
            (overflow_tie, f32::INFINITY.to_bits()),
            (
                f64::from_bits(overflow_tie.to_bits() + 1),
                f32::INFINITY.to_bits(),
            ),
        ] {
            assert_eq!(<f32 as Float>::from_f64(input).to_bits(), expected);
            assert_eq!(
                <f32 as Float>::from_f64(-input).to_bits(),
                expected | (1 << 31)
            );
        }
        for payload in [1, (1 << 29) - 1, 1 << 29, 1 << 51, (1 << 52) - 1] {
            let input = f64::from_bits(f64::INFINITY.to_bits() | payload);
            let expected = f32::NAN.to_bits() | u32::try_from(payload >> 29).unwrap_or(0);
            assert_eq!(<f32 as Float>::from_f64(input).to_bits(), expected);
            assert_eq!(
                <f32 as Float>::from_f64(-input).to_bits(),
                expected | (1 << 31)
            );
        }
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
