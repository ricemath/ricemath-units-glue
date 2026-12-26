//! Tests of the conversion of a value with its standard deviation.
use ricemath_units_glue::uncertain::{Measured, convert_text_u, convert_u};
use ricemath_units_glue::{Error, Unit, convert, converter, parse_unit};

fn unit(s: &str) -> Unit {
    parse_unit(s).unwrap()
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 4.0 * f64::EPSILON * b.abs().max(1e-300)
}

#[test]
fn degf_to_degc_never_adds_offset() {
    // Given 68 degF with std_dev 1.8, when converted to degC, then 20 with std_dev 1.
    let r = convert_u(
        Measured::new(68.0_f64, 1.8).unwrap(),
        &unit("degF"),
        &unit("degC"),
    )
    .unwrap();
    assert!(close(r.value(), 20.0));
    assert!(close(r.std_dev(), 1.0));
}

#[test]
fn degc_to_k_keeps_std_dev() {
    // Exact: 25 degC is 298.15 K, and the std_dev 0.3 stays 0.3.
    let r = convert_u(
        Measured::new(25.0_f64, 0.3).unwrap(),
        &unit("degC"),
        &unit("K"),
    )
    .unwrap();
    assert!(close(r.value(), 298.15));
    assert!(close(r.std_dev(), 0.3));
}

#[test]
fn kmh_to_ms_is_exact_fraction() {
    // Exact: 36 km/h is 10 m/s; the factor is 5/18, so std_dev 1.8 gives 0.5.
    let r = convert_text_u(Measured::new(36.0_f64, 1.8).unwrap(), "km/h", "m/s").unwrap();
    assert!(close(r.value(), 10.0));
    assert!(close(r.std_dev(), 0.5));
}

#[test]
fn pi_unit_uses_the_rounded_ratio_with_pi() {
    // Exact: 180 deg is pi rad, so std_dev 18 deg is pi / 10 rad.
    let r = convert_text_u(Measured::new(180.0_f64, 18.0).unwrap(), "deg", "rad").unwrap();
    let c = convert(
        180.0_f64,
        &parse_unit("deg").unwrap(),
        &parse_unit("rad").unwrap(),
    )
    .unwrap();
    assert_eq!(r.value().to_bits(), c.to_bits());
    assert!((r.std_dev() - core::f64::consts::PI / 10.0).abs() < 1e-14);
}

#[test]
fn zero_std_dev_keeps_plain_bits() {
    // Given std_dev 0, when converted, then the value has the plain bits and std_dev is 0.
    for (v, a, b) in [
        (68.0_f64, "degF", "degC"),
        (0.1, "km", "m"),
        (-3.3, "degC", "K"),
    ] {
        let (f, t) = (unit(a), unit(b));
        let r = convert_u(Measured::exact(v), &f, &t).unwrap();
        assert_eq!(r.value().to_bits(), convert(v, &f, &t).unwrap().to_bits());
        assert_eq!(r.std_dev().to_bits(), 0.0_f64.to_bits());
    }
    let r = convert_u(Measured::exact(1.5_f32), &unit("km"), &unit("m")).unwrap();
    assert_eq!(
        r.value().to_bits(),
        convert(1.5_f32, &unit("km"), &unit("m")).unwrap().to_bits()
    );
}

#[test]
fn round_trip_restores_std_dev() {
    let m = Measured::new(12.5_f64, 0.7).unwrap();
    let there = convert_u(m, &unit("degF"), &unit("degC")).unwrap();
    let back = convert_u(there, &unit("degC"), &unit("degF")).unwrap();
    assert!(close(back.std_dev(), 0.7) && (back.value() - 12.5).abs() < 1e-12);
}

#[test]
fn apply_u_matches_convert_u() {
    let (f, t) = (unit("degF"), unit("degC"));
    let m = Measured::new(50.0_f64, 2.0).unwrap();
    assert_eq!(
        converter::<f64>(&f, &t).unwrap().apply_u(m).unwrap(),
        convert_u(m, &f, &t).unwrap()
    );
}

#[test]
fn bad_std_dev_names_std_dev() {
    for bad in [-1.0_f64, f64::INFINITY, f64::NAN, f64::NEG_INFINITY] {
        assert!(matches!(
            Measured::new(1.0, bad).map_err(Error::from),
            Err(Error::InvalidInput {
                name: "std_dev",
                ..
            })
        ));
    }
    assert_eq!(
        convert_text_u(Measured::new(1.0_f64, -0.0).unwrap(), "m", "m")
            .unwrap()
            .std_dev()
            .to_bits(),
        0.0_f64.to_bits()
    );
}

#[test]
fn different_dimensions_are_an_error() {
    let r = convert_u(Measured::exact(1.0_f64), &unit("m"), &unit("s"));
    assert!(matches!(r, Err(Error::DimensionMismatch { .. })));
}

#[test]
fn std_dev_overflow_is_an_error_not_infinity() {
    // The value 1 stays finite; std_dev * 1000 overflows.
    let m = Measured::new(1.0_f64, f64::MAX / 10.0).unwrap();
    let r = convert_u(m, &unit("km"), &unit("m"));
    assert!(matches!(
        r,
        Err(Error::InvalidInput {
            name: "std_dev",
            ..
        })
    ));
}

#[test]
fn bad_value_is_an_error() {
    let r = convert_u(Measured::exact(f64::NAN), &unit("m"), &unit("m"));
    assert!(matches!(r, Err(Error::InvalidInput { name: "value", .. })));
}
