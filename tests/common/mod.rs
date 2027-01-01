//! The fixture reader, the decoders and the replay helper, shared by every test file
//! (`mod common;`).
//!
//! [`replay`] runs one function over all its rows: the rows of `tests/fixtures/values.tsv`
//! (f64) or `values_f32.tsv` (f32) for a float function, and the rows of
//! `tests/fixtures/exact.tsv` for an exact function (call it with `T = f64`). The rules of the
//! routes O, X and P are written in the header of each fixture file and in the doc of
//! [`replay`]. The helper collects every failed check and panics at the end with the text
//! `failed rows` and the list. `tests/fixtures.rs` proves that the helper rejects wrong results.
//!
//! A function under test is given as a closure `|v, s|`: `v` is the float value of a float row
//! (`None` when the column `value` is `-`, and for an exact row) and `s` the argument text
//! (column `units` of a float row, column `args` of an exact row). A float function returns
//! [`Out::Value`]; an exact function returns [`Out::Text`], the text form of its result in the
//! layout of `PLAN.md`, section "Fixture layout". The decoders [`args`], [`unit_of`] and the
//! writers [`unit_text`] and [`conversion_text`] do the layout. Examples:
//! `|_, s| { let (a, b) = common::pair(s); product(&common::unit_of(a), &common::unit_of(b)).map(|u| Out::Text(common::unit_text(&u))) }`,
//! `|v, s| { let (a, b) = common::pair(s); convert(v.unwrap(), &common::unit_of(a), &common::unit_of(b)).map(Out::Value) }`.
//!
//! Every item here is reachable from [`replay`] (it checks the decoders on a fixed probe), so
//! a test file that calls it uses them all (no dead code in any test crate).

use std::fs;
use std::path::PathBuf;

use ricemath_units_glue::algebra::{power, product};
use ricemath_units_glue::{Conversion, Error, Float, Fraction, PREFIXES, UNITS, Unit};

/// One data row of a fixture file.
#[derive(Clone, Debug)]
pub(crate) struct Row {
    /// The function name.
    pub(crate) function: String,
    /// The argument text: column `units` of a float row, `args` of an exact row.
    pub(crate) text: String,
    /// The float value of a float row (`None` for `-` and for an exact row).
    pub(crate) value: Option<f64>,
    /// `None`, or the expected error code (`NoValue`, `InvalidInput:<name>`, `Syntax@<p>`, ...).
    pub(crate) error: Option<String>,
    /// Route O of a float row (rounded to `f64`); NaN otherwise.
    pub(crate) o: f64,
    /// The scale of the bound of a float row.
    pub(crate) scale: f64,
    /// The tolerance factor of the bound of a float row.
    pub(crate) k: f64,
    /// Route X of a float row, or the route X factor of a unit result of an exact row.
    pub(crate) x: Option<f64>,
    /// Route O of an exact row: the value text; empty otherwise.
    pub(crate) expected: String,
}

fn num(field: &str) -> f64 {
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad number {field:?}: {e}"))
}

fn opt(field: &str) -> Option<f64> {
    (field != "-").then(|| num(field))
}

/// The name of the fixture file of the float type `T`.
pub(crate) fn file_of<T: Float>() -> &'static str {
    if T::MANTISSA_DIGITS == 53 {
        "values.tsv"
    } else {
        "values_f32.tsv"
    }
}

fn read(name: &str) -> String {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
        .iter()
        .collect();
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn error_of(field: &str) -> Option<String> {
    (field != "-").then(|| field.to_string())
}

fn float_row(name: &str, l: &str) -> Row {
    let f: Vec<&str> = l.split('\t').collect();
    assert_eq!(f.len(), 8, "{name}: bad row {l:?}");
    let ok = f[3] == "-";
    Row {
        function: f[0].to_string(),
        text: f[2].to_string(),
        value: opt(f[1]),
        error: error_of(f[3]),
        o: if ok { num(f[4]) } else { f64::NAN },
        scale: if ok { num(f[5]) } else { f64::NAN },
        k: if ok { num(f[6]) } else { f64::NAN },
        x: opt(f[7]),
        expected: String::new(),
    }
}

fn exact_row(l: &str) -> Row {
    let f: Vec<&str> = l.split('\t').collect();
    assert_eq!(f.len(), 5, "exact.tsv: bad row {l:?}");
    Row {
        function: f[0].to_string(),
        text: f[1].to_string(),
        value: None,
        error: error_of(f[2]),
        o: f64::NAN,
        scale: f64::NAN,
        k: f64::NAN,
        x: opt(f[4]),
        expected: if f[2] == "-" {
            f[3].to_string()
        } else {
            String::new()
        },
    }
}

/// Reads every data row of the float fixture file of the type `T` (the `#` lines are the
/// header).
pub(crate) fn rows<T: Float>() -> Vec<Row> {
    let name = file_of::<T>();
    let text = read(name);
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns = "function\tvalue\tunits\terror\to\tscale\tk\tx";
    assert_eq!(lines.next(), Some(columns), "{name}: column line");
    lines.map(|l| float_row(name, l)).collect()
}

/// Reads every data row of `exact.tsv`.
pub(crate) fn exact_rows() -> Vec<Row> {
    let text = read("exact.tsv");
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(
        lines.next(),
        Some("function\targs\terror\tvalue\tx"),
        "exact.tsv: column line"
    );
    lines.map(exact_row).collect()
}

/// The comma-separated parts of an argument text.
pub(crate) fn args(s: &str) -> Vec<&str> {
    s.split(',').collect()
}

/// The two parts of an argument text `a,b`.
pub(crate) fn pair(s: &str) -> (&str, &str) {
    s.split_once(',')
        .unwrap_or_else(|| panic!("not a pair: {s:?}"))
}

fn table_unit(symbol: &str) -> Unit {
    UNITS
        .iter()
        .find(|d| d.symbol == symbol)
        .map_or_else(|| panic!("not a table symbol: {symbol:?}"), |d| d.unit)
}

fn prefix_unit(symbol: &str) -> Unit {
    let p = PREFIXES
        .iter()
        .find(|p| p.symbol == symbol)
        .unwrap_or_else(|| panic!("not a prefix: {symbol:?}"));
    let ten = Fraction::new(10, 1).and_then(|t| t.checked_powi(p.exponent));
    let ten = ten.unwrap_or_else(|| panic!("prefix {symbol}: no exact power of 10"));
    Unit::new(ricemath_units_glue::Dimension::DIMENSIONLESS, ten, 0)
        .unwrap_or_else(|e| panic!("prefix {symbol}: {e:?}"))
}

/// The unit of a fixture spec: `1`, one table symbol (an affine unit too), or items
/// `[prefix|]symbol[^int]` joined by one space, multiplied by the algebra of the crate (the
/// layout of `PLAN.md`, section "Fixture layout").
pub(crate) fn unit_of(spec: &str) -> Unit {
    if spec == "1" {
        return Unit::ONE;
    }
    if !spec.contains([' ', '|', '^']) {
        return table_unit(spec);
    }
    let mut out = Unit::ONE;
    for item in spec.split(' ') {
        let (pre, rest) = item
            .split_once('|')
            .map_or((None, item), |(p, r)| (Some(p), r));
        let (sym, k) = rest.split_once('^').map_or((rest, 1), |(s, k)| {
            (s, k.parse().unwrap_or_else(|e| panic!("{spec}: {e}")))
        });
        let mut base = table_unit(sym);
        if let Some(p) = pre {
            base = product(&prefix_unit(p), &base).unwrap_or_else(|e| panic!("{spec}: {e:?}"));
        }
        let part = power(&base, k).unwrap_or_else(|e| panic!("{spec}: {e:?}"));
        out = product(&out, &part).unwrap_or_else(|e| panic!("{spec}: {e:?}"));
    }
    out
}

/// The text of a unit: `d0,...,d6;num/den;pi;onum/oden`.
pub(crate) fn unit_text(u: &Unit) -> String {
    let d: Vec<String> = u
        .dimension()
        .exponents
        .iter()
        .map(ToString::to_string)
        .collect();
    format!(
        "{};{};{};{}",
        d.join(","),
        fraction_text(u.factor()),
        u.pi(),
        fraction_text(u.offset())
    )
}

/// The text of a conversion: `num/den;pi;znum/zden`.
pub(crate) fn conversion_text(c: &Conversion) -> String {
    format!(
        "{};{};{}",
        fraction_text(c.ratio()),
        c.pi(),
        fraction_text(c.zero())
    )
}

/// The fraction as `p/q`, also for an integer: the form of the fixtures.
pub(crate) fn fraction_text(f: Fraction) -> String {
    format!("{}/{}", f.numer(), f.denom())
}

/// The result of a function under test.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Out<T> {
    /// The value of a float function.
    Value(T),
    /// The text form of the result of an exact function.
    Text(String),
}

/// Checks the decoders on a fixed probe (this keeps every decoder in use in each test crate).
fn check_decoders() {
    let psi = unit_of("lbf in^-2");
    assert_eq!(psi, table_unit("psi"));
    assert_eq!(unit_text(&unit_of("k|m")), "0,1,0,0,0,0,0;1000/1;0;0/1");
    assert_eq!(unit_text(&unit_of("degC")), "0,0,0,0,1,0,0;1/1;0;5463/20");
    assert_eq!(unit_of("1"), Unit::ONE);
    let c = ricemath_units_glue::algebra::conversion(&unit_of("atm"), &unit_of("torr"));
    assert_eq!(
        c.map(|c| conversion_text(&c)),
        Ok("760/1;0;0/1".to_string())
    );
    assert_eq!(pair("a b,c"), ("a b", "c"));
    assert_eq!(args("x,y,z").len(), 3);
    let kinds: [Out<f64>; 2] = [Out::Value(1.0), Out::Text("1".to_string())];
    assert_ne!(kinds[0], kinds[1]);
}

/// What a replay did. A test compares the counts with the numbers of the fixture.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Report {
    /// The rows of the function.
    pub(crate) rows: usize,
    /// The rows that must give an error.
    pub(crate) error_rows: usize,
    /// The rows with a route X value.
    pub(crate) x_rows: usize,
    /// The largest error of route O of a float function, in units of `eps * scale + tiny` of
    /// its row (the bound is `k`); 0 for an exact function.
    pub(crate) worst: f64,
}

impl Report {
    /// `(rows, error_rows, x_rows)`: the counts that a test compares with the fixture.
    pub(crate) fn counts(&self) -> (usize, usize, usize) {
        (self.rows, self.error_rows, self.x_rows)
    }
}

/// `err <= bound`, false for NaN: the form of every bound check of the helper.
fn within(err: f64, bound: f64) -> bool {
    err <= bound
}

/// The code of an error, in the form of the fixture column `error`.
pub(crate) fn code(e: &Error) -> String {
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

/// The checks of one float value row; failures go to `failures`.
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

/// The factor of a unit text (`num/den` times `pi^pi`) in `f64`.
fn factor_of(text: &str) -> f64 {
    let f: Vec<&str> = text.split(';').collect();
    let (n, d) = f[1].split_once('/').unwrap_or((f[1], "1"));
    let pi: i32 = f[2].parse().unwrap_or(0);
    num(n) / num(d) * core::f64::consts::PI.powi(pi)
}

/// The checks of one exact value row; failures go to `failures`.
fn exact_checks(r: &Row, s: &str, report: &mut Report, failures: &mut Vec<String>, at: &str) {
    if s != r.expected {
        failures.push(format!("{at}: route O: got {s:?}, oracle {:?}", r.expected));
    }
    if let Some(x) = r.x {
        report.x_rows += 1;
        let f = if s.split(';').count() == 4 {
            factor_of(s)
        } else {
            f64::NAN
        };
        if !within((f - x).abs(), 8.0 * f64::EPSILON * x.abs()) {
            failures.push(format!("{at}: route X: factor {f:e}, scipy {x:e}"));
        }
    }
}

/// Replays every row of `function` through `f(v, s)`, in the type `T`.
///
/// - Column `error`: the error of the function must have this code ([`code`]: `NoValue`,
///   `InvalidInput:<name>`, `Syntax@<byte>`, `UnknownUnit@<byte>`, `PrefixNotAllowed@<byte>`,
///   `AffineInCompound@<byte>`, `DimensionMismatch`).
/// - A float row (`values.tsv` or `values_f32.tsv`), route O: `|y - o| <= k * (eps * scale +
///   tiny)` (`tiny` the smallest normal value of `T`); route X: `|y - x| <= bound + |x - o|`
///   where the row has an `x`.
/// - An exact row (`exact.tsv`, used when the float file has no row of `function`): route O:
///   the text equals the column `value`; route X (a unit result with an `x`): the factor of
///   the text is within `8 eps |x|` of `x`.
pub(crate) fn replay<T, F>(function: &str, f: F) -> Report
where
    T: Float,
    F: Fn(Option<T>, &str) -> Result<Out<T>, Error>,
{
    check_decoders();
    let mut all: Vec<Row> = rows::<T>()
        .into_iter()
        .filter(|r| r.function == function)
        .collect();
    let file = if all.is_empty() {
        all = exact_rows()
            .into_iter()
            .filter(|r| r.function == function)
            .collect();
        "exact.tsv"
    } else {
        file_of::<T>()
    };
    let mut report = Report::default();
    let mut failures = Vec::new();
    for r in &all {
        report.rows += 1;
        let at = format!("{file} {function}({:?}, {})", r.value, r.text);
        let got = f(r.value.map(T::from_f64), &r.text);
        if let Some(want) = &r.error {
            report.error_rows += 1;
            match &got {
                Err(e) if code(e) == *want => {}
                other => failures.push(format!("{at}: expected {want}, got {other:?}")),
            }
            continue;
        }
        match got {
            Ok(Out::Value(y)) if r.expected.is_empty() => {
                float_checks::<T>(r, y.to_f64(), &mut report, &mut failures, &at);
            }
            Ok(Out::Text(s)) if !r.expected.is_empty() => {
                exact_checks(r, &s, &mut report, &mut failures, &at);
            }
            other => failures.push(format!("{at}: wrong kind of result: {other:?}")),
        }
    }
    assert!(report.rows > 0, "{file}: no rows of {function}");
    assert!(
        failures.is_empty(),
        "{file} {function}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
    report
}
