//! Sixth mutation audit: the generated signature table against its own unit text, and
//! boundary tests for the narrowing to `f32`, `Fraction` and the exact integer root.
//! Expected values are exact binary numbers, written as IEEE 754 bits.

use ricemath_units_glue::{
    ARGUMENTS, Dimension, Error, Float, Fraction, Unit, parse_unit, rational, root,
};

/// Every row of the table equals the unit that its `expression` text parses to.
#[test]
fn every_table_row_equals_its_parsed_expression() {
    // Each expression is in the grammar of the crate, so no row needs hand-written dimensions.
    for row in &ARGUMENTS {
        let who = format!(
            "crate {} function {} variant {} argument {} (expression {:?})",
            row.krate, row.function, row.variant, row.name, row.expression
        );
        let parsed = parse_unit(row.expression)
            .unwrap_or_else(|e| panic!("{who}: expression does not parse: {e:?}"));
        assert_eq!(parsed.dimension(), row.unit.dimension(), "{who}: dimension");
        assert_eq!(parsed.factor(), row.unit.factor(), "{who}: factor");
        assert_eq!(parsed.offset(), row.unit.offset(), "{who}: offset");
        assert_eq!(parsed.pi(), row.unit.pi(), "{who}: pi");
        assert_eq!(
            parsed.value().to_bits(),
            row.unit.value().to_bits(),
            "{who}: value"
        );
    }
}

fn f64_bits(exp: i32, fraction: u64) -> f64 {
    f64::from_bits((u64::from((1023 + exp).unsigned_abs()) << 52) | fraction)
}

fn narrow(v: f64) -> u32 {
    <f32 as Float>::from_f64(v).to_bits()
}

#[test]
fn f32_narrowing_normal_range_and_ties() {
    assert_eq!(narrow(1.0), 0x3f80_0000);
    assert_eq!(narrow(-1.0), 0xbf80_0000);
    // 1 + 2^-24 is a tie: to even gives 1.
    assert_eq!(narrow(f64_bits(0, 1 << 28)), 0x3f80_0000);
    // Above the tie: up.
    assert_eq!(narrow(f64_bits(0, (1 << 28) | 1)), 0x3f80_0001);
    // 1 + 3 * 2^-24 is a tie: to even gives 1 + 2^-22.
    assert_eq!(narrow(f64_bits(0, 3 << 28)), 0x3f80_0002);
    // Below the tie: down.
    assert_eq!(narrow(f64_bits(0, (1 << 28) - 1)), 0x3f80_0000);
    // Largest f32 and the carry into infinity.
    assert_eq!(narrow(f64_bits(127, 0)), 0x7f00_0000);
    assert_eq!(narrow(f64_bits(127, ((1 << 23) - 1) << 29)), 0x7f7f_ffff);
    assert_eq!(
        narrow(f64_bits(127, (((1 << 23) - 1) << 29) | ((1 << 28) - 1))),
        0x7f7f_ffff
    );
    assert_eq!(
        narrow(f64_bits(127, (((1 << 24) - 1) << 28) | 1)),
        0x7f80_0000
    );
    assert_eq!(narrow(f64_bits(128, 0)), 0x7f80_0000);
    assert_eq!(narrow(-f64_bits(128, 0)), 0xff80_0000);
}

#[test]
fn f32_narrowing_subnormals_and_underflow() {
    // The smallest normal f32 and the value just below it.
    assert_eq!(narrow(f64_bits(-126, 0)), 0x0080_0000);
    assert_eq!(narrow(f64_bits(-127, 0)), 0x0040_0000);
    assert_eq!(narrow(f64_bits(-127, (1 << 52) - 1)), 0x0080_0000);
    assert_eq!(narrow(f64_bits(-125, 0)), 0x0100_0000);
    // 2^-149 is the smallest subnormal.
    assert_eq!(narrow(f64_bits(-149, 0)), 1);
    assert_eq!(narrow(-f64_bits(-149, 0)), 0x8000_0001);
    // 1.5 * 2^-149 is a tie: even gives 2; 2.5 * 2^-149: even gives 2.
    assert_eq!(narrow(f64_bits(-149, 1 << 51)), 2);
    assert_eq!(narrow(f64_bits(-148, 1 << 50)), 2);
    // 2^-150 is a tie between 0 and 1: even gives 0; above it gives 1.
    assert_eq!(narrow(f64_bits(-150, 0)), 0);
    assert_eq!(narrow(f64_bits(-150, 1)), 1);
    assert_eq!(narrow(f64_bits(-151, (1 << 52) - 1)), 0);
    assert_eq!(narrow(f64_bits(-1022, 1)), 0);
    assert_eq!(narrow(0.0), 0);
    assert_eq!(narrow(-0.0), 0x8000_0000);
}

#[test]
fn f32_narrowing_infinity_and_nan() {
    assert_eq!(narrow(f64::INFINITY), 0x7f80_0000);
    assert_eq!(narrow(f64::NEG_INFINITY), 0xff80_0000);
    assert_eq!(narrow(f64::from_bits(0x7ff0_0000_0000_0001)), 0x7fc0_0000);
    assert_eq!(
        narrow(f64::from_bits(0x7ff0_0000_0000_0000 | (0x2a << 29))),
        0x7fc0_002a
    );
    assert_eq!(narrow(f64::from_bits(0xfff8_0000_0000_0000)), 0xffc0_0000);
}

fn rat(n: i128, d: i128) -> Fraction {
    rational::new(n, d).unwrap()
}

#[test]
fn rational_from_parts_signs_and_limits() {
    assert_eq!(rat(0, -5), Fraction::ZERO);
    assert_eq!((rat(-3, -6).numer(), rat(-3, -6).denom()), (1, 2));
    assert_eq!((rat(3, -6).numer(), rat(3, -6).denom()), (-1, 2));
    assert_eq!((rat(-3, 6).numer(), rat(-3, 6).denom()), (-1, 2));
    assert_eq!(rat(i128::MAX, 1).numer(), i128::MAX);
    assert_eq!(rat(-i128::MAX, 1).numer(), -i128::MAX);
    assert_eq!(rat(i128::MIN, 2).numer(), -(1_i128 << 126));
    assert_eq!(rat(i128::MIN, i128::MIN), Fraction::ONE);
    assert_eq!(rat(1, i128::MAX).denom(), i128::MAX);
    assert!(matches!(
        rational::new(i128::MIN, 1),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        rational::new(1, i128::MIN),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        rational::new(-1, i128::MIN),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn rational_checked_mul_reduces_and_signs() {
    assert_eq!(rat(2, 3).checked_mul(rat(3, 2)).unwrap(), Fraction::ONE);
    assert_eq!(rat(4, 9).checked_mul(rat(3, 8)).unwrap(), rat(1, 6));
    assert_eq!(rat(-4, 9).checked_mul(rat(3, 8)).unwrap(), rat(-1, 6));
    assert_eq!(rat(4, 9).checked_mul(rat(-3, 8)).unwrap(), rat(-1, 6));
    assert_eq!(rat(-4, 9).checked_mul(rat(-3, 8)).unwrap(), rat(1, 6));
    assert_eq!(
        rat(5, 7).checked_mul(Fraction::ZERO).unwrap(),
        Fraction::ZERO
    );
    assert_eq!(
        rational::mul(Fraction::ZERO, rat(-5, 7)).unwrap(),
        Fraction::ZERO
    );
    // Cross reduction on each side keeps a large product exact.
    let big = 1_i128 << 100;
    assert_eq!(
        rational::mul(rat(big, 3), rat(3, big)).unwrap(),
        Fraction::ONE
    );
    assert_eq!(rational::mul(rat(1, big), rat(big, 5)).unwrap(), rat(1, 5));
    assert!(rat(big, 1).checked_mul(rat(big, 1)).is_none());
    assert!(rat(1, big).checked_mul(rat(1, big)).is_none());
    assert!(
        rat(1_i128 << 64, 1)
            .checked_mul(rat(1_i128 << 62, 1))
            .is_some()
    );
}

#[test]
fn rational_recip_signs_and_limits() {
    assert_eq!(rat(-2, 3).recip().unwrap(), rat(-3, 2));
    assert_eq!(rat(2, -3).recip().unwrap(), rat(-3, 2));
    assert_eq!(rat(2, 3).recip().unwrap(), rat(3, 2));
    assert_eq!(rat(1, i128::MAX).recip().unwrap().numer(), i128::MAX);
    assert_eq!(rat(-1, i128::MAX).recip().unwrap().numer(), -i128::MAX);
    assert!(matches!(
        rational::recip(Fraction::ZERO),
        Err(Error::InvalidInput { .. })
    ));
}

fn to_f64(r: Fraction) -> u64 {
    r.to_float::<f64>().unwrap().to_bits()
}

#[test]
fn rational_to_float_rounding() {
    assert_eq!(to_f64(rat(1, 3)), 0x3fd5_5555_5555_5555);
    assert_eq!(to_f64(rat(2, 3)), 0x3fe5_5555_5555_5555);
    assert_eq!(to_f64(rat(1, 10)), 0x3fb9_9999_9999_999a);
    assert_eq!(to_f64(rat(-1, 10)), 0xbfb9_9999_9999_999a);
    assert_eq!(to_f64(rat(1_i128 << 100, 1)), 0x4630_0000_0000_0000);
    assert_eq!(to_f64(rat(i128::MAX, 1)), 0x47e0_0000_0000_0000);
    // 2^53 + 1 is a tie: even gives 2^53; 2^53 + 3 is a tie: even gives 2^53 + 4.
    assert_eq!(to_f64(rat((1 << 53) + 1, 1)), 0x4340_0000_0000_0000);
    assert_eq!(to_f64(rat((1 << 53) + 3, 1)), 0x4340_0000_0000_0002);
    // 2^53 + 1 + 1/3 is above the tie.
    assert_eq!(
        to_f64(rat(3 * ((1 << 53) + 1) + 1, 3)),
        0x4340_0000_0000_0001
    );
    assert_eq!(Fraction::ZERO.to_float::<f64>(), Some(0.0));
    // f32: the smallest normal is kept, half of it is refused.
    assert_eq!(
        rat(1, 1_i128 << 126).to_float::<f32>().map(f32::to_bits),
        Some(0x0080_0000)
    );
    assert_eq!(
        rat(1, 1_i128 << 125).to_float::<f32>().map(f32::to_bits),
        Some(0x0100_0000)
    );
    assert_eq!(rat(1, i128::MAX).to_float::<f32>(), None);
    assert_eq!(
        rat(i128::MAX, 1).to_float::<f32>().map(f32::to_bits),
        Some(0x7f00_0000)
    );
    assert_eq!(
        rat(16_777_217, 1).to_float::<f32>().map(f32::to_bits),
        Some(0x4b80_0000)
    );
    assert_eq!(
        rat(16_777_219, 1).to_float::<f32>().map(f32::to_bits),
        Some(0x4b80_0002)
    );
}

fn dimless(num: i128, den: i128) -> Unit {
    Unit::new(Dimension::DIMENSIONLESS, rat(num, den), 0).unwrap()
}

#[test]
fn exact_root_through_root() {
    let k = 10_i128.pow(12);
    assert_eq!(root(&dimless(k * k * k, 1), 3).unwrap(), dimless(k, 1));
    assert!(root(&dimless(k * k * k + 1, 1), 3).is_err());
    assert!(root(&dimless(k * k * k - 1, 1), 3).is_err());
    assert_eq!(root(&dimless(1, 8), 3).unwrap(), dimless(1, 2));
    assert_eq!(root(&dimless(8, 27), 3).unwrap(), dimless(2, 3));
    assert!(root(&dimless(8, 28), 3).is_err());
    assert!(root(&dimless(9, 27), 3).is_err());
    assert_eq!(root(&dimless(1, 1), 5).unwrap(), dimless(1, 1));
    assert_eq!(root(&dimless(4, 1), 2).unwrap(), dimless(2, 1));
    assert!(root(&dimless(5, 1), 2).is_err());
    assert!(root(&dimless(3, 1), 2).is_err());
    assert_eq!(
        root(&dimless(1_i128 << 126, 1), 2).unwrap(),
        dimless(1_i128 << 63, 1)
    );
    assert_eq!(
        root(&dimless(1_i128 << 126, 1), 126).unwrap(),
        dimless(2, 1)
    );
    assert!(root(&dimless((1_i128 << 126) + 1, 1), 2).is_err());
    let p80 = 3_i128.pow(80);
    assert_eq!(root(&dimless(p80, 1), 80).unwrap(), dimless(3, 1));
    assert_eq!(root(&dimless(p80, 1), 40).unwrap(), dimless(9, 1));
    assert!(root(&dimless(p80 - 1, 1), 80).is_err());
    assert_eq!(root(&dimless(7, 1), 1).unwrap(), dimless(7, 1));
}
