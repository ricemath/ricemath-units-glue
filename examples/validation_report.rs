//! Replay all public-function fixtures and write a deterministic JSON validation report.

use std::fs;
use std::io::{self, Write};

mod fixtures {
    use std::fs;
    use std::path::PathBuf;

    use ricemath_units_glue::{
        Argument, Dimension, Error, Float, PREFIXES, Rational, Role, UNITS, Unit, arguments,
        check_argument, conversion, convert, convert_exact, convert_slice, convert_text, converter,
        factor_value, find_argument, find_prefix, find_unit, format_base, parse_unit, power,
        product, quotient, root, symbol_of,
    };

    fn split_n<const N: usize>(s: &str, sep: char) -> Result<[&str; N], String> {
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

    fn unit_of(spec: &str) -> Result<Unit, String> {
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

    fn unit_text(u: &Unit) -> String {
        let d: Vec<String> = u
            .dimension()
            .exponents
            .iter()
            .map(ToString::to_string)
            .collect();
        format!("{};{};{};{}", d.join(","), u.factor(), u.pi(), u.offset())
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

    fn within(err: f64, bound: f64) -> bool {
        err <= bound
    }

    fn check_error<V>(got: &Result<V, Error>, want: &str, at: &str) -> Result<(), String> {
        match got {
            Err(e) if code(e) == want => Ok(()),
            Err(e) => Err(format!("{at}: expected {want}, got Err({e:?})")),
            Ok(_) => Err(format!("{at}: expected {want}, got Ok")),
        }
    }

    fn entry(
        name: &str,
        kind: &str,
        rows: usize,
        error_rows: usize,
        x_rows: usize,
        worst: f64,
    ) -> String {
        format!(
            "  {{\"name\":\"{name}\",\"type\":\"{kind}\",\"rows\":{rows},\"error_rows\":{error_rows},\"x_rows\":{x_rows},\"worst\":{worst:.3e}}}"
        )
    }

    fn replay_float<T, F>(name: &str, f: F) -> Result<String, String>
    where
        T: Float,
        F: Fn(Option<T>, &str) -> Result<Result<T, Error>, String>,
    {
        let (file, kind) = if T::MANTISSA_DIGITS == 53 {
            ("values.tsv", "f64")
        } else {
            ("values_f32.tsv", "f32")
        };
        let text = read_fixture(file)?;
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        if lines.next() != Some("function\tvalue\tunits\terror\to\tscale\tk\tx") {
            return Err(format!("{file}: column line"));
        }
        let (mut rows, mut error_rows, mut x_rows, mut worst) =
            (0_usize, 0_usize, 0_usize, 0.0_f64);
        for line in lines {
            let [fn_name, val, units, err, o_str, scale_str, k_str, x_str] = split_n(line, '\t')?;
            if fn_name != name {
                continue;
            }
            rows += 1;
            let value = opt(val)?;
            let at = format!("{file} {name}({value:?}, {units})");
            let got = f(value.map(T::from_f64), units)?;
            if err != "-" {
                error_rows += 1;
                check_error(&got, err, &at)?;
                continue;
            }
            let y = got
                .map_err(|e| format!("{at}: unexpected error: {e:?}"))?
                .to_f64();
            let (o, scale, k) = (num(o_str)?, num(scale_str)?, num(k_str)?);
            let unit = T::EPSILON.to_f64() * scale + T::MIN_POSITIVE.to_f64();
            let bound = k * unit;
            worst = worst.max((y - o).abs() / unit);
            if !within((y - o).abs(), bound) {
                return Err(format!("{at}: route O: got {y:e}, oracle {o:e}"));
            }
            if let Some(x) = opt(x_str)? {
                x_rows += 1;
                if !within((y - x).abs(), bound + (x - o).abs()) {
                    return Err(format!("{at}: route X: got {y:e}, scipy {x:e}"));
                }
            }
        }
        if rows == 0 {
            return Err(format!("{file}: no rows of {name}"));
        }
        Ok(entry(name, kind, rows, error_rows, x_rows, worst))
    }

    fn factor_of(text: &str) -> Result<f64, String> {
        let [_, factor, pi_text, _] = split_n(text, ';')?;
        let (n, d) = factor.split_once('/').unwrap_or((factor, "1"));
        let pi: i32 = pi_text.parse().unwrap_or(0);
        Ok(num(n)? / num(d)? * core::f64::consts::PI.powi(pi))
    }

    fn replay_exact<F>(name: &str, f: F) -> Result<String, String>
    where
        F: Fn(&str) -> Result<Result<String, Error>, String>,
    {
        let text = read_fixture("exact.tsv")?;
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        if lines.next() != Some("function\targs\terror\tvalue\tx") {
            return Err("exact.tsv: column line".to_string());
        }
        let (mut rows, mut error_rows, mut x_rows) = (0_usize, 0_usize, 0_usize);
        for line in lines {
            let [fn_name, args, err, expected, x_str] = split_n(line, '\t')?;
            if fn_name != name {
                continue;
            }
            rows += 1;
            let at = format!("exact.tsv {name}(None, {args})");
            let got = f(args)?;
            if err != "-" {
                error_rows += 1;
                check_error(&got, err, &at)?;
                continue;
            }
            let s = got.map_err(|e| format!("{at}: unexpected error: {e:?}"))?;
            if s != expected {
                return Err(format!("{at}: route O: got {s:?}, oracle {expected:?}"));
            }
            if let Some(x) = opt(x_str)? {
                x_rows += 1;
                let factor = if s.split(';').count() == 4 {
                    factor_of(&s)?
                } else {
                    f64::NAN
                };
                if !within((factor - x).abs(), 8.0 * f64::EPSILON * x.abs()) {
                    return Err(format!("{at}: route X: factor {factor:e}, scipy {x:e}"));
                }
            }
        }
        if rows == 0 {
            return Err(format!("exact.tsv: no rows of {name}"));
        }
        Ok(entry(name, "exact", rows, error_rows, x_rows, 0.0))
    }

    fn int_arg(s: &str) -> Result<(Unit, i32), String> {
        let [spec, k] = split_n(s, ',')?;
        Ok((
            unit_of(spec)?,
            k.parse().map_err(|e| format!("{k:?}: {e}"))?,
        ))
    }

    fn req<T: Float>(v: Option<T>) -> Result<T, String> {
        v.ok_or_else(|| "missing float value".to_string())
    }

    fn role(a: &Argument) -> &'static str {
        match a.role {
            Role::Input => "input",
            Role::Output => "output",
        }
    }

    fn convert_exact_row(s: &str) -> Result<Result<String, Error>, String> {
        let [value, from, to] = split_n(s, ',')?;
        let (n, d) = value
            .split_once('/')
            .ok_or_else(|| format!("bad {value:?}"))?;
        let r = Rational::new(
            n.parse().map_err(|e| format!("{n:?}: {e}"))?,
            d.parse().map_err(|e| format!("{d:?}: {e}"))?,
        )
        .map_err(|e| format!("{value:?}: {e:?}"))?;
        Ok(convert_exact(r, &unit_of(from)?, &unit_of(to)?).map(|x| x.to_string()))
    }

    fn format_base_row(s: &str) -> Result<Result<String, Error>, String> {
        let parts = split_n::<8>(s, ',')?;
        let mut exponents = [0_i32; 7];
        for (slot, raw) in exponents.iter_mut().zip(parts.iter().take(7)) {
            *slot = raw.parse().map_err(|e| format!("{raw:?}: {e}"))?;
        }
        let len: usize = parts[7].parse().map_err(|e| format!("{}: {e}", parts[7]))?;
        let mut buf = vec![0_u8; len];
        Ok(format_base(Dimension { exponents }, &mut buf).map(ToString::to_string))
    }

    fn conv_entry<T: Float>(name: &str) -> Result<String, String> {
        replay_float::<T, _>(name, |v, s| {
            let [a, b] = split_n(s, ',')?;
            let (val, u, w) = (req(v)?, unit_of(a)?, unit_of(b)?);
            match name {
                "converter" => Ok(converter::<T>(&u, &w).and_then(|c| c.apply(val))),
                "convert_slice" => {
                    let mut x = [val];
                    Ok(convert_slice(&mut x, &u, &w).map(|()| x[0]))
                }
                _ => Ok(convert(val, &u, &w)),
            }
        })
    }

    pub(super) fn report() -> Result<String, String> {
        let entries = [
            replay_exact("product", |s| {
                let [a, b] = split_n(s, ',')?;
                Ok(product(&unit_of(a)?, &unit_of(b)?).map(|u| unit_text(&u)))
            })?,
            replay_exact("quotient", |s| {
                let [a, b] = split_n(s, ',')?;
                Ok(quotient(&unit_of(a)?, &unit_of(b)?).map(|u| unit_text(&u)))
            })?,
            replay_exact("power", |s| {
                let (u, k) = int_arg(s)?;
                Ok(power(&u, k).map(|u| unit_text(&u)))
            })?,
            replay_exact("root", |s| {
                let (u, n) = int_arg(s)?;
                Ok(root(&u, n).map(|u| unit_text(&u)))
            })?,
            replay_float::<f64, _>("factor_value", |_, s| Ok(factor_value::<f64>(&unit_of(s)?)))?,
            replay_float::<f32, _>("factor_value", |_, s| Ok(factor_value::<f32>(&unit_of(s)?)))?,
            replay_exact("conversion", |s| {
                let [a, b] = split_n(s, ',')?;
                Ok(conversion(&unit_of(a)?, &unit_of(b)?)
                    .map(|c| format!("{};{};{}", c.ratio(), c.pi(), c.zero())))
            })?,
            conv_entry::<f64>("converter")?,
            conv_entry::<f32>("converter")?,
            conv_entry::<f64>("convert_slice")?,
            conv_entry::<f32>("convert_slice")?,
            conv_entry::<f64>("convert")?,
            conv_entry::<f32>("convert")?,
            replay_exact("convert_exact", convert_exact_row)?,
            replay_exact("format_base", format_base_row)?,
            replay_exact("symbol_of", |s| {
                Ok(symbol_of(&unit_of(s)?).map(ToString::to_string))
            })?,
            replay_exact("find_unit", |s| Ok(find_unit(s).map(|u| unit_text(&u))))?,
            replay_exact("find_prefix", |s| {
                Ok(find_prefix(s).map(|p| format!("{}|{}|{}", p.symbol, p.name, p.exponent)))
            })?,
            replay_exact("parse_unit", |s| Ok(parse_unit(s).map(|u| unit_text(&u))))?,
            replay_float::<f64, _>("convert_text", |v, s| {
                let [a, b] = split_n(s, ',')?;
                Ok(convert_text(req(v)?, a, b))
            })?,
            replay_float::<f32, _>("convert_text", |v, s| {
                let [a, b] = split_n(s, ',')?;
                Ok(convert_text(req(v)?, a, b))
            })?,
            replay_exact("arguments", |s| {
                let [a0, a1, a2] = split_n(s, ',')?;
                Ok(arguments(a0, a1, a2).map(|rows| {
                    let list = rows
                        .iter()
                        .map(|x| format!("{}:{}", x.name, role(x)))
                        .collect::<Vec<_>>()
                        .join(",");
                    format!("{}|{list}", rows.len())
                }))
            })?,
            replay_exact("find_argument", |s| {
                let [a0, a1, a2, a3] = split_n(s, ',')?;
                Ok(find_argument(a0, a1, a2, a3).map(|x| {
                    format!(
                        "{}|{}|{}|{}",
                        role(x),
                        x.stated,
                        x.expression,
                        unit_text(&x.unit)
                    )
                }))
            })?,
            replay_exact("check_argument", |s| {
                let [a0, a1, a2, a3, a4] = split_n(s, ',')?;
                let arg = find_argument(a0, a1, a2, a3).map_err(|e| format!("{s:?}: {e:?}"))?;
                Ok(check_argument(arg, &unit_of(a4)?)
                    .map(|c| format!("{};{};{}", c.ratio(), c.pi(), c.zero())))
            })?,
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
