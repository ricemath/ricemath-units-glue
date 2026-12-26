//! Scalar conversion fixture replays (routes O and X) and route P properties.
mod common;

use common::Out;
use ricemath_units_glue::convert::{convert, convert_exact};
use ricemath_units_glue::{Error, Float, Fraction, rational};

const LINEAR_PAIRS: [(&str, &str); 4] = [("m", "ft"), ("psi", "Pa"), ("BTU_IT", "J"), ("gal", "L")];
const VALUES: [f64; 4] = [0.1, 1.0, 1234.5678, -2.5];

#[test]
fn convert_replays_f64() {
    let r = common::replay::<f64, _>("convert", |v, s| {
        let (a, b) = common::pair(s);
        convert(v.unwrap(), &common::unit_of(a), &common::unit_of(b)).map(Out::Value)
    });
    assert_eq!(r.counts(), (452, 111, 327));
}

#[test]
fn convert_replays_f32() {
    let r = common::replay::<f32, _>("convert", |v, s| {
        let (a, b) = common::pair(s);
        convert(v.unwrap(), &common::unit_of(a), &common::unit_of(b)).map(Out::Value)
    });
    assert_eq!(r.counts(), (452, 120, 325));
}

#[test]
fn convert_exact_replays() {
    let r = common::replay::<f64, _>("convert_exact", |_, s| {
        let a = common::args(s);
        let (num, den) = a[0].split_once('/').unwrap();
        let v = rational::new(num.parse().unwrap(), den.parse().unwrap()).unwrap();
        convert_exact(v, &common::unit_of(a[1]), &common::unit_of(a[2]))
            .map(|r| Out::Text(common::fraction_text(r)))
    });
    assert_eq!(r.counts(), (16, 3, 0));
}

/// Route P: linear conversions round trip within two epsilons of the input.
#[test]
fn linear_round_trips() {
    for (a, b) in LINEAR_PAIRS {
        let (a, b) = (common::unit_of(a), common::unit_of(b));
        for x in VALUES {
            let y = convert(convert(x, &a, &b).unwrap(), &b, &a).unwrap();
            assert!(
                (y - x).abs() <= 2.0 * f64::EPSILON * x.abs(),
                "{x}: {a:?} {b:?}"
            );
        }
    }
}

fn zero_points<T: Float>() {
    for (x, from) in [(32.0, "degF"), (273.15, "K")] {
        let y = convert(
            T::from_f64(x),
            &common::unit_of(from),
            &common::unit_of("degC"),
        )
        .unwrap()
        .to_f64();
        assert!(y.to_bits() == 0.0_f64.to_bits() || y.to_bits() == (-0.0_f64).to_bits());
    }
}

/// Route P: both floating types produce exact zero at the rounded zero point.
#[test]
fn temperature_zero_points() {
    zero_points::<f64>();
    zero_points::<f32>();
}

fn identities<T: Float>() {
    for symbol in ["m", "psi", "degF", "degC", "deg"] {
        let u = common::unit_of(symbol);
        for x in VALUES.into_iter().chain([0.0, -0.0]) {
            let x = T::from_f64(x);
            let y = convert(x, &u, &u).unwrap();
            assert_eq!(y.to_f64().to_bits(), x.to_f64().to_bits(), "{symbol}");
        }
    }
}

/// Route P: converting a unit to itself preserves each value's bits.
#[test]
fn same_unit_preserves_bits() {
    identities::<f64>();
    identities::<f32>();
}

/// The exact binary value of the normal test inputs, including their sign.
fn rational_input(x: f64) -> Fraction {
    let bits = x.to_bits();
    let mantissa = i128::from((bits & ((1_u64 << 52) - 1)) | (1_u64 << 52));
    let exponent = i32::try_from((bits >> 52) & 0x7ff).unwrap() - 1023 - 52;
    let mantissa = if x < 0.0 { -mantissa } else { mantissa };
    if exponent < 0 {
        rational::new(mantissa, 1_i128 << exponent.unsigned_abs()).unwrap()
    } else {
        rational::from_int(mantissa << exponent.unsigned_abs()).unwrap()
    }
}

/// Route P: float conversions agree with the rounded exact conversion of the same input.
#[test]
fn float_agrees_with_exact() {
    for (a, b) in LINEAR_PAIRS {
        let (a, b) = (common::unit_of(a), common::unit_of(b));
        for x in VALUES {
            let exact = convert_exact(rational_input(x), &a, &b)
                .unwrap()
                .to_float::<f64>()
                .unwrap();
            let y = convert(x, &a, &b).unwrap();
            assert!((y - exact).abs() <= 4.0 * f64::EPSILON * exact.abs());
        }
    }
}

/// Input validation precedes the dimension check, and pi conversions are never exact rationals.
#[test]
fn error_precedence_and_exact_pi() {
    let (m, s) = (common::unit_of("m"), common::unit_of("s"));
    assert!(matches!(
        convert(f64::NAN, &m, &s),
        Err(Error::InvalidInput { name: "value", .. })
    ));
    assert!(matches!(
        convert(1.0, &m, &s),
        Err(Error::DimensionMismatch { .. })
    ));
    assert!(matches!(
        convert_exact(Fraction::ONE, &m, &s),
        Err(Error::DimensionMismatch { .. })
    ));
    assert!(matches!(
        convert_exact(
            Fraction::ZERO,
            &common::unit_of("deg"),
            &common::unit_of("rad")
        ),
        Err(Error::NoValue { .. })
    ));
}
