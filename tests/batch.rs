//! Batch conversion fixture replays (routes O and X) and properties (route P).
mod common;
use common::Out;
use ricemath_units_glue::batch::{Converter, convert_slice, converter};
use ricemath_units_glue::{Error, Float};

fn converter_replay<T: Float>() -> common::Report {
    common::replay::<T, _>("converter", |v, s| {
        let (a, b) = common::pair(s);
        converter::<T>(&common::unit_of(a), &common::unit_of(b))
            .and_then(|c| c.apply(v.unwrap()))
            .map(Out::Value)
    })
}

fn slice_replay<T: Float>() -> common::Report {
    common::replay::<T, _>("convert_slice", |v, s| {
        let (a, b) = common::pair(s);
        let mut x = [v.unwrap()];
        convert_slice(&mut x, &common::unit_of(a), &common::unit_of(b)).map(|()| Out::Value(x[0]))
    })
}

#[test]
fn converter_replays_f64() {
    assert_eq!(converter_replay::<f64>().counts(), (448, 107, 327));
}

#[test]
fn converter_replays_f32() {
    assert_eq!(converter_replay::<f32>().counts(), (446, 114, 325));
}

#[test]
fn convert_slice_replays_f64() {
    assert_eq!(slice_replay::<f64>().counts(), (452, 111, 327));
}

#[test]
fn convert_slice_replays_f32() {
    assert_eq!(slice_replay::<f32>().counts(), (452, 120, 325));
}

fn slice_matches_apply<T: Float>() {
    for (a, b) in [("degF", "degC"), ("psi", "Pa"), ("deg", "rad")] {
        let (from, to) = (common::unit_of(a), common::unit_of(b));
        let c: Converter<T> = converter(&from, &to).unwrap();
        let original = [0.0, 1.0, 32.0, 100.0, -40.0].map(T::from_f64);
        let mut values = original;
        convert_slice(&mut values, &from, &to).unwrap();
        for (actual, input) in values.iter().zip(original) {
            assert_eq!(
                actual.to_f64().to_bits(),
                c.apply(input).unwrap().to_f64().to_bits(),
                "{a} to {b}: {input}"
            );
        }
    }
}

/// Given affine, linear and angle conversions, slices match repeated apply bit for bit.
#[test]
fn slices_match_apply_both_types() {
    slice_matches_apply::<f64>();
    slice_matches_apply::<f32>();
}

fn invalid_values_leave_slice<T: Float>() {
    let (from, to) = (common::unit_of("m"), common::unit_of("ft"));
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut values = [T::ONE, T::from_f64(bad), T::from_f64(2.0)];
        let before = values.map(|x| x.to_f64().to_bits());
        assert!(matches!(
            convert_slice(&mut values, &from, &to),
            Err(Error::InvalidInput { name: "values", .. })
        ));
        assert_eq!(values.map(|x| x.to_f64().to_bits()), before);
        // Input validation precedes even a dimension mismatch.
        assert!(matches!(
            convert_slice(&mut values, &from, &common::unit_of("s")),
            Err(Error::InvalidInput { name: "values", .. })
        ));
    }
    let mut values = [T::ONE, T::MAX];
    let before = values.map(|x| x.to_f64().to_bits());
    assert!(matches!(
        convert_slice(&mut values, &from, &to),
        Err(Error::NoValue { .. })
    ));
    assert_eq!(values.map(|x| x.to_f64().to_bits()), before);
}

/// Given nonfinite inputs or a late overflow, an error preserves every input bit.
#[test]
fn errors_preserve_slices_both_types() {
    invalid_values_leave_slice::<f64>();
    invalid_values_leave_slice::<f32>();
    let mut values = [1.0, 1.7e308];
    let before = values.map(f64::to_bits);
    assert!(matches!(
        convert_slice(&mut values, &common::unit_of("m"), &common::unit_of("ft")),
        Err(Error::NoValue { .. })
    ));
    assert_eq!(values.map(f64::to_bits), before);
}

/// Given an empty slice, valid units succeed and incompatible units still fail.
#[test]
fn empty_slice_checks_conversion() {
    let mut values: [f64; 0] = [];
    assert_eq!(
        convert_slice(
            &mut values,
            &common::unit_of("degF"),
            &common::unit_of("degC")
        ),
        Ok(())
    );
    assert!(matches!(
        convert_slice(&mut values, &common::unit_of("m"), &common::unit_of("s")),
        Err(Error::DimensionMismatch { .. })
    ));
}

/// Given Fahrenheit to Celsius, coefficients are rounded once and zero maps to exact zero.
#[test]
fn coefficients_and_apply_validation() {
    let c = converter::<f64>(&common::unit_of("degF"), &common::unit_of("degC")).unwrap();
    assert_eq!(c.ratio().to_bits(), (5.0_f64 / 9.0).to_bits());
    assert_eq!(c.zero().to_bits(), 32.0_f64.to_bits());
    assert_eq!(c.apply(c.zero()).unwrap().to_bits(), 0.0_f64.to_bits());
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            c.apply(bad),
            Err(Error::InvalidInput { name: "value", .. })
        ));
    }
    let mut values = [1.0, 2.0];
    let before = values.map(f64::to_bits);
    assert!(matches!(
        convert_slice(&mut values, &common::unit_of("m"), &common::unit_of("s")),
        Err(Error::DimensionMismatch { .. })
    ));
    assert_eq!(values.map(f64::to_bits), before);
}

/// Given invalid coefficients, construction fails before apply can check a nonfinite value.
#[test]
fn construction_errors_precede_apply_validation() {
    let (from, to) = (common::unit_of("Q|m"), common::unit_of("q|m"));
    for value in [f64::NAN, f64::INFINITY] {
        assert!(matches!(
            converter::<f64>(&from, &to).and_then(|c| c.apply(value)),
            Err(Error::NoValue { .. })
        ));
    }
    for (a, b) in [("Q|m", "q|m"), ("n|m^4 c|m", "m^5")] {
        for value in [f32::NAN, f32::NEG_INFINITY] {
            assert!(matches!(
                converter::<f32>(&common::unit_of(a), &common::unit_of(b))
                    .and_then(|c| c.apply(value)),
                Err(Error::NoValue { .. })
            ));
        }
    }
}
