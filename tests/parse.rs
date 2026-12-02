//! Tests of the unit text parser: the replay of every fixture row of `parse_unit` and
//! `convert_text` (f64 and f32), and the properties of route P.

mod common;

use common::Out;
use ricemath_units_glue::format::format_base;
use ricemath_units_glue::parse::{convert_text, parse_unit};
use ricemath_units_glue::{Dimension, Error, UNITS, Unit};

#[test]
fn parse_unit_replays() {
    let r = common::replay::<f64, _>("parse_unit", |_, s| {
        parse_unit(s).map(|u| Out::Text(common::unit_text(&u)))
    });
    assert_eq!(r.counts(), (112, 41, 70));
}

#[test]
fn convert_text_f64_replays() {
    let r = common::replay::<f64, _>("convert_text", |v, s| {
        let (a, b) = common::pair(s);
        convert_text(v.unwrap(), a, b).map(Out::Value)
    });
    assert_eq!(r.counts(), (28, 10, 17));
}

#[test]
fn convert_text_f32_replays() {
    let r = common::replay::<f32, _>("convert_text", |v, s| {
        let (a, b) = common::pair(s);
        convert_text(v.unwrap(), a, b).map(Out::Value)
    });
    assert_eq!(r.counts(), (28, 11, 16));
}

#[test]
fn base_form_parses_back() {
    let odd = Dimension::new(2, -3, 1, 0, -1, 4, -2);
    for d in [Dimension::PRESSURE, Dimension::POWER, odd] {
        let mut buf = [0_u8; 64];
        let text = format_base(d, &mut buf).unwrap();
        let u = parse_unit(text).unwrap();
        assert_eq!(u.dimension(), d);
        assert_eq!(u.factor(), Unit::ONE.factor());
        assert_eq!(u.pi(), 0);
    }
}

#[test]
fn spaces_do_not_change_the_unit() {
    assert_eq!(parse_unit(" kg * m / s ^ 2 "), parse_unit("kg*m/s^2"));
}

#[test]
fn operators_go_left_to_right() {
    assert_eq!(parse_unit("m/s*s"), parse_unit("(m/s)*s"));
}

#[test]
fn every_table_symbol_parses() {
    for row in UNITS {
        assert_eq!(parse_unit(row.symbol), Ok(row.unit), "{}", row.symbol);
    }
}

#[test]
fn affine_unit_in_a_compound_is_refused() {
    assert_eq!(
        parse_unit("BTU_IT/(h*ft^2*degF)"),
        Err(Error::AffineInCompound { position: 15 })
    );
}
