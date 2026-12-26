//! Tests of `whole_task`: the worked examples, the same bits as the direct calls, and bad input.

use ricemath_units_glue::uncertain::{Measured, convert_text_u};
use ricemath_units_glue::whole_task::{TableSummary, convert_table, convert_table_u};
use ricemath_units_glue::{Dimension, Error, convert_text};

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * b.abs().max(1e-300)
}

#[test]
fn example_lengths() {
    // Given three lengths, when converted to m, then 0.3048, 0.9144, 2.5 and 3 converted.
    let mut out = [0.0_f64; 3];
    let mut errors = [None; 3];
    let s = convert_table(
        &[12.0, 3.0, 250.0],
        &["in", "ft", "cm"],
        "m",
        &mut out,
        &mut errors,
    )
    .expect("table");
    assert_eq!((s.converted, s.failed, s.first_failed), (3, 0, None));
    assert_eq!(s.dimension, Dimension::LENGTH);
    for (got, want) in out.iter().zip([0.3048, 0.9144, 2.5]) {
        assert!(close(*got, want), "{got} {want}");
    }
    assert!(errors.iter().all(Option::is_none));
}

#[test]
fn example_bad_rows() {
    // Given two bad rows, when converted, then the others have results and the summary places them.
    let mut out = [0.0_f64; 4];
    let mut errors = [None; 4];
    let s = convert_table(
        &[68.0, 1.0, 2.0, 300.0],
        &["degF", "kg", "xyz", "K"],
        "K",
        &mut out,
        &mut errors,
    )
    .expect("table");
    assert_eq!((s.converted, s.failed, s.first_failed), (2, 2, Some(1)));
    assert_eq!(s.dimension, Dimension::TEMPERATURE);
    assert!(close(out[0], 293.15));
    assert!(out[1].is_nan() && out[2].is_nan());
    assert!(close(out[3], 300.0));
    assert!(matches!(errors[1], Some(Error::DimensionMismatch { .. })));
    assert!(matches!(errors[2], Some(Error::UnknownUnit { .. })));
    assert!(errors[0].is_none() && errors[3].is_none());
}

#[test]
fn same_bits_as_direct_call() {
    let values = [1.5_f64, -40.0, 1e6, 0.0];
    let units = ["mi", "degF", "mi", "mi"];
    let mut out = [0.0; 4];
    let mut errors = [None; 4];
    convert_table(&values, &units, "km", &mut out, &mut errors).ok();
    // the second row is a mismatch: degF to km
    assert!(errors[1].is_some());
    for i in [0, 2, 3] {
        let want = convert_text(values[i], units[i], "km").expect("direct");
        assert_eq!(out[i].to_bits(), want.to_bits());
    }
    let mut out32 = [0.0_f32; 2];
    let mut e2 = [None; 2];
    convert_table(&[1.5_f32, 7.0], &["ft", "ft"], "m", &mut out32, &mut e2).expect("f32");
    assert_eq!(
        out32[0].to_bits(),
        convert_text(1.5_f32, "ft", "m").expect("d").to_bits()
    );
}

#[test]
fn temperature_offsets() {
    let mut out = [0.0_f64; 2];
    let mut errors = [None; 2];
    convert_table(
        &[32.0, 100.0],
        &["degF", "degC"],
        "degC",
        &mut out,
        &mut errors,
    )
    .expect("t");
    assert_eq!(
        out[0].to_bits(),
        convert_text(32.0_f64, "degF", "degC").expect("d").to_bits()
    );
    assert_eq!(out[1].to_bits(), 100.0_f64.to_bits());
}

#[test]
fn empty_table() {
    let s = convert_table::<f64>(&[], &[], "m", &mut [], &mut []).expect("empty");
    assert_eq!(
        s,
        TableSummary {
            converted: 0,
            failed: 0,
            first_failed: None,
            dimension: Dimension::LENGTH
        }
    );
}

#[test]
fn whole_call_errors() {
    let mut out = [0.0_f64; 2];
    let mut errors = [None; 2];
    let v = [1.0, 2.0];
    let name = |r: Result<TableSummary, Error>| match r {
        Err(Error::InvalidInput { name, reason }) => (name, reason),
        other => panic!("{other:?}"),
    };
    let reason = "must have the length of values";
    assert_eq!(
        name(convert_table(&v, &["m"], "m", &mut out, &mut errors)),
        ("from_units", reason)
    );
    assert_eq!(
        name(convert_table(
            &v,
            &["m", "m"],
            "m",
            &mut out[..1],
            &mut errors
        )),
        ("out", reason)
    );
    assert_eq!(
        name(convert_table(
            &v,
            &["m", "m"],
            "m",
            &mut out,
            &mut errors[..1]
        )),
        ("errors", reason)
    );
    assert!(matches!(
        convert_table(&v, &["m", "m"], "xyz", &mut out, &mut errors),
        Err(Error::UnknownUnit { .. })
    ));
    assert!(matches!(
        convert_table(&v, &["m", "m"], "", &mut out, &mut errors),
        Err(Error::Syntax { .. })
    ));
}

#[test]
fn non_finite_values_are_row_errors() {
    let v = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 1.0];
    let mut out = [0.0_f64; 4];
    let mut errors = [None; 4];
    let s = convert_table(&v, &["m"; 4], "km", &mut out, &mut errors).expect("table");
    assert_eq!((s.converted, s.failed, s.first_failed), (1, 3, Some(0)));
    for e in &errors[..3] {
        assert!(matches!(e, Some(Error::InvalidInput { name: "value", .. })));
    }
}

#[test]
fn measured_rows() {
    let m = |v: f64, s: f64| Measured::new(v, s).expect("measured");
    let values = [m(1.0, 0.5), m(2.0, 0.1), m(f64::NAN, 0.0), m(32.0, 1.8)];
    let units = ["km", "kg", "km", "degF"];
    let mut out = [m(0.0, 0.0); 4];
    let mut errors = [None; 4];
    let s = convert_table_u(&values, &units, "m", &mut out, &mut errors).expect("table");
    assert_eq!((s.converted, s.failed, s.first_failed), (1, 3, Some(1)));
    let want = convert_text_u(values[0], "km", "m").expect("direct");
    assert_eq!(out[0].value().to_bits(), want.value().to_bits());
    assert_eq!(out[0].std_dev().to_bits(), want.std_dev().to_bits());
    assert!(out[1].value().is_nan() && out[2].value().is_nan());
    // the offset is never added to the standard deviation
    let mut o2 = [m(0.0, 0.0)];
    let mut e2 = [None];
    convert_table_u(&[m(32.0, 1.8)], &["degF"], "degC", &mut o2, &mut e2).expect("t");
    assert!(close(o2[0].std_dev(), 1.0));
    // length errors name the argument
    assert!(matches!(
        convert_table_u(&values, &units[..1], "m", &mut out, &mut errors),
        Err(Error::InvalidInput {
            name: "from_units",
            ..
        })
    ));
}
