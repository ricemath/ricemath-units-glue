//! Replay and property tests of single-symbol unit and SI prefix lookup.
mod common;

use common::Out;
use ricemath_units_glue::algebra::product;
use ricemath_units_glue::lookup::{find_prefix, find_unit};
use ricemath_units_glue::{Dimension, Error, PREFIXES, Rational, UNITS, Unit};

/// Given the unit fixtures, when lookup runs, then every O and X row passes.
#[test]
fn find_unit_replays() {
    let r = common::replay::<f64, _>("find_unit", |_, s| {
        find_unit(s).map(|u| Out::Text(common::unit_text(&u)))
    });
    assert_eq!(r.counts(), (156, 33, 122));
}

/// Given the prefix fixtures, when lookup runs, then every exact row passes.
#[test]
fn find_prefix_replays() {
    let r = common::replay::<f64, _>("find_prefix", |_, s| {
        find_prefix(s).map(|p| Out::Text(format!("{}|{}|{}", p.symbol, p.name, p.exponent)))
    });
    assert_eq!(r.counts(), (31, 6, 0));
}

/// Given every table symbol, when looked up, then its own unit wins over prefixes.
#[test]
fn every_unit_finds_its_own_row() {
    for row in &UNITS {
        assert_eq!(find_unit(row.symbol), Ok(row.unit), "{}", row.symbol);
    }
}

/// Given every prefix, when looked up, then the same table row is returned.
#[test]
fn every_prefix_finds_its_own_row() {
    for row in &PREFIXES {
        assert_eq!(find_prefix(row.symbol), Ok(row), "{}", row.symbol);
    }
}

/// Given prefixable symbols, when prefixed, then lookup equals the algebraic product.
#[test]
fn prefixed_units_equal_products() {
    for (symbol, prefix, base) in [
        ("km", "k", "m"),
        ("mg", "m", "g"),
        ("hPa", "h", "Pa"),
        ("µs", "µ", "s"),
        ("us", "u", "s"),
        ("dam", "da", "m"),
    ] {
        let exponent = PREFIXES
            .iter()
            .find(|p| p.symbol == prefix)
            .unwrap()
            .exponent;
        let scale = Rational::new(10, 1)
            .unwrap()
            .checked_powi(exponent)
            .unwrap();
        let prefix_unit = Unit::new(Dimension::DIMENSIONLESS, scale, 0).unwrap();
        let base_unit = UNITS.iter().find(|u| u.symbol == base).unwrap().unit;
        assert_eq!(
            find_unit(symbol),
            product(&prefix_unit, &base_unit),
            "{symbol}"
        );
    }
}

/// Given kilogram and forbidden prefixes, when looked up, then errors retain position zero.
#[test]
fn prefix_rules_and_empty_symbol() {
    let kilogram = UNITS.iter().find(|u| u.symbol == "kg").unwrap().unit;
    assert_eq!(find_unit("kg"), Ok(kilogram));
    for symbol in ["mkg", "kdegC"] {
        assert_eq!(
            find_unit(symbol),
            Err(Error::PrefixNotAllowed { position: 0 }),
            "{symbol}"
        );
    }
    assert_eq!(find_unit(""), Err(Error::UnknownUnit { position: 0 }));
}
