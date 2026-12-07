//! Exact boundary regressions for the rational and algebra mutation audit.

use ricemath_units_glue::{Dimension, Error, Rational, Unit, root};

type Res = Result<(), Error>;

#[test]
fn reduced_parts_accept_the_limit_and_reject_each_excess_separately() -> Res {
    // Given reduced parts at the symmetric limit, construction preserves both parts.
    for sign in [-1, 1] {
        let integer = Rational::new(sign * i128::MAX, 1)?;
        assert_eq!((integer.numer(), integer.denom()), (sign * i128::MAX, 1));
        let fraction = Rational::new(sign, i128::MAX)?;
        assert_eq!((fraction.numer(), fraction.denom()), (sign, i128::MAX));
    }
    // Given one excessive part, construction reports the same public error kind.
    for (num, den) in [(i128::MIN, 1), (1, i128::MIN)] {
        assert!(matches!(
            Rational::new(num, den),
            Err(Error::NoValue { .. })
        ));
    }
    assert_eq!(Rational::new(i128::MIN, i128::MIN)?, Rational::ONE);
    assert_eq!(Rational::new(0, i128::MIN)?, Rational::ZERO);
    Ok(())
}

#[test]
fn zero_products_are_canonical_in_both_operand_orders() -> Res {
    // Given zero and extreme signed factors, multiplication produces reduced zero.
    for (num, den) in [
        (i128::MAX, 1),
        (-i128::MAX, 1),
        (1, i128::MAX),
        (-1, i128::MAX),
    ] {
        let factor = Rational::new(num, den)?;
        for product in [
            factor.checked_mul(Rational::ZERO)?,
            Rational::ZERO.checked_mul(factor)?,
        ] {
            assert_eq!((product.numer(), product.denom()), (0, 1));
        }
        assert_eq!(factor.recip()?.recip()?, factor);
    }
    assert!(matches!(
        Rational::ZERO.recip(),
        Err(Error::InvalidInput {
            name: "divisor",
            ..
        })
    ));
    Ok(())
}

#[test]
fn rounding_carry_and_quotient_width_boundaries_have_exact_bits() -> Res {
    // Given the midpoint immediately below 2, ties to even carries into the exponent.
    let carry32 = Rational::new((1_i128 << 25) - 1, 1_i128 << 24)?;
    let carry64 = Rational::new((1_i128 << 54) - 1, 1_i128 << 53)?;
    assert_eq!(
        carry32.to_float::<f32>().map(f32::to_bits),
        Some(2.0_f32.to_bits())
    );
    assert_eq!(
        carry64.to_float::<f64>().map(f64::to_bits),
        Some(2.0_f64.to_bits())
    );
    // Given p + 2 quotient bits and a nonzero remainder, the remainder breaks the tie.
    let width32 = Rational::new((1_i128 << 26) + 5, 2)?;
    let width64 = Rational::new((1_i128 << 55) + 5, 2)?;
    assert_eq!(
        width32.to_float::<f32>().map(f32::to_bits),
        Some((2.0_f32.powi(25) + 4.0).to_bits())
    );
    assert_eq!(
        width64.to_float::<f64>().map(f64::to_bits),
        Some((2.0_f64.powi(54) + 4.0).to_bits())
    );
    // Given the largest rational integer, rounding gives the finite power 2^127.
    let largest = Rational::from_int(i128::MAX)?;
    assert_eq!(
        largest.to_float::<f32>().map(f32::to_bits),
        Some(2.0_f32.powi(127).to_bits())
    );
    assert_eq!(
        largest.to_float::<f64>().map(f64::to_bits),
        Some(2.0_f64.powi(127).to_bits())
    );
    assert_eq!(Rational::ZERO.to_float::<f32>().map(f32::to_bits), Some(0));
    assert_eq!(Rational::ZERO.to_float::<f64>().map(f64::to_bits), Some(0));
    Ok(())
}

#[test]
fn exact_roots_work_at_large_and_small_search_bounds() -> Res {
    // Given exact powers spanning the magnitude range, root recovers the integer.
    for (factor, degree, expected) in [
        (1, i32::MAX, 1),
        (4, 2, 2),
        (1_i128 << 126, 2, 1_i128 << 63),
        (1_i128 << 126, 126, 2),
    ] {
        let unit = Unit::new(Dimension::DIMENSIONLESS, Rational::from_int(factor)?, 0)?;
        assert_eq!(root(&unit, degree)?.factor(), Rational::from_int(expected)?);
    }
    let irrational = Unit::new(Dimension::DIMENSIONLESS, Rational::from_int(i128::MAX)?, 0)?;
    assert!(matches!(
        root(&irrational, 2),
        Err(Error::InvalidInput { name: "u", .. })
    ));
    Ok(())
}
