//! Tests of the unit algebra: the replay of every fixture row of `product`, `quotient`,
//! `power`, `root`, `factor_value` (f64 and f32) and `conversion` (routes O and X), and the
//! properties of route P.

mod common;

use common::{Out, pair, unit_of, unit_text};
use ricemath_units_glue::algebra::{conversion, factor_value, power, product, quotient, root};
use ricemath_units_glue::{Dimension, Error, Float, UNITS, Unit};

fn text(u: Result<Unit, Error>) -> Result<Out<f64>, Error> {
    u.map(|u| Out::Text(unit_text(&u)))
}

fn int_arg(s: &str) -> (Unit, i32) {
    let (spec, k) = pair(s);
    (unit_of(spec), k.parse().unwrap())
}

#[test]
fn product_replays() {
    let r = common::replay::<f64, _>("product", |_, s| {
        let (a, b) = pair(s);
        text(product(&unit_of(a), &unit_of(b)))
    });
    assert_eq!(r.counts(), (24, 6, 18));
}

#[test]
fn quotient_replays() {
    let r = common::replay::<f64, _>("quotient", |_, s| {
        let (a, b) = pair(s);
        text(quotient(&unit_of(a), &unit_of(b)))
    });
    assert_eq!(r.counts(), (24, 2, 22));
}

#[test]
fn power_replays() {
    let r = common::replay::<f64, _>("power", |_, s| {
        let (u, k) = int_arg(s);
        text(power(&u, k))
    });
    assert_eq!(r.counts(), (21, 8, 13));
}

#[test]
fn root_replays() {
    let r = common::replay::<f64, _>("root", |_, s| {
        let (u, n) = int_arg(s);
        text(root(&u, n))
    });
    assert_eq!(r.counts(), (18, 6, 12));
}

#[test]
fn conversion_replays() {
    let r = common::replay::<f64, _>("conversion", |_, s| {
        let (a, b) = pair(s);
        conversion(&unit_of(a), &unit_of(b)).map(|c| Out::Text(common::conversion_text(&c)))
    });
    assert_eq!(r.counts(), (23, 3, 0));
}

fn factor_replay<T: Float>() -> common::Report {
    common::replay::<T, _>("factor_value", |_, s| {
        factor_value::<T>(&unit_of(s)).map(Out::Value)
    })
}

#[test]
fn factor_value_replays_f64() {
    let r = factor_replay::<f64>();
    assert_eq!(r.counts(), (98, 0, 97));
}

#[test]
fn factor_value_replays_f32() {
    let r = factor_replay::<f32>();
    assert_eq!(r.counts(), (98, 1, 96));
}

/// Route P: the stored `f64` of every table unit is the value of `factor_value`.
#[test]
fn stored_values_follow_the_method() {
    for d in &UNITS {
        let v = factor_value::<f64>(&d.unit).unwrap();
        assert_eq!(v.to_bits(), d.unit.value().to_bits(), "{}", d.symbol);
    }
}

/// Route P: the dimension of a product is the sum of the exponents; the product commutes; a
/// quotient is the product with the power -1; a root undoes a power.
#[test]
fn algebra_properties() {
    let specs = [
        "lbf", "in", "BTU_IT", "h", "k|m", "deg", "gal", "psi", "u|s", "mol",
    ];
    for a in specs {
        for b in specs {
            let (ua, ub) = (unit_of(a), unit_of(b));
            let p = product(&ua, &ub).unwrap();
            assert_eq!(Ok(p.dimension()), ua.dimension().mul(ub.dimension()));
            assert_eq!(Ok(p), product(&ub, &ua), "{a} {b}");
            let q = quotient(&ua, &ub).unwrap();
            assert_eq!(Ok(q), product(&ua, &power(&ub, -1).unwrap()), "{a} {b}");
        }
        let u = unit_of(a);
        for n in 1..=3 {
            // psi^3 and lbf^3 leave i128: those powers are NoValue and have no root to check.
            if let Ok(p) = power(&u, n) {
                assert_eq!(root(&p, n), Ok(u), "{a} {n}");
            }
        }
        assert_eq!(power(&u, 0), Ok(Unit::ONE));
    }
    assert_eq!(unit_of("N m").dimension(), Dimension::ENERGY);
}

/// Route P: a conversion composed with the reverse conversion is the identity, and the zero
/// point of the reverse is the value of the zero point in the other unit.
#[test]
fn conversion_properties() {
    for (a, b) in [
        ("degF", "degC"),
        ("K", "degF"),
        ("psi", "atm"),
        ("deg", "rad"),
    ] {
        let (ua, ub) = (unit_of(a), unit_of(b));
        let ab = conversion(&ua, &ub).unwrap();
        let ba = conversion(&ub, &ua).unwrap();
        assert_eq!(
            ab.ratio().checked_mul(ba.ratio()),
            Some(ricemath_units_glue::Fraction::ONE)
        );
        assert_eq!(ab.pi(), -ba.pi());
        // zero_ba = (0 - zero_ab) * ratio_ab, the value of 0 (in a) in b.
        let z = ricemath_units_glue::Fraction::ZERO
            .checked_sub(ab.zero())
            .and_then(|v| v.checked_mul(ab.ratio()));
        if ab.pi() == 0 {
            assert_eq!(z, Some(ba.zero()), "{a} {b}");
        }
    }
}
