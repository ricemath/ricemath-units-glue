//! Calls the module function `call` once for every row of the fixture files and prints one `R`
//! line per row: type, function number, case, arguments, results (16 hex digits of `to_bits`),
//! status and detail field. The last line is `END <count>`. The replay under Node, Python and
//! Perl compares its own results with these lines. A `BadCall` is a failure (stderr, exit 1).
use ricemath_units_glue::algebra::{power, product};
use ricemath_units_glue::{Float, PREFIXES, Rational, UNITS, Unit};
use ricemath_units_glue_wasm::{Fault, call};
use std::io::{self, Write};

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

/// Encode fixture columns into the numbered ABI without the shared test decoder.
fn arguments(name: &str, value: &str, text: &str) -> Result<(u32, Vec<f64>), String> {
    let name = match name {
        "converter" | "convert_slice" => "convert",
        _ => name,
    };
    let f = ricemath_units_glue_wasm::FUNCTION_NAMES
        .iter()
        .position(|n| n.to_bytes() == name.as_bytes())
        .and_then(|n| u32::try_from(n).ok())
        .ok_or("unknown function")?;
    let mut a = Vec::new();
    if matches!(f, 6 | 13) {
        a.push(num(value)?);
    }
    if matches!(f, 10..=12) {
        put_text(&mut a, text);
        return Ok((f, a));
    }
    let parts: Vec<&str> = text.split(',').collect();
    if f == 16 {
        let [k, n, v, field, spec] = parts.as_slice() else {
            return Err("not five".into());
        };
        let row =
            ricemath_units_glue::find_argument(k, n, v, field).map_err(|e| format!("{e:?}"))?;
        put_unit(&mut a, &row.unit);
        put_spec(&mut a, spec)?;
        return Ok((f, a));
    }
    let codecs = match f {
        0 | 1 | 5 | 6 => "uu",
        2 | 3 => "un",
        4 | 9 => "u",
        7 => "ruu",
        8 => "nnnnnnnn",
        13 => "lt",
        14 => "llt",
        15 => "lllt",
        _ => return Err("unknown function".into()),
    };
    if parts.len() != codecs.len() {
        return Err("wrong fixture argument count".into());
    }
    for (part, codec) in parts.iter().zip(codecs.bytes()) {
        match codec {
            b'u' => put_spec(&mut a, part)?,
            b'n' => a.push(num(part)?),
            b'l' => put_lp(&mut a, part),
            b't' => put_text(&mut a, part),
            _ => {
                let (n, d) = part.split_once('/').ok_or("not a rational")?;
                for limb in [n, d] {
                    put_big(&mut a, limb.parse().map_err(|e| format!("{part}: {e}"))?);
                }
            }
        }
    }
    Ok((f, a))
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

// The ABI rejects the first offset-bearing input unit before the core operation.
fn offset_error(f: u32, a: &[f64]) -> Option<(i32, &'static str)> {
    let inputs: &[(usize, i32, &str)] = match f {
        0 | 1 => &[(0, 257, "a"), (25, 513, "b")],
        2..=4 | 9 => &[(0, 257, "u")],
        5 => &[(0, 257, "from"), (25, 513, "to")],
        6 => &[(1, 513, "from"), (26, 769, "to")],
        7 => &[(8, 513, "from"), (33, 769, "to")],
        16 => &[(0, 257, "argument"), (25, 513, "unit")],
        _ => &[],
    };
    inputs.iter().find_map(|(start, code, field)| {
        a.get(start + 16..start + 20)
            .filter(|limbs| limbs.iter().any(|x| x.to_bits() != 0))
            .map(|_| (*code, *field))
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
        if let Some((code, field)) = offset_error(f, &a) {
            if status != code || detail != field {
                self.failures
                    .push(format!("{kind} {f} {case}: expected ABI {code} {field}"));
            }
        } else if error == "-" && status != 0 {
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
            if let [name, args, error, _, _] = f.as_slice() {
                match arguments(name, "-", args) {
                    Ok(x) => self.row::<f64>(kind, case, x, error),
                    Err(e) => self.failures.push(format!("{kind} {case}: {e}")),
                }
            } else if let [name, value, units, error, _, _, _, _] = f.as_slice() {
                match arguments(name, value, units) {
                    Ok(x) if kind == "f64" => self.row::<f64>(kind, case, x, error),
                    Ok(x) => self.row::<f32>(kind, case, x, error),
                    Err(e) => self.failures.push(format!("{kind} {case}: {e}")),
                }
            } else {
                self.failures
                    .push(format!("{kind} {case}: invalid fixture columns"));
            }
        }
    }
}

fn main() -> Result<(), String> {
    let mut run = Run {
        lines: Vec::new(),
        failures: Vec::new(),
    };
    run.file(EXACT, "exact");
    run.file(F64, "f64");
    run.file(F32, "f32");
    if !run.failures.is_empty() {
        return Err(format!(
            "{} failed rows: {}",
            run.failures.len(),
            run.failures.join("\n")
        ));
    }
    let mut out = io::BufWriter::new(io::stdout().lock());
    for l in &run.lines {
        writeln!(out, "{l}").map_err(|e| e.to_string())?;
    }
    writeln!(out, "END {}", run.lines.len()).map_err(|e| e.to_string())?;
    out.flush().map_err(|e| e.to_string())
}
