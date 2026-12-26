//! Boundary regressions for the fourth mutation audit (rational, float and algebra).
//!
//! The audited mutants are equivalent (see `docs/mutants/4-rational-float.md`). These tests pin
//! the boundaries that the equivalence arguments use, so a later change of the code that makes a
//! mutant observable is seen. Expected values are exact powers of two, written as IEEE 754 bits.

use ricemath_units_glue::{Error, Fraction, rational};

type Res = Result<(), Error>;

/// The bits of the `f64` value `2^k` (normal range).
fn f64_pow2_bits(k: i32) -> u64 {
    u64::from((1023 + k).unsigned_abs()) << 52
}

/// The bits of the `f32` value `2^k` (normal range).
fn f32_pow2_bits(k: i32) -> u32 {
    (127 + k).unsigned_abs() << 23
}

#[test]
fn quotient_exactly_as_wide_as_the_kept_bits_rounds_to_nearest_even() -> Res {
    // Given integers whose quotient has exactly p + 2 bits, when rounded, then the bits are
    // the nearest value (ties to even): 2^54 + {1, 2, 3} for f64 and 2^25 + {1, 2, 3} for f32.
    let base64 = 1_i128 << 54;
    for (offset, ulps) in [(1, 0), (2, 0), (3, 1)] {
        let value = rational::new(base64 + offset, 1)?.to_float::<f64>();
        assert_eq!(value.map(f64::to_bits), Some(f64_pow2_bits(54) + ulps));
    }
    let base32 = 1_i128 << 25;
    for (offset, ulps) in [(1, 0), (2, 0), (3, 1)] {
        let value = rational::new(base32 + offset, 1)?.to_float::<f32>();
        assert_eq!(value.map(f32::to_bits), Some(f32_pow2_bits(25) + ulps));
    }
    // Given the same width with a remainder, then the remainder breaks the tie upward only
    // above the midpoint: (2^55 + 1) / 2 = 2^54 + 0.5 and (2^55 + 5) / 2 = 2^54 + 2.5.
    let below = rational::new((1_i128 << 55) + 1, 2)?.to_float::<f64>();
    assert_eq!(below.map(f64::to_bits), Some(f64_pow2_bits(54)));
    let above = rational::new((1_i128 << 55) + 5, 2)?.to_float::<f64>();
    assert_eq!(above.map(f64::to_bits), Some(f64_pow2_bits(54) + 1));
    Ok(())
}

#[test]
fn rounding_carry_and_largest_magnitude_give_exact_powers_of_two() -> Res {
    // Given 2^54 - 1 (a tie between 2^54 - 2 with an odd mantissa and 2^54), when rounded to
    // f64, then the carry gives 2^54; likewise 2^25 - 1 gives 2^25 in f32.
    let carry64 = rational::new((1_i128 << 54) - 1, 1)?.to_float::<f64>();
    assert_eq!(carry64.map(f64::to_bits), Some(f64_pow2_bits(54)));
    let carry32 = rational::new((1_i128 << 25) - 1, 1)?.to_float::<f32>();
    assert_eq!(carry32.map(f32::to_bits), Some(f32_pow2_bits(25)));
    // Given the largest magnitude i128::MAX = 2^127 - 1, when rounded, then both types give
    // the finite value 2^127 with the sign of the input.
    for sign in [1_i128, -1] {
        let max = rational::new(sign * i128::MAX, 1)?;
        let sign64 = if sign < 0 { 1_u64 << 63 } else { 0 };
        let sign32 = if sign < 0 { 1_u32 << 31 } else { 0 };
        assert_eq!(
            max.to_float::<f64>().map(f64::to_bits),
            Some(f64_pow2_bits(127) | sign64)
        );
        assert_eq!(
            max.to_float::<f32>().map(f32::to_bits),
            Some(f32_pow2_bits(127) | sign32)
        );
    }
    Ok(())
}

#[test]
fn zero_operands_and_signs_of_products_and_reciprocals_are_canonical() -> Res {
    // Given one zero operand, when multiplied in either order, then the result is 0/1.
    let neg = rational::new(-7, 3)?;
    for (x, y) in [(neg, Fraction::ZERO), (Fraction::ZERO, neg)] {
        let p = rational::mul(x, y)?;
        assert_eq!((p.numer(), p.denom()), (0, 1));
        assert_eq!(p.to_float::<f64>().map(f64::to_bits), Some(0));
    }
    // Given nonzero operands, then the sign of the product follows the signs of both.
    let pos = rational::new(3, 7)?;
    assert_eq!(rational::mul(neg, pos)?, rational::new(-1, 1)?);
    assert_eq!(rational::mul(neg, neg)?, rational::new(49, 9)?);
    // Given a negative value, the reciprocal keeps the sign; 0 has no reciprocal.
    assert_eq!(rational::recip(neg)?, rational::new(-3, 7)?);
    assert!(rational::recip(Fraction::ZERO).is_err());
    // Given parts with a gcd of 1, then construction keeps them unchanged.
    let coprime = rational::new(i128::MAX, 2)?;
    assert_eq!((coprime.numer(), coprime.denom()), (i128::MAX, 2));
    Ok(())
}
