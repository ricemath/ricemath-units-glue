//! Replay all public-function fixtures and write a deterministic JSON validation report.

#[cfg_attr(
    not(test),
    expect(
        clippy::panic,
        clippy::indexing_slicing,
        reason = "Includes shared tests/common/mod.rs (read-only test helper outside scope), which panics and indexes on malformed fixtures; clippy only exempts test targets, not examples."
    )
)]
#[path = "../tests/common/mod.rs"]
mod common;

use std::fs;
use std::io::{self, Write};

#[cfg_attr(
    not(test),
    expect(
        clippy::unwrap_used,
        clippy::indexing_slicing,
        reason = "Replay closures mirror the integration tests over checked fixture layouts; keeping them avoids rewriting fixture replay logic, and clippy only exempts test targets, not examples."
    )
)]
mod fixtures {
    use super::common;
    use common::{Out, pair, unit_of, unit_text};
    use ricemath_units_glue::{
        Argument, Dimension, Error, Float, Rational, Role, Unit, arguments, check_argument,
        conversion, convert, convert_exact, convert_slice, convert_text, converter, factor_value,
        find_argument, find_prefix, find_unit, format_base, parse_unit, power, product, quotient,
        root, symbol_of,
    };

    fn text(u: Result<Unit, Error>) -> Result<Out<f64>, Error> {
        u.map(|u| Out::Text(unit_text(&u)))
    }

    fn int_arg(s: &str) -> (Unit, i32) {
        let (spec, k) = pair(s);
        (unit_of(spec), k.parse().unwrap())
    }

    fn role(argument: &Argument) -> &'static str {
        match argument.role {
            Role::Input => "input",
            Role::Output => "output",
        }
    }

    fn report_product() -> common::Report {
        common::replay::<f64, _>("product", |_, s| {
            let (a, b) = pair(s);
            text(product(&unit_of(a), &unit_of(b)))
        })
    }

    fn report_quotient() -> common::Report {
        common::replay::<f64, _>("quotient", |_, s| {
            let (a, b) = pair(s);
            text(quotient(&unit_of(a), &unit_of(b)))
        })
    }

    fn report_power() -> common::Report {
        common::replay::<f64, _>("power", |_, s| {
            let (u, k) = int_arg(s);
            text(power(&u, k))
        })
    }

    fn report_root() -> common::Report {
        common::replay::<f64, _>("root", |_, s| {
            let (u, n) = int_arg(s);
            text(root(&u, n))
        })
    }

    fn report_factor_value<T: Float>() -> common::Report {
        common::replay::<T, _>("factor_value", |_, s| {
            factor_value::<T>(&unit_of(s)).map(Out::Value)
        })
    }

    fn report_conversion() -> common::Report {
        common::replay::<f64, _>("conversion", |_, s| {
            let (a, b) = pair(s);
            conversion(&unit_of(a), &unit_of(b)).map(|c| Out::Text(common::conversion_text(&c)))
        })
    }

    fn report_converter<T: Float>() -> common::Report {
        common::replay::<T, _>("converter", |v, s| {
            let (a, b) = pair(s);
            converter::<T>(&unit_of(a), &unit_of(b))
                .and_then(|c| c.apply(v.unwrap()))
                .map(Out::Value)
        })
    }

    fn report_convert_slice<T: Float>() -> common::Report {
        common::replay::<T, _>("convert_slice", |v, s| {
            let (a, b) = pair(s);
            let mut x = [v.unwrap()];
            convert_slice(&mut x, &unit_of(a), &unit_of(b)).map(|()| Out::Value(x[0]))
        })
    }

    fn report_convert<T: Float>() -> common::Report {
        common::replay::<T, _>("convert", |v, s| {
            let (a, b) = pair(s);
            convert(v.unwrap(), &unit_of(a), &unit_of(b)).map(Out::Value)
        })
    }

    fn report_convert_exact() -> common::Report {
        common::replay::<f64, _>("convert_exact", |_, s| {
            let a = common::args(s);
            let (num, den) = a[0].split_once('/').unwrap();
            let v = Rational::new(num.parse().unwrap(), den.parse().unwrap()).unwrap();
            convert_exact(v, &unit_of(a[1]), &unit_of(a[2])).map(|r| Out::Text(r.to_string()))
        })
    }

    fn report_format_base() -> common::Report {
        common::replay::<f64, _>("format_base", |_, s| {
            let v: Vec<i64> = common::args(s).iter().map(|x| x.parse().unwrap()).collect();
            let exponents = core::array::from_fn(|i| i32::try_from(v[i]).unwrap());
            let d = Dimension { exponents };
            let len = usize::try_from(v[7]).unwrap();
            let mut buf = vec![0_u8; len];
            format_base(d, &mut buf).map(|t| Out::Text(t.to_string()))
        })
    }

    fn report_symbol_of() -> common::Report {
        common::replay::<f64, _>("symbol_of", |_, s| {
            symbol_of(&unit_of(s)).map(|t| Out::Text(t.to_string()))
        })
    }

    fn report_find_unit() -> common::Report {
        common::replay::<f64, _>("find_unit", |_, s| {
            find_unit(s).map(|u| Out::Text(unit_text(&u)))
        })
    }

    fn report_find_prefix() -> common::Report {
        common::replay::<f64, _>("find_prefix", |_, s| {
            find_prefix(s).map(|p| Out::Text(format!("{}|{}|{}", p.symbol, p.name, p.exponent)))
        })
    }

    fn report_parse_unit() -> common::Report {
        common::replay::<f64, _>("parse_unit", |_, s| {
            parse_unit(s).map(|u| Out::Text(unit_text(&u)))
        })
    }

    fn report_convert_text<T: Float>() -> common::Report {
        common::replay::<T, _>("convert_text", |v, s| {
            let (a, b) = pair(s);
            convert_text(v.unwrap(), a, b).map(Out::Value)
        })
    }

    fn report_arguments() -> common::Report {
        common::replay::<f64, _>("arguments", |_, s| {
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
        })
    }

    fn report_find_argument() -> common::Report {
        common::replay::<f64, _>("find_argument", |_, s| {
            let a = common::args(s);
            find_argument(a[0], a[1], a[2], a[3]).map(|x| {
                Out::Text(format!(
                    "{}|{}|{}|{}",
                    role(x),
                    x.stated,
                    x.expression,
                    unit_text(&x.unit)
                ))
            })
        })
    }

    fn report_check_argument() -> common::Report {
        common::replay::<f64, _>("check_argument", |_, s| {
            let a = common::args(s);
            let argument = find_argument(a[0], a[1], a[2], a[3]).unwrap();
            check_argument(argument, &unit_of(a[4])).map(|c| Out::Text(common::conversion_text(&c)))
        })
    }

    fn entry(name: &str, kind: &str, report: common::Report) -> String {
        let (rows, error_rows, x_rows) = report.counts();
        format!(
            "  {{\"name\":\"{name}\",\"type\":\"{kind}\",\"rows\":{rows},\"error_rows\":{error_rows},\"x_rows\":{x_rows},\"worst\":{:.3e}}}",
            report.worst
        )
    }

    pub(super) fn report() -> String {
        let entries = [
            entry("product", "exact", report_product()),
            entry("quotient", "exact", report_quotient()),
            entry("power", "exact", report_power()),
            entry("root", "exact", report_root()),
            entry("factor_value", "f64", report_factor_value::<f64>()),
            entry("factor_value", "f32", report_factor_value::<f32>()),
            entry("conversion", "exact", report_conversion()),
            entry("converter", "f64", report_converter::<f64>()),
            entry("converter", "f32", report_converter::<f32>()),
            entry("convert_slice", "f64", report_convert_slice::<f64>()),
            entry("convert_slice", "f32", report_convert_slice::<f32>()),
            entry("convert", "f64", report_convert::<f64>()),
            entry("convert", "f32", report_convert::<f32>()),
            entry("convert_exact", "exact", report_convert_exact()),
            entry("format_base", "exact", report_format_base()),
            entry("symbol_of", "exact", report_symbol_of()),
            entry("find_unit", "exact", report_find_unit()),
            entry("find_prefix", "exact", report_find_prefix()),
            entry("parse_unit", "exact", report_parse_unit()),
            entry("convert_text", "f64", report_convert_text::<f64>()),
            entry("convert_text", "f32", report_convert_text::<f32>()),
            entry("arguments", "exact", report_arguments()),
            entry("find_argument", "exact", report_find_argument()),
            entry("check_argument", "exact", report_check_argument()),
        ];
        format!("[\n{}\n]\n", entries.join(",\n"))
    }
}

fn main() -> io::Result<()> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "expected an output path"))?;
    let json = fixtures::report();
    let mut output = fs::File::create(path)?;
    output.write_all(json.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::fixtures::report;

    /// Given fixture replays, when rendered twice, then both match the committed report.
    #[test]
    fn report_is_deterministic_and_matches_committed_output() {
        let first = report();
        assert_eq!(first, report());
        assert_eq!(first, include_str!("../docs/validation-report.json"));
    }

    /// Given the report, when entries are counted, then all exact and float types appear.
    #[test]
    fn report_contains_all_function_types_in_module_order() {
        let json = report();
        let entries: Vec<_> = json
            .lines()
            .filter(|line| line.starts_with("  {"))
            .collect();
        assert_eq!(entries.len(), 24);
        let expected = [
            ("product", "exact"),
            ("quotient", "exact"),
            ("power", "exact"),
            ("root", "exact"),
            ("factor_value", "f64"),
            ("factor_value", "f32"),
            ("conversion", "exact"),
            ("converter", "f64"),
            ("converter", "f32"),
            ("convert_slice", "f64"),
            ("convert_slice", "f32"),
            ("convert", "f64"),
            ("convert", "f32"),
            ("convert_exact", "exact"),
            ("format_base", "exact"),
            ("symbol_of", "exact"),
            ("find_unit", "exact"),
            ("find_prefix", "exact"),
            ("parse_unit", "exact"),
            ("convert_text", "f64"),
            ("convert_text", "f32"),
            ("arguments", "exact"),
            ("find_argument", "exact"),
            ("check_argument", "exact"),
        ];
        for (entry, (name, kind)) in entries.iter().zip(expected) {
            assert!(entry.starts_with(&format!("  {{\"name\":\"{name}\",\"type\":\"{kind}\",")));
        }
    }
}
