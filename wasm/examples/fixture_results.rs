//! Calls the module function `call` once for every row of the fixture files and prints one `R`
//! line per row: type, function number, case, arguments, results (16 hex digits of `to_bits`),
//! status and detail field. The last line is `END <count>`. The replay under Node, Python and
//! Perl compares its own results with these lines. A `BadCall` is a failure (stderr, exit 1).
use ricemath_units_glue::algebra::{power, product};
use ricemath_units_glue::{Float, PREFIXES, Rational, UNITS, Unit};
use ricemath_units_glue_wasm::{Fault, call};
use std::process::ExitCode;

const EXACT: &str = include_str!("../../tests/fixtures/exact.tsv");
const F64: &str = include_str!("../../tests/fixtures/values.tsv");
const F32: &str = include_str!("../../tests/fixtures/values_f32.tsv");

fn num(s: &str) -> Result<f64, String> {
    s.parse().map_err(|e| format!("bad number {s:?}: {e}"))
}

fn table_unit(symbol: &str) -> Result<Unit, String> {
    let d = UNITS.iter().find(|d| d.symbol == symbol);
    d.map(|d| d.unit)
        .ok_or_else(|| format!("not a table symbol: {symbol:?}"))
}

fn prefix_unit(symbol: &str) -> Result<Unit, String> {
    let p = PREFIXES.iter().find(|p| p.symbol == symbol);
    let p = p.ok_or_else(|| format!("not a prefix: {symbol:?}"))?;
    let ten = Rational::new(10, 1).and_then(|t| t.checked_powi(p.exponent));
    ten.and_then(|f| Unit::new(ricemath_units_glue::Dimension::DIMENSIONLESS, f, 0))
        .map_err(|e| format!("prefix {symbol}: {e:?}"))
}

/// The unit of a fixture spec (the layout of `PLAN.md`, section "Fixture layout").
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
            Some((s, k)) => (s, k.parse::<i32>().map_err(|e| format!("{spec}: {e}"))?),
            None => (rest, 1),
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

fn put_big(o: &mut Vec<f64>, v: i128) {
    for ch in v.to_le_bytes().chunks_exact(4) {
        if let Ok(b) = <[u8; 4]>::try_from(ch) {
            o.push(f64::from(u32::from_le_bytes(b)));
        }
    }
}

fn put_unit(o: &mut Vec<f64>, u: &Unit) {
    o.extend(u.dimension().exponents.iter().map(|e| f64::from(*e)));
    o.push(f64::from(u.pi()));
    for r in [u.factor(), u.offset()] {
        put_big(o, r.numer());
        put_big(o, r.denom());
    }
    o.push(0.0);
}

fn put_spec(o: &mut Vec<f64>, spec: &str) -> Result<(), String> {
    put_unit(o, &unit_of(spec)?);
    Ok(())
}

fn put_text(o: &mut Vec<f64>, s: &str) {
    o.extend(s.bytes().map(f64::from));
}

fn put_lp(o: &mut Vec<f64>, s: &str) {
    o.push(f64::from(u32::try_from(s.len()).unwrap_or(u32::MAX)));
    put_text(o, s);
}

/// The function number and the argument list of a float row.
fn float_args(name: &str, value: &str, units: &str) -> Result<(u32, Vec<f64>), String> {
    let mut a = Vec::new();
    match name {
        "factor_value" => {
            put_spec(&mut a, units)?;
            Ok((4, a))
        }
        "convert_text" => {
            let (from, to) = units.split_once(',').ok_or("no pair")?;
            a.push(num(value)?);
            put_lp(&mut a, from);
            put_text(&mut a, to);
            Ok((13, a))
        }
        "convert" | "converter" | "convert_slice" => {
            let (from, to) = units.split_once(',').ok_or("no pair")?;
            a.push(num(value)?);
            put_spec(&mut a, from)?;
            put_spec(&mut a, to)?;
            Ok((6, a))
        }
        _ => Err(format!("unknown function {name}")),
    }
}

fn rational_of(s: &str) -> Result<(i128, i128), String> {
    let (n, d) = s
        .split_once('/')
        .ok_or_else(|| format!("not a rational: {s:?}"))?;
    let p = |t: &str| t.parse::<i128>().map_err(|e| format!("{s}: {e}"));
    Ok((p(n)?, p(d)?))
}

/// The function number and the argument list of an exact row.
fn exact_args(name: &str, args: &str) -> Result<(u32, Vec<f64>), String> {
    let mut a = Vec::new();
    let parts: Vec<&str> = args.split(',').collect();
    let n = match name {
        "product" | "quotient" | "conversion" => {
            let [x, y] = parts[..] else {
                return Err("not a pair".into());
            };
            put_spec(&mut a, x)?;
            put_spec(&mut a, y)?;
            [0, 1, 5][["product", "quotient", "conversion"]
                .iter()
                .position(|f| *f == name)
                .unwrap_or(0)]
        }
        "power" | "root" => {
            let [x, k] = parts[..] else {
                return Err("not a pair".into());
            };
            put_spec(&mut a, x)?;
            a.push(num(k)?);
            if name == "power" { 2 } else { 3 }
        }
        "symbol_of" => {
            put_spec(&mut a, args)?;
            9
        }
        "format_base" => {
            for p in &parts {
                a.push(num(p)?);
            }
            8
        }
        "find_unit" => {
            put_text(&mut a, args);
            10
        }
        "find_prefix" => {
            put_text(&mut a, args);
            11
        }
        "parse_unit" => {
            put_text(&mut a, args);
            12
        }
        "arguments" => {
            let [k, f, v] = parts[..] else {
                return Err("not a triple".into());
            };
            put_lp(&mut a, k);
            put_lp(&mut a, f);
            put_text(&mut a, v);
            14
        }
        "find_argument" => {
            let [k, f, v, nm] = parts[..] else {
                return Err("not four".into());
            };
            put_lp(&mut a, k);
            put_lp(&mut a, f);
            put_lp(&mut a, v);
            put_text(&mut a, nm);
            15
        }
        "check_argument" => {
            let [k, f, v, nm, spec] = parts[..] else {
                return Err("not five".into());
            };
            let row =
                ricemath_units_glue::find_argument(k, f, v, nm).map_err(|e| format!("{e:?}"))?;
            put_unit(&mut a, &row.unit);
            put_spec(&mut a, spec)?;
            16
        }
        "convert_exact" => {
            let [r, x, y] = parts[..] else {
                return Err("not a triple".into());
            };
            let (nu, de) = rational_of(r)?;
            put_big(&mut a, nu);
            put_big(&mut a, de);
            put_spec(&mut a, x)?;
            put_spec(&mut a, y)?;
            7
        }
        _ => return Err(format!("unknown function {name}")),
    };
    Ok((n, a))
}

fn hex(v: &[f64]) -> String {
    if v.is_empty() {
        return "-".into();
    }
    let t: Vec<String> = v.iter().map(|x| format!("{:016x}", x.to_bits())).collect();
    t.join(",")
}

/// The kind of a core error code of the column `error` (`Syntax@3` is `Syntax`).
fn kind_of(error: &str) -> Option<i32> {
    let word = error.split([':', '@']).next()?;
    Some(match word {
        "InvalidInput" => 1,
        "Syntax" => 2,
        "UnknownUnit" => 3,
        "PrefixNotAllowed" => 4,
        "AffineInCompound" => 5,
        "DimensionMismatch" => 6,
        "NoValue" => 7,
        _ => return None,
    })
}

struct Run {
    lines: Vec<String>,
    failures: Vec<String>,
}

impl Run {
    fn row<T: Float>(&mut self, kind: &str, case: usize, (f, a): (u32, Vec<f64>), error: &str) {
        let mut out = Vec::new();
        let (status, detail) = match call::<T>(f, &a, &mut out) {
            Ok(()) => (0, "-".to_string()),
            Err(Fault::BadCall(t)) => {
                self.failures
                    .push(format!("{kind} {f} {case}: BadCall {t}"));
                (100, "-".to_string())
            }
            Err(Fault::Core(c)) => {
                let d = c.detail();
                let field: Vec<u8> = d
                    .field
                    .iter()
                    .take_while(|b| **b != 0)
                    .map(|b| b.to_ne_bytes()[0])
                    .collect();
                let text = String::from_utf8_lossy(&field).into_owned();
                (d.code, if text.is_empty() { "-".into() } else { text })
            }
        };
        if error == "-" && status != 0 {
            self.failures
                .push(format!("{kind} {f} {case}: expected Ok, status {status}"));
        } else if error != "-" && kind_of(error) != Some(status & 0xff) {
            self.failures.push(format!(
                "{kind} {f} {case}: expected {error}, status {status}"
            ));
        }
        self.lines.push(format!(
            "R\t{kind}\t{f}\t{case}\t{}\t{}\t{status}\t{detail}",
            hex(&a),
            hex(&out)
        ));
    }

    fn file(&mut self, text: &str, kind: &str) {
        let mut rows = text.lines().filter(|l| !l.starts_with('#'));
        rows.next();
        for (i, l) in rows.enumerate() {
            let f: Vec<&str> = l.split('\t').collect();
            let case = i + 1;
            if kind == "exact" {
                match exact_args(f[0], f[1]) {
                    Ok(x) => self.row::<f64>(kind, case, x, f[2]),
                    Err(e) => self.failures.push(format!("{kind} {case}: {e}")),
                }
            } else {
                match float_args(f[0], f[1], f[2]) {
                    Ok(x) if kind == "f64" => self.row::<f64>(kind, case, x, f[3]),
                    Ok(x) => self.row::<f32>(kind, case, x, f[3]),
                    Err(e) => self.failures.push(format!("{kind} {case}: {e}")),
                }
            }
        }
    }
}

fn main() -> ExitCode {
    let mut run = Run {
        lines: Vec::new(),
        failures: Vec::new(),
    };
    run.file(EXACT, "exact");
    run.file(F64, "f64");
    run.file(F32, "f32");
    if !run.failures.is_empty() {
        for f in run.failures.iter().take(2000) {
            eprintln!("{f}");
        }
        eprintln!("{} failed rows", run.failures.len());
        return ExitCode::FAILURE;
    }
    for l in &run.lines {
        println!("{l}");
    }
    println!("END {}", run.lines.len());
    ExitCode::SUCCESS
}
