//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! `{:?}` of a float is the shortest text that gives the same bits. The gate runs this test on x86-64 and on
//! ARM64, so the file also proves the same bits on both. After a wanted change run it with `WRITE_PINS=1`.
// not here: error_kind: C boundary only, the Rust `Error` enum is pinned through its Debug text
// not here: error_kind_name: C boundary only, a text of the `Error` kind
// not here: version: C boundary only, a text of the crate version
// not here: bulk_find: C boundary only, `BULK_FUNCTIONS` is pinned below
// not here: bulk_shape: C boundary only, `BULK_FUNCTIONS` is pinned below
// not here: stats_merge: C boundary only, `merge_statistics` is the Rust function
// not here: summary_init: C boundary only, `RunningSummary` of the shared number crate
// not here: summary_count: C boundary only, `RunningSummary` of the shared number crate
// not here: summary_failed: C boundary only, `RunningSummary` of the shared number crate
// not here: summary_min: C boundary only, `RunningSummary` of the shared number crate
// not here: summary_max: C boundary only, `RunningSummary` of the shared number crate
// not here: summary_mean: C boundary only, `RunningSummary` of the shared number crate
// not here: summary_std_dev: C boundary only, `RunningSummary` of the shared number crate
// not here: summary_merge: C boundary only, `RunningSummary` of the shared number crate

use core::fmt::Debug;
use ricemath_units_glue::bulk::{BULK_FUNCTIONS, call_batch, call_batch_f32};
use ricemath_units_glue::*;
use std::collections::BTreeMap;

/// The call as text, and its result. A buffer that the call fills is a part of the result.
macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}

fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

fn u(symbol: &str) -> Unit {
    parse_unit(symbol).unwrap()
}

fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// The calls of `old` that are absent or have another result in `new`. A new call is not a change.
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

fn first_calls() -> Vec<(&'static str, String)> {
    pins! {
        product(&u("m"), &u("kg"));
        product(&u("km"), &u("mm"));
        quotient(&u("m"), &u("s"));
        quotient(&u("lbf"), &u("in^2"));
        power(&u("ft"), 3);
        power(&u("s"), -2);
        root(&u("m^2"), 2);
        root(&u("ft^3"), 3);
        factor_value::<f64>(&u("ft"));
        factor_value::<f64>(&u("psi"));
        factor_value::<f32>(&u("mi"));
        conversion(&u("ft"), &u("m"));
        conversion(&u("degF"), &u("K"));
        conversion(&u("m"), &u("s"));
        convert(310.7_f64, &u("ft"), &u("m"));
        convert(-45.3_f64, &u("degC"), &u("degF"));
        convert(0.37_f32, &u("psi"), &u("kPa"));
        convert_exact(Fraction::new(7, 3).unwrap(), &u("ft"), &u("in"));
        convert_text(12.34_f64, "mi/h", "m/s");
        convert_text(98.6_f32, "degF", "degC");
        convert_text(1.0_f64, "m", "s");
    }
    .to_vec()
}

fn other_calls() -> Vec<(&'static str, String)> {
    let mut buffer = [0_u8; 64];
    let mut values = [310.7_f64, -45.3, 0.123];
    let _ = convert_slice(&mut values, &u("ft"), &u("m"));
    let converter64 = converter::<f64>(&u("degF"), &u("K")).unwrap();
    let converter32 = converter::<f32>(&u("ft"), &u("m")).unwrap();
    pins! {
        converter::<f64>(&u("ft"), &u("m"));
        converter64.ratio();
        converter64.zero();
        converter64.apply(98.6);
        converter32.apply(3.7);
        values;
        format_base(u("N").dimension(), &mut buffer).map(str::to_string);
        symbol_of(&u("kg"));
        symbol_of(&u("m^2"));
        find_unit("ft");
        find_unit("nope");
        find_prefix("k");
        find_prefix("zz");
        parse_unit("kg*m/s^2");
        parse_unit("m^(");
        arguments("ricemath-psychro", "calc_from_rel_hum", "ip");
        arguments("no", "no", "no");
        find_argument("ricemath-psychro", "calc_from_rel_hum", "ip", "pressure");
        check_argument(&ARGUMENTS[0], &u("K"));
        u("ft").dimension();
        u("ft").factor();
        u("degF").offset();
        u("degC").is_affine();
        u("rad").pi();
        u("ft").value();
        conversion(&u("ft"), &u("m")).map(|c| (c.ratio(), c.pi(), c.zero()));
        rational::from_int(-7);
        rational::mul(Fraction::new(7, 3).unwrap(), Fraction::new(-5, 11).unwrap());
        rational::div(Fraction::new(7, 3).unwrap(), Fraction::new(-5, 11).unwrap());
        rational::sub(Fraction::new(7, 3).unwrap(), Fraction::new(5, 11).unwrap());
        rational::recip(Fraction::new(-7, 3).unwrap());
        rational::powi(Fraction::new(7, 3).unwrap(), -3);
        u("N").dimension().is_dimensionless();
        u("rad").dimension().is_dimensionless();
        u("N").dimension().mul(u("m").dimension());
        u("N").dimension().div(u("m").dimension());
        u("N").dimension().powi(-2);
        u("m^2").dimension().pow_ratio(1, 2);
        u("m").dimension().pow_ratio(1, 0);
        BULK_FUNCTIONS;
        bulk_run64();
        bulk_run32();
        table_run();
        stats_run();
    }
    .to_vec()
}

fn bulk_run64() -> (Result<(), bulk::CallError>, [f64; 3], [i32; 3]) {
    let mut out = [0.0; 3];
    let mut status = [0; 3];
    let value = [310.7, -45.3, 0.77];
    let from = [1.0, 2.0, 3.0];
    let to = [2.0, 1.0, 3.0];
    let result = call_batch(0, &[&value, &from, &to], &mut [&mut out], &mut status);
    (result, out, status)
}

fn bulk_run32() -> (Result<(), bulk::CallError>, [f32; 2], [i32; 2]) {
    let mut out = [0.0; 2];
    let mut status = [0; 2];
    let result = call_batch_f32(2, &[&[0.0, 1.0]], &mut [&mut out], &mut status);
    (result, out, status)
}

fn stats_run() -> (Result<(), bulk::StatsCallError>, [f64; 2], [i32; 2]) {
    let mut out = [0.0; 2];
    let mut status = [0; 2];
    let result = bulk::call_batch_stats(
        2,
        &[&[0.0, 1.0]],
        Some(&mut [&mut out]),
        Some(&mut status),
        2,
        0,
        &mut [None],
    );
    (result, out, status)
}

fn table_run() -> (Result<whole_task::TableSummary, Error>, [f64; 3]) {
    let mut out = [0.0; 3];
    let mut errors = [None; 3];
    let result = whole_task::convert_table(
        &[310.7, -45.3, 0.77],
        &["ft", "nope", "in"],
        "m",
        &mut out,
        &mut errors,
    );
    (result, out)
}

fn calls() -> String {
    let mut out = String::new();
    for (call, result) in [first_calls(), other_calls()].concat() {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}

#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    let changed = changes(&std::fs::read_to_string(path).unwrap(), &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(
        changes("f(1.0)\t2.0\n", "f(1.0)\t2.0\ng(1.0)\t3.0\n"),
        [""; 0]
    );
    for new in ["f(1.0)\t2.0000000000000004\n", ""] {
        assert!(changes("f(1.0)\t2.0\n", new)[0].starts_with("f(1.0): was 2.0"));
    }
}

#[test]
fn the_version_of_libm_is_exact() {
    let cargo = include_str!("../Cargo.toml");
    assert!(
        cargo.contains("\"=0.2.16\""),
        "libm needs `=0.2.16` in Cargo.toml"
    );
}
