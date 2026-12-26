//! Regression tests for finite, normal unit scales at the f32 range boundaries.

use ricemath_units_glue::{Dimension, Error, Fraction, Unit, factor_value, rational};

/// Given an exact minimum-normal scale, when evaluated without pi, then its bits survive.
#[test]
fn minimum_normal_scale_is_accepted() -> Result<(), Error> {
    let factor = rational::new(1, 1_i128 << 126)?;
    let unit = Unit::new(Dimension::DIMENSIONLESS, factor, 0)?;
    assert_eq!(
        factor_value::<f32>(&unit)?.to_bits(),
        f32::MIN_POSITIVE.to_bits()
    );
    Ok(())
}

/// Given 2^-126 / pi, when evaluated as f32, then the subnormal result is refused.
#[test]
fn pi_scaling_into_subnormal_range_is_refused() -> Result<(), Error> {
    // 1 < pi < 4, so the scale lies strictly between 2^-128 and 2^-126.
    let factor = rational::new(1, 1_i128 << 126)?;
    let unit = Unit::new(Dimension::DIMENSIONLESS, factor, -1)?;
    assert!(matches!(
        factor_value::<f32>(&unit),
        Err(Error::NoValue { .. })
    ));
    assert!(factor_value::<f64>(&unit)?.is_normal());
    Ok(())
}

/// Given 2^126 * pi^2, when evaluated as f32, then the overflowing result is refused.
#[test]
fn pi_scaling_into_infinity_is_refused() -> Result<(), Error> {
    // pi^2 > 4, so the scale exceeds 2^128, beyond the finite f32 range.
    let factor = rational::from_int(1_i128 << 126)?;
    let unit = Unit::new(Dimension::DIMENSIONLESS, factor, 2)?;
    assert!(matches!(
        factor_value::<f32>(&unit),
        Err(Error::NoValue { .. })
    ));
    assert!(factor_value::<f64>(&unit)?.is_normal());
    Ok(())
}
