//! Prints one `M` line for each conversion of a value with its standard deviation, computed by the
//! Rust library: from, to, value bits, `std_dev` bits, status (`ok` or `err:<name>`), result value
//! bits, result `std_dev` bits (16 hex digits of `to_bits`). The last line is `END <count>`. The
//! replay of Python, R, JavaScript, Perl and MATLAB compares its own results with these lines.
use ricemath_units_glue::uncertain::{Measured, convert_text_u};
use ricemath_units_glue::{Error, UNITS};
use std::io::{self, Write};

const VALUES: [f64; 3] = [1.0, -2.5, 37.0];
const DEVIATIONS: [f64; 3] = [0.0, 0.25, 1.5];
const BAD: [f64; 3] = [-1.0, f64::INFINITY, f64::NAN];

fn line(from: &str, to: &str, v: f64, s: f64) -> Option<String> {
    let head = format!(
        "M\t{from}\t{to}\t{:016x}\t{:016x}",
        v.to_bits(),
        s.to_bits()
    );
    let status = Measured::new(v, s)
        .map_err(Error::from)
        .and_then(|m| convert_text_u(m, from, to));
    match status {
        Ok(r) => Some(format!(
            "{head}\tok\t{:016x}\t{:016x}",
            r.value().to_bits(),
            r.std_dev().to_bits()
        )),
        Err(Error::DimensionMismatch { .. }) => None,
        Err(Error::InvalidInput { name, .. }) => Some(format!("{head}\terr:{name}\t-\t-")),
        Err(_) => Some(format!("{head}\terr:other\t-\t-")),
    }
}

fn main() -> Result<(), String> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut count = 0_usize;
    let mut emit = |text: String| -> Result<(), String> {
        count += 1;
        writeln!(out, "{text}").map_err(|e| e.to_string())
    };
    for a in &UNITS {
        for b in &UNITS {
            for v in VALUES {
                for s in DEVIATIONS {
                    if let Some(text) = line(a.symbol, b.symbol, v, s) {
                        emit(text)?;
                    }
                }
            }
        }
    }
    for s in BAD {
        if let Some(text) = line("m", "km", 1.0, s) {
            emit(text)?;
        }
    }
    writeln!(out, "END {count}").map_err(|e| e.to_string())?;
    out.flush().map_err(|e| e.to_string())
}
