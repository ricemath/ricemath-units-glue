//! Fixture replays (routes O and X) and formatting properties (route P).
mod common;
use common::Out;
use ricemath_units_glue::algebra::{power, product};
use ricemath_units_glue::dimension::BASE_UNITS;
use ricemath_units_glue::format::{format_base, symbol_of};
use ricemath_units_glue::{Dimension, Error, UNITS};

/// Given the fixture dimensions and buffers, when formatted, then every exact row agrees.
#[test]
fn format_base_replays() {
    let r = common::replay::<f64, _>("format_base", |_, s| {
        let v: Vec<i64> = common::args(s).iter().map(|x| x.parse().unwrap()).collect();
        let exponents = core::array::from_fn(|i| i32::try_from(v[i]).unwrap());
        let d = Dimension { exponents };
        let len = usize::try_from(v[7]).unwrap();
        let mut buf = vec![0_u8; len];
        format_base(d, &mut buf).map(|t| Out::Text(t.to_string()))
    });
    assert_eq!(r.counts(), (60, 30, 0));
}

/// Given the fixture units, when looked up, then the first symbol or error agrees.
#[test]
fn symbol_of_replays() {
    let r = common::replay::<f64, _>("symbol_of", |_, s| {
        symbol_of(&common::unit_of(s)).map(|t| Out::Text(t.to_string()))
    });
    assert_eq!(r.counts(), (68, 3, 0));
}

fn dimensions() -> [Dimension; 17] {
    [
        Dimension::DIMENSIONLESS,
        Dimension::MASS,
        Dimension::LENGTH,
        Dimension::TIME,
        Dimension::CURRENT,
        Dimension::TEMPERATURE,
        Dimension::AMOUNT,
        Dimension::LUMINOUS_INTENSITY,
        Dimension::AREA,
        Dimension::VOLUME,
        Dimension::SPEED,
        Dimension::FORCE,
        Dimension::PRESSURE,
        Dimension::ENERGY,
        Dimension::POWER,
        Dimension {
            exponents: [i32::MIN; 7],
        },
        Dimension {
            exponents: [i32::MAX; 7],
        },
    ]
}

/// Given dimension constants and extreme exponents, when the buffer is a byte short,
/// then formatting returns `InvalidInput` for `buf` with the specified reason.
#[test]
fn one_byte_short_fails() {
    for d in dimensions() {
        let mut ample = [0_u8; 128];
        let len = format_base(d, &mut ample).unwrap().len();
        let mut short = vec![b'?'; len - 1];
        assert_eq!(
            format_base(d, &mut short),
            Err(Error::InvalidInput {
                name: "buf",
                reason: "is too short for the text",
            })
        );
        assert!(short.iter().all(|&b| b == b'?'));
    }
}

/// Given dimensions, when formatted, then only base-symbol letters and grammar bytes occur,
/// exact buffers succeed, and excess buffer bytes are preserved.
#[test]
fn text_bytes_and_buffer_boundaries() {
    for d in dimensions()
        .into_iter()
        .chain(UNITS.iter().map(|r| r.unit.dimension()))
    {
        let mut buf = [b'?'; 128];
        let text = format_base(d, &mut buf).unwrap().to_string();
        assert_ne!(text, "");
        assert!(text.bytes().all(|b| {
            b.is_ascii_digit()
                || b"^-*".contains(&b)
                || BASE_UNITS.iter().any(|s| s.as_bytes().contains(&b))
        }));
        assert!(buf[text.len()..].iter().all(|&b| b == b'?'));
        let mut exact = vec![0_u8; text.len()];
        assert_eq!(format_base(d, &mut exact), Ok(text.as_str()));
    }
}

/// Given every table unit, when its symbol is requested, then its first equal row wins.
#[test]
fn every_table_unit_has_its_first_equal_symbol() {
    for row in &UNITS {
        let symbol = symbol_of(&row.unit).unwrap();
        let found = UNITS.iter().find(|r| r.symbol == symbol).unwrap();
        assert_eq!(found.unit, row.unit);
        let first = UNITS.iter().find(|r| r.unit == row.unit).unwrap();
        assert_eq!(symbol, first.symbol);
    }
}

/// Given lbf and inverse square inches, when multiplied and looked up, then psi is returned.
#[test]
fn compound_pressure_has_symbol() {
    let lbf = common::unit_of("lbf");
    let inch = common::unit_of("in");
    let pressure = product(&lbf, &power(&inch, -2).unwrap()).unwrap();
    assert_eq!(symbol_of(&pressure), Ok("psi"));
}
