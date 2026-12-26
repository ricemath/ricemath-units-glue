//! Tests that kill the mutants of `rational`, `parse`, `batch`, `convert`, `algebra` and
//! `dimension` that the other tests did not catch. The mutants that no test can tell from the
//! real code, and the mutants that only make a loop run without end, are listed in
//! `docs/mutants/1-rational-parse.md`.

use ricemath_units_glue::batch::converter;
use ricemath_units_glue::convert::convert;
use ricemath_units_glue::{
    Dimension, Error, Float, Fraction, Unit, algebra::root, find_unit, parse_unit, rational,
};

type Res = Result<(), Error>;

fn f64_bits(r: Fraction) -> Option<u64> {
    r.to_float::<f64>().map(f64::to_bits)
}

/// The bits of 2^56 (exponent 56, mantissa 0); one step of the mantissa is 16 at this size.
const TWO_56: u64 = 0x4370_0000_0000_0000;

#[test]
fn to_float_rounds_ties_to_even_and_sees_every_lost_bit() -> Res {
    let base: i128 = 1 << 56;
    // Exactly halfway between 2^56 and 2^56 + 16: ties to the even mantissa (down).
    assert_eq!(f64_bits(rational::from_int(base + 8)?), Some(TWO_56));
    // Any lost bit below the half bit breaks the tie upward: bit 0, bit 1.
    assert_eq!(f64_bits(rational::from_int(base + 9)?), Some(TWO_56 + 1));
    assert_eq!(f64_bits(rational::from_int(base + 10)?), Some(TWO_56 + 1));
    // The round bit (bit 2) set above the half bit: above halfway, up.
    assert_eq!(f64_bits(rational::from_int(base + 12)?), Some(TWO_56 + 1));
    // Halfway with an odd mantissa: ties to even, up.
    assert_eq!(f64_bits(rational::from_int(base + 24)?), Some(TWO_56 + 2));
    // A remainder of the division (2^56 + 8 + 1/2) breaks the tie upward.
    assert_eq!(
        f64_bits(rational::new((base << 1) + 17, 2)?),
        Some(TWO_56 + 1)
    );
    Ok(())
}

#[test]
fn to_float_keeps_the_smallest_normal_value_and_refuses_the_next_lower() -> Res {
    let min_normal = rational::new(1, 1_i128 << 126)?;
    assert_eq!(
        min_normal.to_float::<f32>().map(f32::to_bits),
        Some(f32::MIN_POSITIVE.to_bits())
    );
    assert_eq!(rational::new(1, i128::MAX)?.to_float::<f32>(), None);
    Ok(())
}

#[test]
fn zero_to_the_power_zero_is_one_and_zero_to_a_negative_power_is_refused() -> Res {
    assert_eq!(rational::powi(Fraction::ZERO, 0)?, Fraction::ONE);
    assert!(rational::powi(Fraction::ZERO, -1).is_err());
    assert_eq!(
        rational::powi(rational::new(2, 3)?, -2)?,
        rational::new(9, 4)?
    );
    assert_eq!(
        rational::powi(rational::new(-2, 3)?, 3)?,
        rational::new(-8, 27)?
    );
    Ok(())
}

#[test]
fn rational_accepts_the_largest_magnitude_and_refuses_the_next() -> Res {
    let max = rational::from_int(i128::MAX)?;
    assert_eq!(max.numer(), i128::MAX);
    assert_eq!(rational::new(1, i128::MAX)?.denom(), i128::MAX);
    assert!(rational::mul(max, rational::from_int(2)?).is_err());
    assert_eq!(rational::mul(max, Fraction::ONE)?, max);
    Ok(())
}

#[test]
fn dimension_is_dimensionless_only_when_all_seven_exponents_are_zero() {
    assert!(Dimension::new(0, 0, 0, 0, 0, 0, 0).is_dimensionless());
    for k in 0..7 {
        let mut e = [0_i32; 7];
        if let Some(slot) = e.get_mut(k) {
            *slot = 1;
        }
        let [m, l, t, i, th, n, j] = e;
        assert!(!Dimension::new(m, l, t, i, th, n, j).is_dimensionless());
    }
}

#[test]
fn root_with_a_huge_index_is_refused_without_overflow() -> Res {
    let four = Unit::new(Dimension::DIMENSIONLESS, rational::from_int(4)?, 0)?;
    assert!(root(&four, i32::MAX).is_err());
    let ft = find_unit("ft")?;
    let area = parse_unit("ft^2")?;
    assert_eq!(root(&area, 2)?, ft);
    Ok(())
}

#[test]
fn parse_reports_unit_errors_at_the_offset_of_the_symbol() -> Res {
    assert!(matches!(
        parse_unit("m*foo"),
        Err(Error::UnknownUnit { position: 2 })
    ));
    let Err(Error::PrefixNotAllowed { position }) = find_unit("kft") else {
        return Err(Error::UnknownUnit { position: 0 });
    };
    assert!(matches!(
        parse_unit("m*kft"),
        Err(Error::PrefixNotAllowed { position: p }) if p == position + 2
    ));
    Ok(())
}

#[test]
fn parse_balances_the_parenthesis_depth() -> Res {
    // Ten groups one after the other: the depth returns to 0 after each one.
    let flat = "(m)*(m)*(m)*(m)*(m)*(m)*(m)*(m)*(m)*(m)";
    assert_eq!(
        parse_unit(flat)?.dimension(),
        parse_unit("m^10")?.dimension()
    );
    // 8 nested groups are allowed, 9 are not.
    let nest = |k: usize| format!("{}m{}", "(".repeat(k), ")".repeat(k));
    assert!(parse_unit(&nest(8)).is_ok());
    assert!(matches!(parse_unit(&nest(9)), Err(Error::Syntax { .. })));
    Ok(())
}

#[test]
fn parse_refuses_a_lead_byte_that_does_not_start_a_symbol() {
    // U+00A0 starts with byte C2 but is not the micro sign (C2 B5).
    assert!(matches!(
        parse_unit("\u{a0}"),
        Err(Error::Syntax { position: 0, .. })
    ));
    assert!(parse_unit("\u{b5}m").is_ok());
}

/// A unit of factor `1/d` and pi power -1 for which `ratio * pi^-1` in `f32` is exactly the
/// smallest normal value, and the same for the next lower factor (the product is below it).
fn boundary_units() -> Result<(Unit, Unit), Error> {
    let p = <f32 as Float>::pi_power(-1).ok_or(Error::UnknownUnit { position: 0 })?;
    let start = <f32 as Float>::from_f64(f64::from(f32::MIN_POSITIVE) / f64::from(p)).to_bits();
    let at = (start - 200..start + 200)
        .find(|&b| (f32::from_bits(b) * p).to_bits() == f32::MIN_POSITIVE.to_bits())
        .ok_or(Error::UnknownUnit { position: 1 })?;
    let make = |bits: u32| -> Result<Unit, Error> {
        let digits = format!("{:.0}", 1.0 / f64::from(f32::from_bits(bits)));
        let d: i128 = digits
            .parse()
            .map_err(|_| Error::UnknownUnit { position: 2 })?;
        let factor = rational::new(1, d)?;
        assert_eq!(factor.to_float::<f32>().map(f32::to_bits), Some(bits));
        Unit::new(Dimension::DIMENSIONLESS, factor, -1)
    };
    Ok((make(at)?, make(at - 1)?))
}

#[test]
fn f32_ratio_exactly_the_smallest_normal_value_is_accepted() -> Res {
    let (at, _) = boundary_units()?;
    let c = converter::<f32>(&at, &Unit::ONE)?;
    assert_eq!(c.apply(1.0)?.to_bits(), f32::MIN_POSITIVE.to_bits());
    assert_eq!(
        convert(1.0_f32, &at, &Unit::ONE)?.to_bits(),
        f32::MIN_POSITIVE.to_bits()
    );
    Ok(())
}

#[test]
fn f32_ratio_below_the_smallest_normal_value_is_refused() -> Res {
    let (_, below) = boundary_units()?;
    assert!(converter::<f32>(&below, &Unit::ONE).is_err());
    assert!(convert(1.0_f32, &below, &Unit::ONE).is_err());
    Ok(())
}

#[test]
fn f32_ratio_that_overflows_with_the_power_of_pi_is_refused() -> Res {
    let big = Unit::new(
        Dimension::DIMENSIONLESS,
        rational::from_int(10_i128.pow(37))?,
        4,
    )?;
    assert!(converter::<f32>(&big, &Unit::ONE).is_err());
    assert!(convert(1.0_f32, &big, &Unit::ONE).is_err());
    Ok(())
}
