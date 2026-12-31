//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.
// not here: error_kind: C boundary only, it has no number argument
// not here: error_kind_name: C boundary only, it has no number argument
// not here: version: C boundary only, it has no argument
// not here: bulk_find: C boundary only, its argument is a name
// not here: bulk_shape: C boundary only, its argument is a whole number of the table
// not here: stats_merge: C boundary only, `merge_statistics` has no number argument
// not here: summary_init: C boundary only, it has no argument
// not here: summary_count: C boundary only, it has no number argument
// not here: summary_failed: C boundary only, it has no number argument
// not here: summary_min: C boundary only, it has no number argument
// not here: summary_max: C boundary only, it has no number argument
// not here: summary_mean: C boundary only, it has no number argument
// not here: summary_std_dev: C boundary only, it has no number argument
// not here: summary_merge: C boundary only, it has no number argument
// not here: arguments: names only, see `names_and_wrong_lengths`
// not here: find_argument: names only, see `names_and_wrong_lengths`
// not here: check_argument: no number argument, see `names_and_wrong_lengths`
// not here: find_unit: a name only, see `names_and_wrong_lengths`
// not here: find_prefix: a name only, see `names_and_wrong_lengths`
// not here: parse_unit: a text only, see `names_and_wrong_lengths`
// not here: format_base: a dimension and a buffer, see `names_and_wrong_lengths`
// not here: symbol_of: a unit only, see `names_and_wrong_lengths`

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_units_glue::*;
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

const WHOLE: [i32; 5] = [0, -1, 1, i32::MIN, i32::MAX];

fn u(symbol: &str) -> Unit {
    parse_unit(symbol).unwrap()
}

fn check<R: Debug, E: Debug>(
    name: &str,
    a: &[f64],
    nan_allowed: bool,
    call: impl FnOnce() -> Result<R, E>,
) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let (Ok(value), false) = (result, nan_allowed) {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    check(name, a, false, call);
}

/// Like `run`, for a function whose documentation gives NaN in the row of an input that failed, together with
/// the error of that row: `convert_table`, `call_batch` and `call_batch_stats`. Used for these only; a panic fails.
fn run_nan<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    check(name, a, true, call);
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    sweep_with(name, good, false, call);
}

fn sweep_with<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    nan_allowed: bool,
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    check(name, &a, nan_allowed, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

macro_rules! sweeps_nan {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep_with(stringify!($name), [$($good),+], true, |[$($a),+]| $call);)+
    };
}

#[test]
fn conversions() {
    sweeps! {
        convert(a = 310.7) => convert(a, &u("ft"), &u("m"));
        convert_affine(a = 98.6) => convert(a, &u("degF"), &u("degC"));
        convert_f32(a = 3.5) => convert(narrow(a), &u("ft"), &u("m")).map(f64::from);
        convert_text(a = 12.5) => convert_text(a, "mi/h", "m/s");
        convert_slice(a = 1.5, b = 2.5) => {
            let mut v = [a, b];
            convert_slice(&mut v, &u("ft"), &u("m")).map(|()| v)
        };
        converter(a = 1.5) => {
            let c = converter::<f64>(&u("degF"), &u("K"))?;
            c.apply(a).map(|x| (x, c.ratio(), c.zero()))
        };
    }
    sweeps_nan! {
        convert_table(a = 1.5, b = 2.5) => {
            let mut out = [0.0; 2];
            let mut errors = [None; 2];
            whole_task::convert_table(&[a, b], &["ft", "in"], "m", &mut out, &mut errors).map(|_summary| out)
        };
        call_batch(a = 1.5, b = 1.0, c = 2.0) => {
            let mut out = [0.0; 1];
            let mut status = [0; 1];
            bulk::call_batch(0, &[&[a], &[b], &[c]], &mut [&mut out], &mut status)
                .map(|()| (out, status))
        };
        call_batch_stats(a = 1.5) => {
            let mut out = [0.0; 1];
            let mut status = [0; 1];
            bulk::call_batch_stats(2, &[&[a]], Some(&mut [&mut out]), Some(&mut status), 1, 0, &mut [None])
                .map(|()| (out, status))
        };
    }
}

#[test]
fn units_and_whole_numbers() {
    for k in WHOLE {
        for symbol in ["m", "ft", "m^2", "degC", "rad", "kg"] {
            let unit = u(symbol);
            for (name, result) in [("power", power(&unit, k)), ("root", root(&unit, k))] {
                let a = [f64::from(k)];
                run(name, &a, || result);
            }
        }
    }
    for symbol in ["m", "ft", "psi", "degF", "rad", "mi/h"] {
        run("factor_value", &[], || factor_value::<f64>(&u(symbol)));
        run("factor_value", &[], || factor_value::<f32>(&u(symbol)));
        for other in ["m", "kg", "degC", "rad", "K"] {
            run("product", &[], || product(&u(symbol), &u(other)));
            run("quotient", &[], || quotient(&u(symbol), &u(other)));
            run("conversion", &[], || conversion(&u(symbol), &u(other)));
        }
    }
    let big = Fraction::new(i128::MAX, 1).unwrap();
    let small = Fraction::new(1, i128::MAX).unwrap();
    for value in [
        big,
        small,
        Fraction::new(-1, 1).unwrap(),
        Fraction::new(0, 1).unwrap(),
    ] {
        run("convert_exact", &[], || {
            convert_exact(value, &u("ft"), &u("m"))
        });
        run("convert_exact", &[], || {
            convert_exact(value, &u("degF"), &u("K"))
        });
    }
}

#[test]
fn names_and_wrong_lengths() {
    for text in [
        "",
        " ",
        "(",
        ")",
        "^",
        "m^",
        "m^99999999999",
        "m/",
        "/",
        "\u{0}",
        "é",
        "m**2",
        "1e999",
    ] {
        run("parse_unit", &[], || parse_unit(text));
        run("find_unit", &[], || find_unit(text));
        run("find_prefix", &[], || find_prefix(text));
        run("convert_text", &[], || convert_text(1.5_f64, text, "m"));
        run("convert_text", &[], || convert_text(1.5_f64, "m", text));
        run("arguments", &[], || arguments(text, text, text));
        run("find_argument", &[], || {
            find_argument(text, text, text, text)
        });
    }
    run("check_argument", &[], || {
        check_argument(&ARGUMENTS[0], &u("m"))
    });
    run("symbol_of", &[], || symbol_of(&u("m^2")));
    for size in [0, 1, 3, 64] {
        let mut buffer = vec![0_u8; size];
        for unit in ["N", "m", "1"] {
            run("format_base", &[], || {
                format_base(u(unit).dimension(), &mut buffer).map(str::to_string)
            });
        }
    }
    // Lists of a wrong length.
    let mut out = [0.0; 2];
    let mut errors = [None; 2];
    for (values, units, out_len) in [(0, 0, 0), (2, 1, 2), (1, 2, 2), (2, 2, 1), (3, 3, 3)] {
        let v = vec![1.5; values];
        let from = vec!["ft"; units];
        let mut o = vec![0.0; out_len];
        run_nan("convert_table", &[], || {
            whole_task::convert_table(&v, &from, "m", &mut o, &mut errors)
                .map(|s| (s.failed, o.len()))
        });
    }
    run("convert_slice", &[], || {
        convert_slice(&mut out[..0], &u("ft"), &u("m"))
    });
    let mut status = [0; 2];
    for (inputs, outputs, statuses, function) in [
        (1, 1, 1, 0),
        (3, 1, 1, 0),
        (3, 1, 2, 0),
        (3, 2, 2, 9),
        (3, 0, 2, 0),
    ] {
        let column = [1.5, 2.5];
        let cols: Vec<&[f64]> = vec![&column[..]; inputs];
        let mut bufs = vec![vec![0.0; 2]; outputs];
        let mut views: Vec<&mut [f64]> = bufs.iter_mut().map(|b| &mut b[..]).collect();
        let len = statuses.min(status.len());
        run_nan("call_batch", &[], || {
            bulk::call_batch(function, &cols, &mut views, &mut status[..len])
        });
    }
}

/// The nearest `f32` of a number (also NaN and infinity), without a cast.
fn narrow(x: f64) -> f32 {
    x.to_string().parse().unwrap()
}

#[test]
fn fractions_and_dimensions() {
    use ricemath_units_glue::rational;
    const BIG: [i128; 5] = [0, -1, 1, i128::MIN, i128::MAX];
    const SMALL: [i32; 5] = [0, -1, 1, i32::MIN, i32::MAX];
    for n in BIG {
        run("from_int", &[], || rational::from_int(n));
        for d in BIG {
            let Some(a) = Fraction::new(n, d) else {
                continue;
            };
            run("recip", &[], || rational::recip(a));
            for k in SMALL {
                run("powi", &[], || rational::powi(a, k));
            }
            for m in BIG {
                for e in BIG {
                    let Some(b) = Fraction::new(m, e) else {
                        continue;
                    };
                    run("mul", &[], || rational::mul(a, b));
                    run("div", &[], || rational::div(a, b));
                    run("sub", &[], || rational::sub(a, b));
                }
            }
        }
    }
    for x in SMALL {
        let a = Dimension::new(x, 1, 0, -1, x, 0, 2);
        let _ = a.is_dimensionless();
        for y in SMALL {
            let b = Dimension::new(y, y, 1, x, 0, y, -1);
            run("mul", &[], || a.mul(b));
            run("div", &[], || a.div(b));
            run("powi", &[], || a.powi(y));
            run("pow_ratio", &[], || a.pow_ratio(x, y));
        }
    }
}
