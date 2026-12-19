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

    pub(crate) struct Row {
        pub(crate) function: String,
        pub(crate) text: String,
        pub(crate) value: Option<f64>,
        pub(crate) error: Option<String>,
        pub(crate) o: f64,
        pub(crate) scale: f64,
        pub(crate) k: f64,
        pub(crate) x: Option<f64>,
        pub(crate) expected: String,
    }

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

    pub(crate) fn file_of<T: Float>() -> &'static str {
        if T::MANTISSA_DIGITS == 53 {
            "values.tsv"
        } else {
            "values_f32.tsv"
        }
    }

    fn read(name: &str) -> Result<String, String> {
        let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
            .iter()
            .collect();
        fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
    }

    fn error_of(field: &str) -> Option<String> {
        (field != "-").then(|| field.to_string())
    }

    fn float_row(name: &str, line: &str) -> Result<Row, String> {
        let mut fields = line.split('\t');
        let f0 = fields.next();
        let f1 = fields.next();
        let f2 = fields.next();
        let f3 = fields.next();
        let f4 = fields.next();
        let f5 = fields.next();
        let f6 = fields.next();
        let f7 = fields.next();
        let extra = fields.next();
        let (Some(f0), Some(f1), Some(f2), Some(f3), Some(f4), Some(f5), Some(f6), Some(f7), None) =
            (f0, f1, f2, f3, f4, f5, f6, f7, extra)
        else {
            return Err(format!("{name}: bad row {line:?}"));
        };
        let ok = f3 == "-";
        Ok(Row {
            function: f0.to_string(),
            text: f2.to_string(),
            value: opt(f1)?,
            error: error_of(f3),
            o: if ok { num(f4)? } else { f64::NAN },
            scale: if ok { num(f5)? } else { f64::NAN },
            k: if ok { num(f6)? } else { f64::NAN },
            x: opt(f7)?,
            expected: String::new(),
        })
    }

    fn exact_row(line: &str) -> Result<Row, String> {
        let mut fields = line.split('\t');
        let f0 = fields.next();
        let f1 = fields.next();
        let f2 = fields.next();
        let f3 = fields.next();
        let f4 = fields.next();
        let extra = fields.next();
        let (Some(f0), Some(f1), Some(f2), Some(f3), Some(f4), None) = (f0, f1, f2, f3, f4, extra)
        else {
            return Err(format!("exact.tsv: bad row {line:?}"));
        };
        Ok(Row {
            function: f0.to_string(),
            text: f1.to_string(),
            value: None,
            error: error_of(f2),
            o: f64::NAN,
            scale: f64::NAN,
            k: f64::NAN,
            x: opt(f4)?,
            expected: if f2 == "-" {
                f3.to_string()
            } else {
                String::new()
            },
        })
    }

    fn rows<T: Float>() -> Result<Vec<Row>, String> {
        let name = file_of::<T>();
        let text = read(name)?;
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns = "function\tvalue\tunits\terror\to\tscale\tk\tx";
        if lines.next() != Some(columns) {
            return Err(format!("{name}: column line"));
        }
        lines.map(|l| float_row(name, l)).collect()
    }

    fn exact_rows() -> Result<Vec<Row>, String> {
        let text = read("exact.tsv")?;
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        if lines.next() != Some("function\targs\terror\tvalue\tx") {
            return Err("exact.tsv: column line".to_string());
        }
        lines.map(exact_row).collect()
    }

    pub(crate) fn pair(s: &str) -> Result<(&str, &str), String> {
        s.split_once(',')
            .ok_or_else(|| format!("not a pair: {s:?}"))
    }

    fn table_unit(symbol: &str) -> Result<Unit, String> {
        UNITS
            .iter()
            .find(|d| d.symbol == symbol)
            .map(|d| d.unit)
            .ok_or_else(|| format!("not a table symbol: {symbol:?}"))
    }

    fn prefix_unit(symbol: &str) -> Result<Unit, String> {
        let p = PREFIXES
            .iter()
            .find(|p| p.symbol == symbol)
            .ok_or_else(|| format!("not a prefix: {symbol:?}"))?;
        let ten = Rational::new(10, 1).and_then(|t| t.checked_powi(p.exponent));
        ten.and_then(|f| Unit::new(Dimension::DIMENSIONLESS, f, 0))
            .map_err(|e| format!("prefix {symbol}: {e:?}"))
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
            if let Some(p) = pre {
                base = product(&prefix_unit(p)?, &base).map_err(|e| format!("{spec}: {e:?}"))?;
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

    fn float_checks<T: Float>(
        r: &Row,
        y: f64,
        report: &mut Report,
        failures: &mut Vec<String>,
        at: &str,
    ) {
        let unit = T::EPSILON.to_f64() * r.scale + T::MIN_POSITIVE.to_f64();
        let bound = r.k * unit;
        report.worst = report.worst.max((y - r.o).abs() / unit);
        if !within((y - r.o).abs(), bound) {
            failures.push(format!(
                "{at}: route O: got {y:e}, oracle {:e}, error {:e}, bound {bound:e}",
                r.o,
                (y - r.o).abs()
            ));
        }
        if let Some(x) = r.x {
            report.x_rows += 1;
            if !within((y - x).abs(), bound + (x - r.o).abs()) {
                failures.push(format!("{at}: route X: got {y:e}, scipy {x:e}"));
            }
        }
    }

    fn factor_of(text: &str) -> Result<f64, String> {
        let mut parts = text.split(';');
        let _dim = parts.next();
        let factor = parts
            .next()
            .ok_or_else(|| format!("missing factor in unit text {text:?}"))?;
        let pi_text = parts
            .next()
            .ok_or_else(|| format!("missing pi exponent in unit text {text:?}"))?;
        let (n, d) = factor.split_once('/').unwrap_or((factor, "1"));
        let pi: i32 = pi_text.parse().unwrap_or(0);
        Ok(num(n)? / num(d)? * core::f64::consts::PI.powi(pi))
    }

    fn exact_checks(
        r: &Row,
        s: &str,
        report: &mut Report,
        failures: &mut Vec<String>,
        at: &str,
    ) -> Result<(), String> {
        if s != r.expected {
            failures.push(format!("{at}: route O: got {s:?}, oracle {:?}", r.expected));
        }
        if let Some(x) = r.x {
            report.x_rows += 1;
            let f = if s.split(';').count() == 4 {
                factor_of(s)?
            } else {
                f64::NAN
            };
            if !within((f - x).abs(), 8.0 * f64::EPSILON * x.abs()) {
                failures.push(format!("{at}: route X: factor {f:e}, scipy {x:e}"));
            }
        }
        Ok(())
    }

    fn load_rows<T: Float>(function: &str) -> Result<(&'static str, Vec<Row>), String> {
        let float_rows: Vec<Row> = rows::<T>()?
            .into_iter()
            .filter(|r| r.function == function)
            .collect();
        if !float_rows.is_empty() {
            return Ok((file_of::<T>(), float_rows));
        }
        let exact: Vec<Row> = exact_rows()?
            .into_iter()
            .filter(|r| r.function == function)
            .collect();
        Ok(("exact.tsv", exact))
    }

    pub(crate) fn replay<T, F>(function: &str, f: F) -> Result<Report, String>
    where
        T: Float,
        F: Fn(Option<T>, &str) -> Result<Result<Out<T>, Error>, String>,
    {
        let (file, all) = load_rows::<T>(function)?;
        let mut report = Report::default();
        let mut failures = Vec::new();
        for r in &all {
            report.rows += 1;
            let at = format!("{file} {function}({:?}, {})", r.value, r.text);
            let got = f(r.value.map(T::from_f64), &r.text)?;
            if let Some(want) = &r.error {
                report.error_rows += 1;
                match &got {
                    Err(e) if code(e) == *want => {}
                    Err(e) => failures.push(format!("{at}: expected {want}, got Err({e:?})")),
                    Ok(_) => failures.push(format!("{at}: expected {want}, got Ok")),
                }
                continue;
            }
            match got {
                Ok(Out::Value(y)) if r.expected.is_empty() => {
                    float_checks::<T>(r, y.to_f64(), &mut report, &mut failures, &at);
                }
                Ok(Out::Text(s)) if !r.expected.is_empty() => {
                    exact_checks(r, &s, &mut report, &mut failures, &at)?;
                }
                Ok(_) => failures.push(format!("{at}: wrong kind of result")),
                Err(e) => failures.push(format!("{at}: unexpected error: {e:?}")),
            }
        }
        if report.rows == 0 {
            return Err(format!("{file}: no rows of {function}"));
        }
        if !failures.is_empty() {
            return Err(format!(
                "{file} {function}: {} failed rows:\n{}",
                failures.len(),
                failures.join("\n")
            ));
        }
        Ok(report)
    }
}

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

    fn int_arg(s: &str) -> Result<(Unit, i32), String> {
        let (spec, k) = pair(s)?;
        let exponent = k
            .parse()
            .map_err(|e| format!("bad integer argument {k:?}: {e}"))?;
        Ok((unit_of(spec)?, exponent))
    }

    fn require_value<T: Float>(value: Option<T>, function: &str) -> Result<T, String> {
        value.ok_or_else(|| format!("{function}: missing float value"))
    }

    fn exact_args<'a, const N: usize>(s: &'a str, function: &str) -> Result<[&'a str; N], String> {
        let mut iter = s.split(',');
        let mut out = [""; N];
        for slot in &mut out {
            *slot = iter
                .next()
                .ok_or_else(|| format!("{function}: expected {N} arguments in {s:?}"))?;
        }
        if iter.next().is_some() {
            return Err(format!("{function}: too many arguments in {s:?}"));
        }
        Ok(out)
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
            let value = require_value(v, "converter")?;
            Ok(converter::<T>(&unit_of(a)?, &unit_of(b)?)
                .and_then(|c| c.apply(value))
                .map(Out::Value))
        })
    }

    fn report_convert_slice<T: Float>() -> Result<common::Report, String> {
        common::replay::<T, _>("convert_slice", |v, s| {
            let (a, b) = pair(s)?;
            let mut x = [require_value(v, "convert_slice")?];
            Ok(convert_slice(&mut x, &unit_of(a)?, &unit_of(b)?).map(|()| Out::Value(x[0])))
        })
    }

    fn report_convert<T: Float>() -> Result<common::Report, String> {
        common::replay::<T, _>("convert", |v, s| {
            let (a, b) = pair(s)?;
            let value = require_value(v, "convert")?;
            Ok(convert(value, &unit_of(a)?, &unit_of(b)?).map(Out::Value))
        })
    }

    fn report_convert_exact() -> Result<common::Report, String> {
        common::replay::<f64, _>("convert_exact", |_, s| {
            let [value, from, to] = exact_args::<3>(s, "convert_exact")?;
            let (num, den) = value
                .split_once('/')
                .ok_or_else(|| format!("convert_exact: bad rational {value:?}"))?;
            let num: i128 = num
                .parse()
                .map_err(|e| format!("convert_exact: bad numerator {num:?}: {e}"))?;
            let den: i128 = den
                .parse()
                .map_err(|e| format!("convert_exact: bad denominator {den:?}: {e}"))?;
            let v = Rational::new(num, den)
                .map_err(|e| format!("convert_exact: invalid rational {value:?}: {e:?}"))?;
            Ok(convert_exact(v, &unit_of(from)?, &unit_of(to)?).map(|r| Out::Text(r.to_string())))
        })
    }

    fn report_format_base() -> Result<common::Report, String> {
        common::replay::<f64, _>("format_base", |_, s| {
            let parts = exact_args::<8>(s, "format_base")?;
            let mut exponents = [0_i32; 7];
            for (slot, raw) in exponents.iter_mut().zip(parts.iter().take(7)) {
                *slot = raw
                    .parse()
                    .map_err(|e| format!("format_base: bad exponent {raw:?}: {e}"))?;
            }
            let d = Dimension { exponents };
            let len: usize = parts[7]
                .parse()
                .map_err(|e| format!("format_base: bad buffer length {:?}: {e}", parts[7]))?;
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
            let value = require_value(v, "convert_text")?;
            Ok(convert_text(value, a, b).map(Out::Value))
        })
    }

    fn report_arguments() -> Result<common::Report, String> {
        common::replay::<f64, _>("arguments", |_, s| {
            let [a0, a1, a2] = exact_args::<3>(s, "arguments")?;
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
            let [a0, a1, a2, a3] = exact_args::<4>(s, "find_argument")?;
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
            let [a0, a1, a2, a3, a4] = exact_args::<5>(s, "check_argument")?;
            let argument = find_argument(a0, a1, a2, a3)
                .map_err(|e| format!("check_argument: missing fixture argument {s:?}: {e:?}"))?;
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
