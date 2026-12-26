//! Exact boundary regressions for the rational and algebra mutation audit.

use ricemath_units_glue::{Dimension, Error, Fraction, Unit, rational, root};

type Res = Result<(), Error>;

#[test]
fn reduced_parts_accept_the_limit_and_reject_each_excess_separately() -> Res {
    // Given reduced parts at the symmetric limit, construction preserves both parts.
    for sign in [-1, 1] {
        let integer = rational::new(sign * i128::MAX, 1)?;
        assert_eq!((integer.numer(), integer.denom()), (sign * i128::MAX, 1));
        let fraction = rational::new(sign, i128::MAX)?;
        assert_eq!((fraction.numer(), fraction.denom()), (sign, i128::MAX));
    }
    // Given one excessive part, construction reports the same public error kind.
    for (num, den) in [(i128::MIN, 1), (1, i128::MIN)] {
        assert!(matches!(
            rational::new(num, den),
            Err(Error::NoValue { .. })
        ));
    }
    assert_eq!(rational::new(i128::MIN, i128::MIN)?, Fraction::ONE);
    assert_eq!(rational::new(0, i128::MIN)?, Fraction::ZERO);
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
        let factor = rational::new(num, den)?;
        for product in [
            rational::mul(factor, Fraction::ZERO)?,
            rational::mul(Fraction::ZERO, factor)?,
        ] {
            assert_eq!((product.numer(), product.denom()), (0, 1));
        }
        assert_eq!(rational::recip(rational::recip(factor)?)?, factor);
    }
    assert!(matches!(
        rational::recip(Fraction::ZERO),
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
    let carry32 = rational::new((1_i128 << 25) - 1, 1_i128 << 24)?;
    let carry64 = rational::new((1_i128 << 54) - 1, 1_i128 << 53)?;
    assert_eq!(
        carry32.to_float::<f32>().map(f32::to_bits),
        Some(2.0_f32.to_bits())
    );
    assert_eq!(
        carry64.to_float::<f64>().map(f64::to_bits),
        Some(2.0_f64.to_bits())
    );
    // Given p + 2 quotient bits and a nonzero remainder, the remainder breaks the tie.
    let width32 = rational::new((1_i128 << 26) + 5, 2)?;
    let width64 = rational::new((1_i128 << 55) + 5, 2)?;
    assert_eq!(
        width32.to_float::<f32>().map(f32::to_bits),
        Some((2.0_f32.powi(25) + 4.0).to_bits())
    );
    assert_eq!(
        width64.to_float::<f64>().map(f64::to_bits),
        Some((2.0_f64.powi(54) + 4.0).to_bits())
    );
    // Given the largest rational integer, rounding gives the finite power 2^127.
    let largest = rational::from_int(i128::MAX)?;
    assert_eq!(
        largest.to_float::<f32>().map(f32::to_bits),
        Some(2.0_f32.powi(127).to_bits())
    );
    assert_eq!(
        largest.to_float::<f64>().map(f64::to_bits),
        Some(2.0_f64.powi(127).to_bits())
    );
    assert_eq!(Fraction::ZERO.to_float::<f32>().map(f32::to_bits), Some(0));
    assert_eq!(Fraction::ZERO.to_float::<f64>().map(f64::to_bits), Some(0));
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
        let unit = Unit::new(Dimension::DIMENSIONLESS, rational::from_int(factor)?, 0)?;
        assert_eq!(root(&unit, degree)?.factor(), rational::from_int(expected)?);
    }
    let irrational = Unit::new(Dimension::DIMENSIONLESS, rational::from_int(i128::MAX)?, 0)?;
    assert!(matches!(
        root(&irrational, 2),
        Err(Error::InvalidInput { name: "u", .. })
    ));
    Ok(())
}
