//! Checks of the fixture files themselves: the files hold every function of the plan, the
//! value rows have a bound and the error rows have none, the hard cases of `PLAN.md` have
//! rows, and the replay helper accepts the oracle values and rejects wrong results (the
//! oracle replays itself; the `should_panic` tests give the helper broken results).

mod common;

use std::collections::HashMap;

use common::{Out, Row, exact_rows, rows};
use ricemath_units_glue::algebra::factor_value;
use ricemath_units_glue::{Error, Float};

const FLOAT_PLAN: [&str; 5] = [
    "convert",
    "convert_slice",
    "convert_text",
    "converter",
    "factor_value",
];

const EXACT_PLAN: [&str; 14] = [
    "arguments",
    "check_argument",
    "conversion",
    "convert_exact",
    "find_argument",
    "find_prefix",
    "find_unit",
    "format_base",
    "parse_unit",
    "power",
    "product",
    "quotient",
    "root",
    "symbol_of",
];

fn names(all: Vec<Row>) -> Vec<String> {
    let mut v: Vec<String> = all.into_iter().map(|r| r.function).collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn the_files_hold_the_plan() {
    assert_eq!(names(rows::<f64>()), FLOAT_PLAN, "values.tsv");
    assert_eq!(names(rows::<f32>()), FLOAT_PLAN, "values_f32.tsv");
    assert_eq!(names(exact_rows()), EXACT_PLAN, "exact.tsv");
}

#[test]
fn value_rows_have_a_bound_and_error_rows_have_none() {
    for r in rows::<f64>().iter().chain(&rows::<f32>()) {
        if r.error.is_none() {
            assert!((0.5..=8.0).contains(&r.k), "{r:?}");
            assert!(r.scale >= r.o.abs() * (1.0 - 1e-15), "{r:?}");
        } else {
            assert!(r.o.is_nan() && r.k.is_nan() && r.x.is_none(), "{r:?}");
        }
    }
    for r in exact_rows() {
        assert_eq!(r.error.is_none(), !r.expected.is_empty(), "{r:?}");
    }
}

fn has(all: &[Row], function: &str, test: impl Fn(&Row) -> bool) -> bool {
    all.iter().any(|r| r.function == function && test(r))
}

fn err(r: &Row, code: &str) -> bool {
    r.error.as_deref() == Some(code)
}

/// The hard cases of `PLAN.md` have rows.
#[test]
fn the_hard_cases_have_rows() {
    let ex = exact_rows();
    assert!(has(&ex, "parse_unit", |r| err(r, "AffineInCompound@15")));
    assert!(has(&ex, "parse_unit", |r| r.text
        == "BTU_IT/(h*ft^2*delta_degF)"
        && r.error.is_none()));
    assert!(has(&ex, "parse_unit", |r| err(r, "Syntax@8")));
    assert!(has(&ex, "find_unit", |r| r.text == "mkg"
        && err(r, "PrefixNotAllowed@0")));
    assert!(has(&ex, "find_unit", |r| r.text == "\u{b5}m"
        && r.error.is_none()));
    assert!(has(&ex, "power", |r| err(r, "NoValue")));
    assert!(has(&ex, "conversion", |r| r.text == "degC,K deg"
        && err(r, "NoValue")));
    assert!(has(&ex, "conversion", |r| r.expected == "5/9;0;32/1"));
    for all in [rows::<f64>(), rows::<f32>()] {
        assert!(has(&all, "convert", |r| r.text == "degF,degC"
            && r.o.to_bits() == 0
            && r.error.is_none()));
        assert!(has(&all, "convert", |r| err(r, "DimensionMismatch")));
        assert!(has(&all, "convert", |r| err(r, "NoValue")));
        assert!(has(&all, "convert_slice", |r| err(
            r,
            "InvalidInput:values"
        )));
        assert!(has(&all, "convert", |r| r.k > 4.0));
    }
    let f32_rows = rows::<f32>();
    assert!(has(&f32_rows, "factor_value", |r| err(r, "NoValue")));
    assert!(has(&f32_rows, "convert", |r| r.text == "n|m^4 c|m,m^5"
        && err(r, "NoValue")));
}

/// The oracle replays itself: a lookup of the fixture values passes every row of `convert`
/// (f64 and f32) and of `parse_unit`.
#[test]
fn the_oracle_replays() {
    fn table<T: Float>() -> HashMap<(u64, String), Result<f64, String>> {
        rows::<T>()
            .into_iter()
            .filter(|r| r.function == "convert")
            .map(|r| {
                let key = (
                    r.value.map_or(0, |v| T::from_f64(v).to_f64().to_bits()),
                    r.text.clone(),
                );
                (key, r.error.clone().map_or(Ok(r.o), Err))
            })
            .collect()
    }
    fn run<T: Float>() -> common::Report {
        let t = table::<T>();
        common::replay::<T, _>("convert", move |v, s| {
            let key = (v.map_or(0, |v| v.to_f64().to_bits()), s.to_string());
            match t.get(&key) {
                Some(Ok(o)) => Ok(Out::Value(T::from_f64(*o))),
                Some(Err(c)) => Err(error_of(c)),
                None => Err(Error::NoValue { reason: "no row" }),
            }
        })
    }
    assert_eq!(run::<f64>().counts(), (452, 111, 327));
    assert_eq!(run::<f32>().counts(), (452, 120, 325));
    let parsed: HashMap<String, Result<String, String>> = exact_rows()
        .into_iter()
        .filter(|r| r.function == "parse_unit")
        .map(|r| {
            (
                r.text.clone(),
                r.error.clone().map_or(Ok(r.expected.clone()), Err),
            )
        })
        .collect();
    let report = common::replay::<f64, _>("parse_unit", |_, s| match parsed.get(s) {
        Some(Ok(v)) => Ok(Out::Text(v.clone())),
        Some(Err(c)) => Err(error_of(c)),
        None => Err(Error::NoValue { reason: "no row" }),
    });
    assert_eq!(report.counts(), (112, 41, 70));
}

/// The error of a fixture code (for the self-replay).
fn error_of(c: &str) -> Error {
    let at = |p: &str| p.parse().unwrap();
    if let Some(name) = c.strip_prefix("InvalidInput:") {
        let name: &'static str = Box::leak(name.to_string().into_boxed_str());
        return Error::InvalidInput {
            name,
            reason: "fixture",
        };
    }
    let (kind, pos) = c.split_once('@').unwrap_or((c, "0"));
    match kind {
        "Syntax" => Error::Syntax {
            position: at(pos),
            reason: "fixture",
        },
        "UnknownUnit" => Error::UnknownUnit { position: at(pos) },
        "PrefixNotAllowed" => Error::PrefixNotAllowed { position: at(pos) },
        "AffineInCompound" => Error::AffineInCompound { position: at(pos) },
        "DimensionMismatch" => Error::DimensionMismatch {
            from: ricemath_units_glue::Dimension::LENGTH,
            to: ricemath_units_glue::Dimension::TIME,
        },
        _ => Error::NoValue { reason: "fixture" },
    }
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_one_ulp_off() {
    common::replay::<f64, _>("factor_value", |_, s| {
        factor_value::<f64>(&common::unit_of(s))
            .map(|v| Out::Value(f64::from_bits(v.to_bits() + 1)))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_f32_value_off_by_a_small_factor() {
    common::replay::<f32, _>("factor_value", |_, s| {
        factor_value::<f32>(&common::unit_of(s)).map(|v| Out::Value(v * (1.0 + 4e-7)))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_error_code() {
    common::replay::<f64, _>("power", |_, _| Err(Error::NoValue { reason: "x" }));
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_exact_text() {
    common::replay::<f64, _>("product", |_, s| {
        let (a, b) = common::pair(s);
        ricemath_units_glue::algebra::quotient(&common::unit_of(a), &common::unit_of(b))
            .map(|u| Out::Text(common::unit_text(&u)))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_position() {
    let parsed: HashMap<String, Result<String, String>> = exact_rows()
        .into_iter()
        .filter(|r| r.function == "parse_unit")
        .map(|r| {
            (
                r.text.clone(),
                r.error.clone().map_or(Ok(r.expected.clone()), Err),
            )
        })
        .collect();
    common::replay::<f64, _>("parse_unit", |_, s| match parsed.get(s) {
        Some(Ok(v)) => Ok(Out::Text(v.clone())),
        _ => Err(Error::Syntax {
            position: 999,
            reason: "x",
        }),
    });
}
