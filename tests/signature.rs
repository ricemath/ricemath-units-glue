//! Signature fixture replays (routes O and X), table properties and lookup error order.
mod common;

use common::Out;
use ricemath_units_glue::signature::{arguments, check_argument, find_argument};
use ricemath_units_glue::{ARGUMENTS, Argument, Error, Rational, Role};

fn role(argument: &Argument) -> &'static str {
    match argument.role {
        Role::Input => "input",
        Role::Output => "output",
        _ => panic!("unknown argument role"),
    }
}

#[test]
fn arguments_replays() {
    let r = common::replay::<f64, _>("arguments", |_, s| {
        let a = common::args(s);
        arguments(a[0], a[1], a[2]).map(|rows| {
            Out::Text(format!(
                "{}|{}",
                rows.len(),
                rows.iter()
                    .map(|x| format!("{}:{}", x.name, role(x)))
                    .collect::<Vec<_>>()
                    .join(",")
            ))
        })
    });
    assert_eq!(r.counts(), (33, 4, 0));
}

#[test]
fn find_argument_replays() {
    let r = common::replay::<f64, _>("find_argument", |_, s| {
        let a = common::args(s);
        find_argument(a[0], a[1], a[2], a[3]).map(|x| {
            Out::Text(format!(
                "{}|{}|{}|{}",
                role(x),
                x.stated,
                x.expression,
                common::unit_text(&x.unit)
            ))
        })
    });
    assert_eq!(r.counts(), (89, 3, 0));
}

#[test]
fn check_argument_replays() {
    let r = common::replay::<f64, _>("check_argument", |_, s| {
        let a = common::args(s);
        let argument = find_argument(a[0], a[1], a[2], a[3]).unwrap();
        check_argument(argument, &common::unit_of(a[4]))
            .map(|c| Out::Text(common::conversion_text(&c)))
    });
    assert_eq!(r.counts(), (33, 4, 0));
}

/// Route P: every row resolves to the first matching name, including repeated names.
#[test]
fn every_argument_is_found() {
    for row in &ARGUMENTS {
        let first = ARGUMENTS
            .iter()
            .find(|x| {
                (x.krate, x.function, x.variant, x.name)
                    == (row.krate, row.function, row.variant, row.name)
            })
            .unwrap();
        let found = find_argument(row.krate, row.function, row.variant, row.name).unwrap();
        assert!(core::ptr::eq(found, first));
    }
}

/// Route P: the distinct runs cover each table row exactly once in table order.
#[test]
fn argument_runs_cover_the_table() {
    let keys: std::collections::BTreeSet<_> = ARGUMENTS
        .iter()
        .map(|x| (x.krate, x.function, x.variant))
        .collect();
    let mut covered = Vec::new();
    for (krate, function, variant) in keys {
        let rows = arguments(krate, function, variant).unwrap();
        assert!(!rows.is_empty());
        assert!(rows.iter().all(|x| {
            (x.krate, x.function, x.variant) == (krate, function, variant)
        }));
        covered.extend(rows.iter());
    }
    assert_eq!(covered.len(), ARGUMENTS.len());
    for (actual, expected) in covered.into_iter().zip(&ARGUMENTS) {
        assert!(core::ptr::eq(actual, expected));
    }
}

/// Route P: every stated unit maps to itself exactly, with no offset or pi factor.
#[test]
fn stated_units_have_identity_maps() {
    for row in &ARGUMENTS {
        let c = check_argument(row, &row.unit).unwrap();
        assert_eq!(c.ratio(), Rational::ONE);
        assert_eq!(c.pi(), 0);
        assert_eq!(c.zero(), Rational::ZERO);
    }
}

#[test]
fn lookup_errors_follow_signature_order() {
    let row = ARGUMENTS.first().unwrap();
    for missing in ["", "not_in_signature_table", " ", "λ"] {
        for (krate, function, variant, name, expected) in [
            (missing, missing, missing, missing, "krate"),
            (row.krate, missing, missing, missing, "function"),
            (row.krate, row.function, missing, missing, "variant"),
            (row.krate, row.function, row.variant, missing, "name"),
        ] {
            let error = find_argument(krate, function, variant, name).unwrap_err();
            assert_eq!(
                error,
                Error::InvalidInput {
                    name: expected,
                    reason: "not in the signature table",
                }
            );
        }
    }
}
