//! Replay all public-function fixtures and write a deterministic JSON validation report.

use std::fs;
use std::io::{self, Write};

mod common {
    use std::fs;
    use std::path::PathBuf;

    use ricemath_units_glue::algebra::{power, product};
    use ricemath_units_glue::{
        Conversion, Dimension, Error, Float, PREFIXES, Rational, UNITS, Unit,
    };

    pub(crate) enum Out<T> {
        Value(T),
        Text(String),
    }

    #[derive(Clone, Copy, Default)]
    pub(crate) struct Report {
        pub(crate) rows: usize,
        pub(crate) error_rows: usize,
        pub(crate) x_rows: usize,
        pub(crate) worst: f64,
    }

    impl Report {
        pub(crate) fn counts(self) -> (usize, usize, usize) {
            (self.rows, self.error_rows, self.x_rows)
        }
    }

    pub(crate) fn split_n<const N: usize>(s: &str, sep: char) -> Result<[&str; N], String> {
        let mut it = s.split(sep);
        let mut out = [""; N];
        for slot in &mut out {
            *slot = it.next().ok_or_else(|| format!("missing field in {s:?}"))?;
        }
        if it.next().is_some() {
            return Err(format!("extra field in {s:?}"));
        }
        Ok(out)
    }

    pub(crate) fn pair(s: &str) -> Result<(&str, &str), String> {
        s.split_once(',')
            .ok_or_else(|| format!("not a pair: {s:?}"))
    }

    fn num(field: &str) -> Result<f64, String> {
        field
            .parse()
            .map_err(|e| format!("bad number {field:?}: {e}"))
    }

    fn opt(field: &str) -> Result<Option<f64>, String> {
        if field == "-" {
            Ok(None)
        } else {
            num(field).map(Some)
        }
    }

    fn read_fixture(name: &str) -> Result<String, String> {
        let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
            .iter()
            .collect();
        fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
    }

    fn table_unit(symbol: &str) -> Result<Unit, String> {
        UNITS
            .iter()
            .find(|d| d.symbol == symbol)
            .map(|d| d.unit)
            .ok_or_else(|| format!("not a table symbol: {symbol:?}"))
    }

    pub(crate) fn unit_of(spec: &str) -> Result<Unit, String> {
        if spec == "1" {
            return Ok(Unit::ONE);
        }
        if !spec.contains([' ', '|', '^']) {
            return table_unit(spec);
        }
        let mut out = Unit::ONE;
        for item in spec.split(' ') {
            let (pre, rest) = item
                .split_once('|')
                .map_or((None, item), |(p, r)| (Some(p), r));
            let (sym, k) = match rest.split_once('^') {
                None => (rest, 1),
                Some((s, exp)) => (s, exp.parse().map_err(|e| format!("{spec}: {e}"))?),
            };
            let mut base = table_unit(sym)?;
            if let Some(p_sym) = pre {
                let p = PREFIXES
                    .iter()
                    .find(|p| p.symbol == p_sym)
                    .ok_or_else(|| format!("not a prefix: {p_sym:?}"))?;
                let factor = Rational::new(10, 1)
                    .and_then(|t| t.checked_powi(p.exponent))
                    .and_then(|f| Unit::new(Dimension::DIMENSIONLESS, f, 0))
                    .map_err(|e| format!("prefix {p_sym}: {e:?}"))?;
                base = product(&factor, &base).map_err(|e| format!("{spec}: {e:?}"))?;
            }
            let part = power(&base, k).map_err(|e| format!("{spec}: {e:?}"))?;
            out = product(&out, &part).map_err(|e| format!("{spec}: {e:?}"))?;
        }
        Ok(out)
    }

    pub(crate) fn unit_text(u: &Unit) -> String {
        let d: Vec<String> = u
            .dimension()
            .exponents
            .iter()
            .map(ToString::to_string)
            .collect();
        format!("{};{};{};{}", d.join(","), u.factor(), u.pi(), u.offset())
    }

    pub(crate) fn conversion_text(c: &Conversion) -> String {
        format!("{};{};{}", c.ratio(), c.pi(), c.zero())
    }

    fn within(err: f64, bound: f64) -> bool {
        err <= bound
    }

    fn code(e: &Error) -> String {
        match e {
            Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
            Error::Syntax { position, .. } => format!("Syntax@{position}"),
            Error::UnknownUnit { position } => format!("UnknownUnit@{position}"),
            Error::PrefixNotAllowed { position } => format!("PrefixNotAllowed@{position}"),
            Error::AffineInCompound { position } => format!("AffineInCompound@{position}"),
            Error::DimensionMismatch { .. } => "DimensionMismatch".to_string(),
            Error::NoValue { .. } => "NoValue".to_string(),
            _ => format!("{e:?}"),
        }
    }

    fn check_error<T>(got: &Result<Out<T>, Error>, want: &str, at: &str) -> Result<(), String> {
        match got {
            Err(e) if code(e) == want => Ok(()),
            Err(e) => Err(format!("{at}: expected {want}, got Err({e:?})")),
            Ok(_) => Err(format!("{at}: expected {want}, got Ok")),
        }
    }

    fn replay_float<T, F>(file: &str, function: &str, f: &F) -> Result<Report, String>
    where
        T: Float,
        F: Fn(Option<T>, &str) -> Result<Result<Out<T>, Error>, String>,
    {
        let text = read_fixture(file)?;
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        if lines.next() != Some("function\tvalue\tunits\terror\to\tscale\tk\tx") {
            return Err(format!("{file}: column line"));
        }
        let mut report = Report::default();
        for line in lines {
            let [fn_name, val, units, err, o_str, scale_str, k_str, x_str] = split_n(line, '\t')?;
            if fn_name != function {
                continue;
            }
            report.rows += 1;
            let value = opt(val)?;
            let at = format!("{file} {function}({value:?}, {units})");
            let got = f(value.map(T::from_f64), units)?;
            if err != "-" {
                report.error_rows += 1;
                check_error(&got, err, &at)?;
                continue;
            }
            let Ok(Out::Value(y)) = got else {
                return Err(format!("{at}: expected float value"));
            };
            let (y, o, scale, k) = (y.to_f64(), num(o_str)?, num(scale_str)?, num(k_str)?);
            let unit = T::EPSILON.to_f64() * scale + T::MIN_POSITIVE.to_f64();
            let bound = k * unit;
            report.worst = report.worst.max((y - o).abs() / unit);
            if !within((y - o).abs(), bound) {
                return Err(format!("{at}: route O: got {y:e}, oracle {o:e}"));
            }
            if let Some(x) = opt(x_str)? {
                report.x_rows += 1;
                if !within((y - x).abs(), bound + (x - o).abs()) {
                    return Err(format!("{at}: route X: got {y:e}, scipy {x:e}"));
                }
            }
        }
        Ok(report)
    }

    fn replay_exact<T, F>(function: &str, f: &F) -> Result<Report, String>
    where
        T: Float,
        F: Fn(Option<T>, &str) -> Result<Result<Out<T>, Error>, String>,
    {
        let text = read_fixture("exact.tsv")?;
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        if lines.next() != Some("function\targs\terror\tvalue\tx") {
            return Err("exact.tsv: column line".to_string());
        }
        let mut report = Report::default();
        for line in lines {
            let [fn_name, args, err, expected, x_str] = split_n(line, '\t')?;
            if fn_name != function {
                continue;
            }
            report.rows += 1;
            let at = format!("exact.tsv {function}(None, {args})");
            let got = f(None, args)?;
            if err != "-" {
                report.error_rows += 1;
                check_error(&got, err, &at)?;
                continue;
            }
            let Ok(Out::Text(s)) = got else {
                return Err(format!("{at}: expected text value"));
            };
            if s != expected {
                return Err(format!("{at}: route O: got {s:?}, oracle {expected:?}"));
            }
            if let Some(x) = opt(x_str)? {
                report.x_rows += 1;
                let factor = if s.split(';').count() == 4 {
                    let [_, fac, pi_s, _] = split_n(&s, ';')?;
                    let (n, d) = fac.split_once('/').unwrap_or((fac, "1"));
                    num(n)? / num(d)? * core::f64::consts::PI.powi(pi_s.parse().unwrap_or(0))
                } else {
                    f64::NAN
                };
                if !within((factor - x).abs(), 8.0 * f64::EPSILON * x.abs()) {
                    return Err(format!("{at}: route X: factor {factor:e}, scipy {x:e}"));
                }
            }
        }
        if report.rows == 0 {
            return Err(format!("exact.tsv: no rows of {function}"));
        }
        Ok(report)
    }

    pub(crate) fn replay<T, F>(function: &str, f: F) -> Result<Report, String>
    where
        T: Float,
        F: Fn(Option<T>, &str) -> Result<Result<Out<T>, Error>, String>,
    {
        let file = if T::MANTISSA_DIGITS == 53 {
            "values.tsv"
        } else {
            "values_f32.tsv"
        };
        let report = replay_float(file, function, &f)?;
        if report.rows > 0 {
            Ok(report)
        } else {
            replay_exact(function, &f)
        }
    }
}

mod fixtures {
    use super::common;
    use common::{Out, pair, split_n, unit_of, unit_text};
    use ricemath_units_glue::{
        Argument, Dimension, Error, Float, Rational, Role, Unit, arguments, check_argument,
        conversion, convert, convert_exact, convert_slice, convert_text, converter, factor_value,
        find_argument, find_prefix, find_unit, format_base, parse_unit, power, product, quotient,
        root, symbol_of,
    };

    fn text(u: Result<Unit, Error>) -> Result<Out<f64>, Error> {
        u.map(|u| Out::Text(unit_text(&u)))
    }

    fn int_arg(s: &str) -> Result<(Unit, i32), String> {
        let (spec, k) = pair(s)?;
        Ok((
            unit_of(spec)?,
            k.parse().map_err(|e| format!("{k:?}: {e}"))?,
        ))
    }

    fn req<T: Float>(v: Option<T>) -> Result<T, String> {
        v.ok_or_else(|| "missing float value".to_string())
    }

    fn role(argument: &Argument) -> &'static str {
        match argument.role {
            Role::Input => "input",
            Role::Output => "output",
        }
    }

    fn report_product() -> Result<common::Report, String> {
        common::replay::<f64, _>("product", |_, s| {
            let (a, b) = pair(s)?;
            Ok(text(product(&unit_of(a)?, &unit_of(b)?)))
        })
    }

    fn report_quotient() -> Result<common::Report, String> {
        common::replay::<f64, _>("quotient", |_, s| {
            let (a, b) = pair(s)?;
            Ok(text(quotient(&unit_of(a)?, &unit_of(b)?)))
        })
    }

    fn report_power() -> Result<common::Report, String> {
        common::replay::<f64, _>("power", |_, s| {
            let (u, k) = int_arg(s)?;
            Ok(text(power(&u, k)))
        })
    }

    fn report_root() -> Result<common::Report, String> {
        common::replay::<f64, _>("root", |_, s| {
            let (u, n) = int_arg(s)?;
            Ok(text(root(&u, n)))
        })
    }

    fn report_factor_value<T: Float>() -> Result<common::Report, String> {
        common::replay::<T, _>("factor_value", |_, s| {
            Ok(factor_value::<T>(&unit_of(s)?).map(Out::Value))
        })
    }

    fn report_conversion() -> Result<common::Report, String> {
        common::replay::<f64, _>("conversion", |_, s| {
            let (a, b) = pair(s)?;
            Ok(conversion(&unit_of(a)?, &unit_of(b)?)
                .map(|c| Out::Text(common::conversion_text(&c))))
        })
    }

    fn report_converter<T: Float>() -> Result<common::Report, String> {
        common::replay::<T, _>("converter", |v, s| {
            let (a, b) = pair(s)?;
            let val = req(v)?;
            Ok(converter::<T>(&unit_of(a)?, &unit_of(b)?)
                .and_then(|c| c.apply(val))
                .map(Out::Value))
        })
    }

    fn report_convert_slice<T: Float>() -> Result<common::Report, String> {
        common::replay::<T, _>("convert_slice", |v, s| {
            let (a, b) = pair(s)?;
            let mut x = [req(v)?];
            Ok(convert_slice(&mut x, &unit_of(a)?, &unit_of(b)?).map(|()| Out::Value(x[0])))
        })
    }

    fn report_convert<T: Float>() -> Result<common::Report, String> {
        common::replay::<T, _>("convert", |v, s| {
            let (a, b) = pair(s)?;
            Ok(convert(req(v)?, &unit_of(a)?, &unit_of(b)?).map(Out::Value))
        })
    }

    fn report_convert_exact() -> Result<common::Report, String> {
        common::replay::<f64, _>("convert_exact", |_, s| {
            let [val, from, to] = split_n(s, ',')?;
            let (n, d) = val.split_once('/').ok_or_else(|| format!("bad {val:?}"))?;
            let v = Rational::new(
                n.parse().map_err(|e| format!("{n:?}: {e}"))?,
                d.parse().map_err(|e| format!("{d:?}: {e}"))?,
            )
            .map_err(|e| format!("{val:?}: {e:?}"))?;
            Ok(convert_exact(v, &unit_of(from)?, &unit_of(to)?).map(|r| Out::Text(r.to_string())))
        })
    }

    fn report_format_base() -> Result<common::Report, String> {
        common::replay::<f64, _>("format_base", |_, s| {
            let parts = split_n::<8>(s, ',')?;
            let mut exponents = [0_i32; 7];
            for (slot, raw) in exponents.iter_mut().zip(parts.iter().take(7)) {
                *slot = raw.parse().map_err(|e| format!("{raw:?}: {e}"))?;
            }
            let d = Dimension { exponents };
            let len: usize = parts[7].parse().map_err(|e| format!("{}: {e}", parts[7]))?;
            let mut buf = vec![0_u8; len];
            Ok(format_base(d, &mut buf).map(|t| Out::Text(t.to_string())))
        })
    }

    fn report_symbol_of() -> Result<common::Report, String> {
        common::replay::<f64, _>("symbol_of", |_, s| {
            Ok(symbol_of(&unit_of(s)?).map(|t| Out::Text(t.to_string())))
        })
    }

    fn report_find_unit() -> Result<common::Report, String> {
        common::replay::<f64, _>("find_unit", |_, s| {
            Ok(find_unit(s).map(|u| Out::Text(unit_text(&u))))
        })
    }

    fn report_find_prefix() -> Result<common::Report, String> {
        common::replay::<f64, _>("find_prefix", |_, s| {
            Ok(
                find_prefix(s)
                    .map(|p| Out::Text(format!("{}|{}|{}", p.symbol, p.name, p.exponent))),
            )
        })
    }

    fn report_parse_unit() -> Result<common::Report, String> {
        common::replay::<f64, _>("parse_unit", |_, s| {
            Ok(parse_unit(s).map(|u| Out::Text(unit_text(&u))))
        })
    }

    fn report_convert_text<T: Float>() -> Result<common::Report, String> {
        common::replay::<T, _>("convert_text", |v, s| {
            let (a, b) = pair(s)?;
            Ok(convert_text(req(v)?, a, b).map(Out::Value))
        })
    }

    fn report_arguments() -> Result<common::Report, String> {
        common::replay::<f64, _>("arguments", |_, s| {
            let [a0, a1, a2] = split_n(s, ',')?;
            Ok(arguments(a0, a1, a2).map(|rows| {
                Out::Text(format!(
                    "{}|{}",
                    rows.len(),
                    rows.iter()
                        .map(|x| format!("{}:{}", x.name, role(x)))
                        .collect::<Vec<_>>()
                        .join(",")
                ))
            }))
        })
    }

    fn report_find_argument() -> Result<common::Report, String> {
        common::replay::<f64, _>("find_argument", |_, s| {
            let [a0, a1, a2, a3] = split_n(s, ',')?;
            Ok(find_argument(a0, a1, a2, a3).map(|x| {
                Out::Text(format!(
                    "{}|{}|{}|{}",
                    role(x),
                    x.stated,
                    x.expression,
                    unit_text(&x.unit)
                ))
            }))
        })
    }

    fn report_check_argument() -> Result<common::Report, String> {
        common::replay::<f64, _>("check_argument", |_, s| {
            let [a0, a1, a2, a3, a4] = split_n(s, ',')?;
            let argument = find_argument(a0, a1, a2, a3).map_err(|e| format!("{s:?}: {e:?}"))?;
            Ok(check_argument(argument, &unit_of(a4)?)
                .map(|c| Out::Text(common::conversion_text(&c))))
        })
    }

    fn entry(name: &str, kind: &str, report: common::Report) -> String {
        let (rows, error_rows, x_rows) = report.counts();
        format!(
            "  {{\"name\":\"{name}\",\"type\":\"{kind}\",\"rows\":{rows},\"error_rows\":{error_rows},\"x_rows\":{x_rows},\"worst\":{:.3e}}}",
            report.worst
        )
    }

    pub(super) fn report() -> Result<String, String> {
        let entries = [
            entry("product", "exact", report_product()?),
            entry("quotient", "exact", report_quotient()?),
            entry("power", "exact", report_power()?),
            entry("root", "exact", report_root()?),
            entry("factor_value", "f64", report_factor_value::<f64>()?),
            entry("factor_value", "f32", report_factor_value::<f32>()?),
            entry("conversion", "exact", report_conversion()?),
            entry("converter", "f64", report_converter::<f64>()?),
            entry("converter", "f32", report_converter::<f32>()?),
            entry("convert_slice", "f64", report_convert_slice::<f64>()?),
            entry("convert_slice", "f32", report_convert_slice::<f32>()?),
            entry("convert", "f64", report_convert::<f64>()?),
            entry("convert", "f32", report_convert::<f32>()?),
            entry("convert_exact", "exact", report_convert_exact()?),
            entry("format_base", "exact", report_format_base()?),
            entry("symbol_of", "exact", report_symbol_of()?),
            entry("find_unit", "exact", report_find_unit()?),
            entry("find_prefix", "exact", report_find_prefix()?),
            entry("parse_unit", "exact", report_parse_unit()?),
            entry("convert_text", "f64", report_convert_text::<f64>()?),
            entry("convert_text", "f32", report_convert_text::<f32>()?),
            entry("arguments", "exact", report_arguments()?),
            entry("find_argument", "exact", report_find_argument()?),
            entry("check_argument", "exact", report_check_argument()?),
        ];
        Ok(format!("[\n{}\n]\n", entries.join(",\n")))
    }
}

fn main() -> io::Result<()> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "expected an output path"))?;
    let json = fixtures::report().map_err(io::Error::other)?;
    let mut output = fs::File::create(path)?;
    output.write_all(json.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::fixtures::report;

    /// Given fixture replays, when rendered twice, then both match the committed report.
    #[test]
    fn report_is_deterministic_and_matches_committed_output() {
        let first = report().unwrap();
        assert_eq!(first, report().unwrap());
        assert_eq!(first, include_str!("../docs/validation-report.json"));
    }

    /// Given the report, when entries are counted, then all exact and float types appear.
    #[test]
    fn report_contains_all_function_types_in_module_order() {
        let json = report().unwrap();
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
