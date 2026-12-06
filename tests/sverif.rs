//! SVERIF checks: the fresh oracle points of `tests/sverif/generated/fresh_points.tsv` (route O,
//! made by `tools/sverif/fresh_points.py`) and the edge cases and properties of `docs/sverif/dod.md`.

mod common;

use common::{Out, unit_of};
use ricemath_units_glue::algebra::factor_value;
use ricemath_units_glue::batch::{convert_slice, converter};
use ricemath_units_glue::convert::convert;
use ricemath_units_glue::{Error, Float};

struct Point {
    function: String,
    value: f64,
    from: String,
    to: String,
    o: f64,
    scale: f64,
    k: f64,
}

fn points() -> Vec<Point> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let text = std::fs::read_to_string(path).unwrap();
    let num = |s: &str| s.parse::<f64>().unwrap_or(f64::NAN);
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 8, "bad row {l:?}");
            Point {
                function: f[0].to_string(),
                value: num(f[1]),
                from: f[2].to_string(),
                to: f[3].to_string(),
                o: num(f[4]),
                scale: num(f[5]),
                k: num(f[6]),
            }
        })
        .collect()
}

fn bound<T: Float>(p: &Point) -> f64 {
    p.k * (T::EPSILON.to_f64() * p.scale + T::MIN_POSITIVE.to_f64())
}

fn check<T: Float>(name: &str) {
    let mut n = 0;
    for p in points().iter().filter(|p| p.function == name) {
        n += 1;
        let (a, b) = (unit_of(&p.from), unit_of(&p.to));
        let v = T::from_f64(p.value);
        let y1 = convert(v, &a, &b).unwrap().to_f64();
        let y2 = converter::<T>(&a, &b).unwrap().apply(v).unwrap().to_f64();
        let mut s = [v];
        convert_slice(&mut s, &a, &b).unwrap();
        let y3 = s[0].to_f64();
        for y in [y1, y2, y3] {
            assert!(
                (y - p.o).abs() <= bound::<T>(p),
                "{name} {} {}->{}: got {y:e}, oracle {:e}",
                p.value,
                p.from,
                p.to,
                p.o
            );
        }
    }
    assert!(n >= 5, "{name}: only {n} fresh rows");
}

#[test]
fn fresh_convert_f64() {
    check::<f64>("convert");
}

#[test]
fn fresh_convert_f32() {
    check::<f32>("convert_f32");
}

#[test]
fn fresh_factor_value() {
    let mut n = 0;
    for p in points().iter().filter(|p| p.function == "factor_value") {
        n += 1;
        let u = unit_of(&p.from);
        let y = factor_value::<f64>(&u).unwrap();
        assert!(
            (y - p.o).abs() <= bound::<f64>(p),
            "{}: got {y:e}, oracle {:e}",
            p.from,
            p.o
        );
        let y32 = factor_value::<f32>(&u).unwrap().to_f64();
        assert!(
            (y32 - p.o).abs() <= bound::<f32>(p),
            "{} f32: got {y32:e}, oracle {:e}",
            p.from,
            p.o
        );
    }
    assert_eq!(n, 4);
}

#[test]
fn common_replay_still_passes() {
    let r = common::replay::<f64, _>("factor_value", |_, s| {
        factor_value::<f64>(&unit_of(s)).map(Out::Value)
    });
    assert_eq!(r.counts().0, 98);
}

#[test]
fn invalid_value_and_mismatch_codes() {
    let (m, ft, kg) = (unit_of("m"), unit_of("ft"), unit_of("kg"));
    for v in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            common::code(&convert(v, &m, &ft).unwrap_err()),
            "InvalidInput:value"
        );
    }
    assert_eq!(
        common::code(&convert(1.0, &m, &kg).unwrap_err()),
        "DimensionMismatch"
    );
    assert!(matches!(
        convert(1.0e308, &m, &ft),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn zero_points_are_exact() {
    let r = convert(32.0, &unit_of("degF"), &unit_of("degC")).unwrap();
    assert_eq!(r, 0.0);
    let k = convert(0.0, &unit_of("degC"), &unit_of("K")).unwrap();
    assert!((k - 273.15).abs() <= 4.0 * f64::EPSILON * 273.15);
}

#[test]
fn round_trip_within_bound() {
    let (m, ft) = (unit_of("m"), unit_of("ft"));
    for v in [7.3, -183.77, 1e-30, 2.5e300] {
        let back = convert(convert(v, &m, &ft).unwrap(), &ft, &m).unwrap();
        assert!(
            (back - v).abs() <= 16.0 * f64::EPSILON * v.abs(),
            "{v}: {back}"
        );
    }
}
