//! Replays the fixture rows of the exported C functions through the C library and the Rust core.
#![cfg(test)]
mod tool_present;
use tool_present::tool_present;

use core::ffi::c_char;
use core::fmt::Debug;
use std::io::Write;
use std::time::Instant;

use ricemath_units_glue::algebra::{power, product};
use ricemath_units_glue::{
    self as g, Argument, Conversion, Dimension, Error, Float, Fraction, PREFIXES, Prefix, Role,
    UNITS, Unit, factor_value,
};
use ricemath_units_glue_capi::*;

const EXACT: &str = include_str!("../../tests/fixtures/exact.tsv");
const VALUES: &str = include_str!("../../tests/fixtures/values.tsv");
const VALUES_F32: &str = include_str!("../../tests/fixtures/values_f32.tsv");

type D = RmUnitsglueErrorDetail;
type U<V> = RmUnitsglueUnitOf<V>;
type Arg<V> = RmUnitsglueArgumentOf<V>;
type Pu<V> = *const U<V>;
type Lo<V, I> = <I as Lift<V>>::O;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Tw {
    F64,
    F32,
}

/// One data row: the function, the float value (float files) and the argument text.
struct Row {
    function: String,
    value: Option<f64>,
    text: String,
}

fn read(text: &str, float: bool) -> Vec<Row> {
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    lines.next();
    let row = |l: &str| {
        let f: Vec<&str> = l.split('\t').collect();
        let (value, text) = if float {
            (f[1].parse().ok(), f[2])
        } else {
            (None, f[1])
        };
        Row {
            function: f[0].to_string(),
            value,
            text: text.to_string(),
        }
    };
    lines.map(row).collect()
}

// ---- spec decoder (the layout of PLAN.md, section "Fixture layout") ----

fn table_unit(symbol: &str) -> Unit {
    UNITS
        .iter()
        .find(|d| d.symbol == symbol)
        .map(|d| d.unit)
        .unwrap()
}

fn prefix_unit(symbol: &str) -> Unit {
    let p = PREFIXES.iter().find(|p| p.symbol == symbol).unwrap();
    let ten = Fraction::new(10, 1)
        .and_then(|t| t.checked_powi(p.exponent))
        .unwrap();
    Unit::new(Dimension::DIMENSIONLESS, ten, 0).unwrap()
}

fn unit_of(spec: &str) -> Unit {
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
        let (sym, k) = rest
            .split_once('^')
            .map_or((rest, 1), |(s, k)| (s, k.parse().unwrap()));
        let mut base = table_unit(sym);
        if let Some(p) = pre {
            base = product(&prefix_unit(p), &base).unwrap();
        }
        out = product(&out, &power(&base, k).unwrap()).unwrap();
    }
    out
}

fn pair(s: &str) -> (&str, &str) {
    s.split_once(',').unwrap()
}

// ---- values as the C side sees them ----

/// A C output type: a value that nothing writes, and a text that shows every bit.
trait Out: Copy + Debug {
    fn sentinel() -> Self;
    fn flat(&self) -> String {
        format!("{self:?}")
    }
}
trait Fl: Float + Out {}

macro_rules! float_out {
    ($($t:ty: $s:expr;)*) => {$(
        impl Out for $t {
            fn sentinel() -> Self { <$t>::from_bits($s) }
            fn flat(&self) -> String { format!("{:#x}", self.to_bits()) }
        }
        impl Fl for $t {}
    )*};
}
float_out! { f64: 0x7ff8_dead_beef_0001; f32: 0x7fc0_beef; }

fn i128s(v: i128) -> RmUnitsglueI128 {
    let lo = u64::try_from(v & i128::from(u64::MAX)).unwrap();
    RmUnitsglueI128 {
        lo,
        hi: i64::try_from(v >> 64).unwrap(),
    }
}

fn cu<V: Fl>(u: &Unit, value: V) -> U<V> {
    U {
        exponents: u.dimension().exponents,
        pi: u.pi(),
        factor_num: i128s(u.factor().numer()),
        factor_den: i128s(u.factor().denom()),
        offset_num: i128s(u.offset().numer()),
        offset_den: i128s(u.offset().denom()),
        value,
    }
}

/// An input unit: the value field is ignored by the C library.
fn cin<V: Fl>(u: &Unit) -> U<V> {
    cu(u, V::from_f64(0.0))
}

fn cout<V: Fl>(u: &Unit) -> Result<U<V>, Error> {
    Ok(cu(u, factor_value::<V>(u)?))
}

fn text_of(s: &'static str) -> RmUnitsglueText {
    s.into()
}

impl<V: Fl> Out for U<V> {
    fn sentinel() -> Self {
        let n = i128s(9);
        let e = [9; 7];
        U {
            exponents: e,
            pi: 9,
            factor_num: n,
            factor_den: n,
            offset_num: n,
            offset_den: n,
            value: V::sentinel(),
        }
    }
}
impl<V: Fl> Out for Arg<V> {
    fn sentinel() -> Self {
        let t = RmUnitsglueText {
            ptr: core::ptr::null(),
            len: 99,
        };
        Arg {
            krate: t,
            function: t,
            variant: t,
            name: t,
            stated: t,
            expression: t,
            role: 9,
            unit: U::<V>::sentinel(),
        }
    }
}
impl Out for RmUnitsglueRational {
    fn sentinel() -> Self {
        RmUnitsglueRational {
            num: i128s(9),
            den: i128s(7),
        }
    }
}
impl Out for RmUnitsglueConversion {
    fn sentinel() -> Self {
        RmUnitsglueConversion {
            ratio: Out::sentinel(),
            pi: 9,
            zero: Out::sentinel(),
        }
    }
}
impl Out for RmUnitsglueText {
    fn sentinel() -> Self {
        RmUnitsglueText {
            ptr: core::ptr::null(),
            len: 99,
        }
    }
}
impl Out for RmUnitsgluePrefix {
    fn sentinel() -> Self {
        RmUnitsgluePrefix {
            symbol: Out::sentinel(),
            name: Out::sentinel(),
            exponent: 9,
        }
    }
}
impl Out for usize {
    fn sentinel() -> Self {
        0xDEAD_BEEF
    }
}

/// The C form of a core result of the float type `V`.
trait Lift<V: Fl>: Sized {
    type O: Out;
    fn lift(self) -> Result<Self::O, Error>;
}
impl<V: Fl> Lift<V> for Unit {
    type O = U<V>;
    fn lift(self) -> Result<U<V>, Error> {
        cout::<V>(&self)
    }
}
impl<V: Fl> Lift<V> for Conversion {
    type O = RmUnitsglueConversion;
    fn lift(self) -> Result<Self::O, Error> {
        Ok(self.into())
    }
}
impl<V: Fl> Lift<V> for &'static str {
    type O = RmUnitsglueText;
    fn lift(self) -> Result<Self::O, Error> {
        Ok(text_of(self))
    }
}
impl<V: Fl> Lift<V> for &'static Prefix {
    type O = RmUnitsgluePrefix;
    fn lift(self) -> Result<Self::O, Error> {
        Ok(self.into())
    }
}
impl<V: Fl> Lift<V> for &'static Argument {
    type O = Arg<V>;
    fn lift(self) -> Result<Arg<V>, Error> {
        Ok(Arg {
            krate: text_of(self.krate),
            function: text_of(self.function),
            variant: text_of(self.variant),
            name: text_of(self.name),
            stated: text_of(self.stated),
            expression: text_of(self.expression),
            role: i32::from(self.role == Role::Output),
            unit: cout::<V>(&self.unit)?,
        })
    }
}

// ---- one call of the core and of the C function ----

struct Outcome {
    want: Result<String, Error>,
    got: String,
    nothing: String,
    code: i32,
    d: D,
    /// An input unit is affine: a C unit struct cannot hold one (the library rejects it).
    affine: bool,
}

impl Outcome {
    fn with(mut self, inputs: &[&Unit]) -> Self {
        self.affine = inputs.iter().any(|u| u.is_affine());
        self
    }
}

fn outcome(
    want: Result<String, Error>,
    nothing: String,
    call: impl FnOnce(&mut D) -> (i32, String),
) -> Outcome {
    let (z, e) = ([0; 32], [0; 128]);
    let mut d = D {
        code: -1,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: z,
        reason: e,
    };
    let (code, got) = call(&mut d);
    Outcome {
        want,
        got,
        nothing,
        code,
        d,
        affine: false,
    }
}

/// The core result is the want; the C output starts as the sentinel.
fn exec<O: Out>(want: Result<O, Error>, call: impl FnOnce(*mut O, *mut D) -> i32) -> Outcome {
    let mut out = O::sentinel();
    outcome(want.map(|o| o.flat()), out.flat(), |d| {
        let code = call(&raw mut out, d);
        (code, out.flat())
    })
}

macro_rules! ffi {
    ($c:ident($($a:expr),*)) => {
        |o, d| {
            // SAFETY: each pointer is null-free, live and of the type of its parameter; `d` is writable.
            unsafe { $c($($a,)* o, d) }
        }
    };
}

fn uu<V: Fl, I: Lift<V>>(
    core: impl Fn(&Unit, &Unit) -> Result<I, Error>,
    c: unsafe extern "C" fn(Pu<V>, Pu<V>, *mut Lo<V, I>, *mut D) -> i32,
    r: &Row,
) -> Outcome {
    let (a, b) = pair(&r.text);
    let (ua, ub) = (unit_of(a), unit_of(b));
    let (ca, cb) = (cin::<V>(&ua), cin::<V>(&ub));
    exec(
        core(&ua, &ub).and_then(<I as Lift<V>>::lift),
        ffi!(c(&raw const ca, &raw const cb)),
    )
    .with(&[&ua, &ub])
}

fn ui<V: Fl>(
    core: impl Fn(&Unit, i32) -> Result<Unit, Error>,
    c: unsafe extern "C" fn(Pu<V>, i32, *mut U<V>, *mut D) -> i32,
    r: &Row,
) -> Outcome {
    let (a, k) = pair(&r.text);
    let (ua, k) = (unit_of(a), k.parse().unwrap());
    let ca = cin::<V>(&ua);
    exec(
        core(&ua, k).and_then(Lift::<V>::lift),
        ffi!(c(&raw const ca, k)),
    )
    .with(&[&ua])
}

fn u1<V: Fl, I: Lift<V>>(
    core: impl Fn(&Unit) -> Result<I, Error>,
    c: unsafe extern "C" fn(Pu<V>, *mut Lo<V, I>, *mut D) -> i32,
    r: &Row,
) -> Outcome {
    let ua = unit_of(&r.text);
    let ca = cin::<V>(&ua);
    exec(
        core(&ua).and_then(<I as Lift<V>>::lift),
        ffi!(c(&raw const ca)),
    )
    .with(&[&ua])
}

fn u1v<V: Fl>(
    core: impl Fn(&Unit) -> Result<V, Error>,
    c: unsafe extern "C" fn(Pu<V>, *mut V, *mut D) -> i32,
    r: &Row,
) -> Outcome {
    let ua = unit_of(&r.text);
    let ca = cin::<V>(&ua);
    exec(core(&ua), ffi!(c(&raw const ca))).with(&[&ua])
}

fn vuu<V: Fl>(
    core: impl Fn(V, &Unit, &Unit) -> Result<V, Error>,
    c: unsafe extern "C" fn(V, Pu<V>, Pu<V>, *mut V, *mut D) -> i32,
    r: &Row,
) -> Outcome {
    let (a, b) = pair(&r.text);
    let (ua, ub, v) = (unit_of(a), unit_of(b), V::from_f64(r.value.unwrap()));
    let (ca, cb) = (cin::<V>(&ua), cin::<V>(&ub));
    exec(core(v, &ua, &ub), ffi!(c(v, &raw const ca, &raw const cb))).with(&[&ua, &ub])
}

fn rational_of(s: &str) -> Fraction {
    let (n, d) = s.split_once('/').unwrap();
    Fraction::new(n.parse().unwrap(), d.parse().unwrap()).unwrap()
}

fn euu<V: Fl>(
    core: impl Fn(Fraction, &Unit, &Unit) -> Result<Fraction, Error>,
    c: unsafe extern "C" fn(
        *const RmUnitsglueRational,
        Pu<V>,
        Pu<V>,
        *mut RmUnitsglueRational,
        *mut D,
    ) -> i32,
    r: &Row,
) -> Outcome {
    let p: Vec<&str> = r.text.split(',').collect();
    let (x, ua, ub) = (rational_of(p[0]), unit_of(p[1]), unit_of(p[2]));
    let (cx, ca, cb) = (RmUnitsglueRational::from(x), cin::<V>(&ua), cin::<V>(&ub));
    exec(
        core(x, &ua, &ub).map(Into::into),
        ffi!(c(&raw const cx, &raw const ca, &raw const cb)),
    )
    .with(&[&ua, &ub])
}

fn tu<V: Fl>(
    core: impl Fn(&str) -> Result<Unit, Error>,
    c: unsafe extern "C" fn(*const u8, usize, *mut U<V>, *mut D) -> i32,
    r: &Row,
) -> Outcome {
    let s = r.text.as_str();
    exec(
        core(s).and_then(Lift::<V>::lift),
        ffi!(c(s.as_ptr(), s.len())),
    )
}

fn tp(
    core: impl Fn(&str) -> Result<&'static Prefix, Error>,
    c: unsafe extern "C" fn(*const u8, usize, *mut RmUnitsgluePrefix, *mut D) -> i32,
    r: &Row,
) -> Outcome {
    let s = r.text.as_str();
    exec(core(s).map(Into::into), ffi!(c(s.as_ptr(), s.len())))
}

fn vtt<V: Fl>(
    core: impl Fn(V, &str, &str) -> Result<V, Error>,
    c: unsafe extern "C" fn(V, *const u8, usize, *const u8, usize, *mut V, *mut D) -> i32,
    r: &Row,
) -> Outcome {
    let (a, b, v) = (
        pair(&r.text).0,
        pair(&r.text).1,
        V::from_f64(r.value.unwrap()),
    );
    exec(
        core(v, a, b),
        ffi!(c(v, a.as_ptr(), a.len(), b.as_ptr(), b.len())),
    )
}

type Dim = *const [i32; 7];
type FmtC = unsafe extern "C" fn(Dim, *mut u8, usize, *mut usize, *mut D) -> i32;

fn fmt(
    rust_call: impl Fn(Dimension, &mut [u8]) -> Result<usize, Error>,
    c: FmtC,
    r: &Row,
) -> Outcome {
    let p: Vec<i32> = r.text.split(',').map(|x| x.parse().unwrap()).collect();
    let (ex, n) = (
        [p[0], p[1], p[2], p[3], p[4], p[5], p[6]],
        usize::try_from(p[7]).unwrap(),
    );
    let (mut want, mut buf) = (vec![0_u8; n], vec![0_u8; n]);
    let [a, b, c2, d, e, f, g2] = ex;
    let w = rust_call(Dimension::new(a, b, c2, d, e, f, g2), &mut want)
        .map(|k| format!("{k} {want:?}"));
    let (mut count, pb) = (usize::sentinel(), buf.as_mut_ptr());
    outcome(w, count.flat(), |det| {
        // SAFETY: `ex` is 7 integers, `pb` has `n` writable bytes, `count` and `det` are writable.
        let code = unsafe { c(&raw const ex, pb, n, &raw mut count, det) };
        (
            code,
            if code == 0 {
                format!("{count} {buf:?}")
            } else {
                count.flat()
            },
        )
    })
}

fn texts(r: &Row, n: usize) -> Vec<&str> {
    let p: Vec<&str> = r.text.split(',').collect();
    assert!(p.len() >= n, "{}: too few parts", r.text);
    p
}

fn args<V: Fl>(
    c: unsafe extern "C" fn(
        *const u8,
        usize,
        *const u8,
        usize,
        *const u8,
        usize,
        *mut Arg<V>,
        usize,
        *mut usize,
        *mut D,
    ) -> i32,
    r: &Row,
) -> Outcome {
    let p = texts(r, 3);
    let expected = g::arguments(p[0], p[1], p[2]).and_then(|rows| {
        let all: Result<Vec<Arg<V>>, Error> =
            rows.iter().map(<&Argument as Lift<V>>::lift).collect();
        all.map(|v| v.iter().map(Out::flat).collect::<Vec<_>>().join(" "))
    });
    let (mut buf, mut count) = (vec![Arg::<V>::sentinel(); 400], usize::sentinel());
    outcome(expected, count.flat(), |det| {
        let (pb, cap) = (buf.as_mut_ptr(), buf.len());
        // SAFETY: the texts are live, `pb` holds `cap` rows, `count` and `det` are writable.
        let code = unsafe {
            c(
                p[0].as_ptr(),
                p[0].len(),
                p[1].as_ptr(),
                p[1].len(),
                p[2].as_ptr(),
                p[2].len(),
                pb,
                cap,
                &raw mut count,
                det,
            )
        };
        let rows: Vec<String> = buf.iter().take(count).map(Out::flat).collect();
        (
            code,
            if code == 0 {
                rows.join(" ")
            } else {
                count.flat()
            },
        )
    })
}

fn fa<V: Fl>(
    core: impl Fn(&str, &str, &str, &str) -> Result<&'static Argument, Error>,
    c: unsafe extern "C" fn(
        *const u8,
        usize,
        *const u8,
        usize,
        *const u8,
        usize,
        *const u8,
        usize,
        *mut Arg<V>,
        *mut D,
    ) -> i32,
    r: &Row,
) -> Outcome {
    let p = texts(r, 4);
    let want = core(p[0], p[1], p[2], p[3]).and_then(<&Argument as Lift<V>>::lift);
    let (k, f, v, n) = (p[0], p[1], p[2], p[3]);
    exec(
        want,
        ffi!(c(
            k.as_ptr(),
            k.len(),
            f.as_ptr(),
            f.len(),
            v.as_ptr(),
            v.len(),
            n.as_ptr(),
            n.len()
        )),
    )
}

fn ca<V: Fl>(
    core: impl Fn(&Argument, &Unit) -> Result<Conversion, Error>,
    c: unsafe extern "C" fn(*const Arg<V>, Pu<V>, *mut RmUnitsglueConversion, *mut D) -> i32,
    r: &Row,
) -> Outcome {
    let p = texts(r, 5);
    let (row, u) = (
        g::find_argument(p[0], p[1], p[2], p[3]).unwrap(),
        unit_of(p[4]),
    );
    let mut a = <&Argument as Lift<V>>::lift(row).unwrap_or_else(|_| Arg::<V>::sentinel());
    a.unit = cin::<V>(&row.unit);
    let cu_ = cin::<V>(&u);
    exec(
        core(row, &u).map(Into::into),
        ffi!(c(&raw const a, &raw const cu_)),
    )
    .with(&[&u, &row.unit])
}

/// The one table: each function names its core path, its C names and the C position of every
/// core error name (`InvalidInput:<name>`); the two calls cannot differ.
macro_rules! table {
    ($($n:literal $p:tt => $s:ident($core:expr, $c64:ident, $c32:ident);)*) => {
        fn dispatch(name: &str, tw: Tw, r: &Row) -> Option<Outcome> {
            Some(match (name, tw) {
                $(($n, Tw::F64) => $s($core, $c64, r), ($n, Tw::F32) => $s($core, $c32, r),)*
                _ => return None,
            })
        }
        fn params(name: &str) -> &'static [(&'static str, usize)] {
            match name { $($n => &$p,)* _ => &[] }
        }
    };
}
table! {
    "product" [("a", 0), ("b", 1)] => uu(product, rm_unitsglue_product, rm_unitsglue_product_f32);
    "quotient" [("a", 0), ("b", 1)] => uu(g::algebra::quotient, rm_unitsglue_quotient, rm_unitsglue_quotient_f32);
    "power" [("u", 0)] => ui(power, rm_unitsglue_power, rm_unitsglue_power_f32);
    "root" [("u", 0), ("n", 1)] => ui(g::algebra::root, rm_unitsglue_root, rm_unitsglue_root_f32);
    "factor_value" [("u", 0)] => u1v(factor_value, rm_unitsglue_factor_value, rm_unitsglue_factor_value_f32);
    "conversion" [("from", 0), ("to", 1)] => uu(g::conversion, rm_unitsglue_conversion, rm_unitsglue_conversion_f32);
    "convert" [("value", 0), ("from", 1), ("to", 2)] => vuu(g::convert, rm_unitsglue_convert, rm_unitsglue_convert_f32);
    "convert_exact" [("value", 0), ("from", 1), ("to", 2)] => euu(g::convert_exact, rm_unitsglue_convert_exact, rm_unitsglue_convert_exact_f32);
    "format_base" [("buf", 1)] => fmt(|d, b| g::format_base(d, b).map(str::len), rm_unitsglue_format_base, rm_unitsglue_format_base_f32);
    "symbol_of" [("u", 0)] => u1(g::symbol_of, rm_unitsglue_symbol_of, rm_unitsglue_symbol_of_f32);
    "find_unit" [] => tu(g::find_unit, rm_unitsglue_find_unit, rm_unitsglue_find_unit_f32);
    "find_prefix" [] => tp(g::find_prefix, rm_unitsglue_find_prefix, rm_unitsglue_find_prefix_f32);
    "parse_unit" [] => tu(g::parse_unit, rm_unitsglue_parse_unit, rm_unitsglue_parse_unit_f32);
    "convert_text" [("value", 0)] => vtt(g::convert_text, rm_unitsglue_convert_text, rm_unitsglue_convert_text_f32);
    "arguments" [("krate", 0), ("function", 2), ("variant", 4)] => args_(g::arguments, rm_unitsglue_arguments, rm_unitsglue_arguments_f32);
    "find_argument" [("krate", 0), ("function", 2), ("variant", 4), ("name", 6)] => fa(g::find_argument, rm_unitsglue_find_argument, rm_unitsglue_find_argument_f32);
    "check_argument" [("unit", 1)] => ca(g::check_argument, rm_unitsglue_check_argument, rm_unitsglue_check_argument_f32);
}

fn args_<V: Fl, F>(
    _core: F,
    c: unsafe extern "C" fn(
        *const u8,
        usize,
        *const u8,
        usize,
        *const u8,
        usize,
        *mut Arg<V>,
        usize,
        *mut usize,
        *mut D,
    ) -> i32,
    r: &Row,
) -> Outcome {
    args(c, r)
}

// ---- the rule per row ----

fn code_name(e: &Error) -> String {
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

/// The C kind of a core error kind is its position here.
const KINDS: [&str; 8] = [
    "",
    "InvalidInput",
    "Syntax",
    "UnknownUnit",
    "PrefixNotAllowed",
    "AffineInCompound",
    "DimensionMismatch",
    "NoValue",
];

fn expect(fun: &str, name: &str) -> Result<i32, String> {
    let (kind, arg) = name.split_once([':', '@']).unwrap_or((name, ""));
    let k = KINDS
        .iter()
        .position(|x| *x == kind)
        .ok_or(format!("{name}: kind not in the table"))?;
    let k = i32::try_from(k).unwrap();
    if kind != "InvalidInput" {
        return Ok(k);
    }
    let p = params(fun).iter().find(|(n, _)| *n == arg);
    let (_, p) = p.ok_or(format!("{name}: core name not in the table of {fun}"))?;
    Ok(k + 256 * i32::try_from(p + 1).unwrap())
}

fn text(a: &[c_char]) -> String {
    a.iter()
        .take_while(|c| **c != 0)
        .map(|c| char::from(c.to_ne_bytes()[0]))
        .collect()
}

fn judge_err(fun: &str, e: &Error, o: &Outcome) -> Option<String> {
    let name = code_name(e);
    let want = match expect(fun, &name) {
        Ok(w) => w,
        Err(m) => return Some(m),
    };
    let (field, at) = match e {
        Error::InvalidInput { name, .. } => ((*name).to_string(), None),
        Error::Syntax { position, .. }
        | Error::UnknownUnit { position }
        | Error::PrefixNotAllowed { position }
        | Error::AffineInCompound { position } => (String::new(), Some(*position)),
        _ => (String::new(), None),
    };
    let mut bad = Vec::new();
    bad.extend((o.code != want).then(|| format!("code {} want {want}", o.code)));
    bad.extend((o.got != o.nothing).then(|| "out changed".to_string()));
    bad.extend(
        (text(&o.d.field) != field).then(|| format!("field {:?} want {field:?}", text(&o.d.field))),
    );
    let pos = at.map(|p| u64::try_from(p).unwrap());
    bad.extend(
        (pos.is_some() && (o.d.index, o.d.set & 4) != (pos.unwrap_or(0), 4))
            .then(|| format!("index {} set {}", o.d.index, o.d.set)),
    );
    (!bad.is_empty()).then(|| format!("{name}: {}", bad.join("; ")))
}

fn judge(fun: &str, o: &Outcome) -> Option<String> {
    if o.d.code != o.code {
        return Some(format!("detail.code {} != return {}", o.d.code, o.code));
    }
    match &o.want {
        Ok(w) => (o.code != 0 || o.got != *w || o.d.set != 0).then(|| {
            format!(
                "core Ok {w}; C code {} out {} set {}",
                o.code, o.got, o.d.set
            )
        }),
        Err(e) => judge_err(fun, e, o),
    }
}

type Run<'a> = &'a dyn Fn(&str, Tw, &Row) -> Option<Outcome>;

/// Replays `rows`; failures go to `fails`; returns (used, skipped).
fn replay_rows(
    file: &str,
    rows: &[Row],
    tw: Tw,
    run: Run<'_>,
    fails: &mut Vec<String>,
) -> (usize, usize) {
    let (mut used, mut skipped) = (0, 0);
    for r in rows {
        let o = run(&r.function, tw, r)
            .filter(|o| !o.affine || matches!(o.want, Err(Error::InvalidInput { .. })));
        let Some(o) = o else {
            skipped += 1;
            continue;
        };
        used += 1;
        fails.extend(
            judge(&r.function, &o)
                .map(|m| format!("{file} {:?} {}({:?}): {m}", tw, r.function, r.text)),
        );
    }
    (used, skipped)
}

fn run_all(run: Run<'_>) -> Vec<String> {
    let t = Instant::now();
    let (exact, f64s, f32s) = (
        read(EXACT, false),
        read(VALUES, true),
        read(VALUES_F32, true),
    );
    let mut fails = Vec::new();
    let jobs = [
        ("exact.tsv", &exact, Tw::F64),
        ("exact.tsv", &exact, Tw::F32),
        ("values.tsv", &f64s, Tw::F64),
        ("values_f32.tsv", &f32s, Tw::F32),
    ];
    for (file, rows, tw) in jobs {
        let (used, skipped) = replay_rows(file, rows, tw, run, &mut fails);
        writeln!(
            std::io::stdout(),
            "{file} {tw:?}: used {used}, skipped {skipped}"
        )
        .ok();
    }
    writeln!(
        std::io::stdout(),
        "replay: {} failures, {:?}",
        fails.len(),
        t.elapsed()
    )
    .ok();
    fails
}

fn report(fails: &[String]) -> String {
    let head: Vec<&str> = fails.iter().take(20).map(String::as_str).collect();
    format!("{} failed rows:\n{}", fails.len(), head.join("\n"))
}

/// True when `python3` cannot start: the test then prints a SKIP reason and returns.
fn python3_missing() -> bool {
    !tool_present("python3", "--version")
}

#[test]
fn every_row_gives_the_core_bits_or_the_expected_code() {
    let fails = run_all(&dispatch_ref);
    assert!(fails.is_empty(), "{}", report(&fails));
}

fn dispatch_ref(name: &str, tw: Tw, r: &Row) -> Option<Outcome> {
    dispatch(name, tw, r)
}

#[test]
fn a_wrong_core_function_fails_and_names_the_function() {
    let wrong = |name: &str, _: Tw, r: &Row| {
        (name == "product").then(|| uu(g::algebra::quotient, rm_unitsglue_product, r))
    };
    let fails = run_all(&wrong);
    assert!(
        fails.iter().any(|f| f.contains(" product(")),
        "{}",
        report(&fails)
    );
}

fn sig(o: &Outcome) -> String {
    format!(
        "{} {} {} {} {} {}",
        o.code,
        o.got,
        text(&o.d.field),
        text(&o.d.reason),
        o.d.index,
        o.d.set
    )
}

#[test]
fn four_threads_give_the_serial_codes_and_bits() {
    let mut calls: Vec<(Tw, Row)> = Vec::new();
    for r in read(EXACT, false).into_iter().chain(read(VALUES, true)) {
        if ["product", "find_unit", "format_base", "convert_text"].contains(&r.function.as_str()) {
            calls.push((Tw::F64, r));
        }
    }
    let one = |(tw, r): &(Tw, Row)| sig(&dispatch(&r.function, *tw, r).unwrap());
    let serial: Vec<String> = calls.iter().map(one).collect();
    let mut fails = Vec::new();
    for (c, s) in calls.iter().zip(&serial) {
        let o = dispatch(&c.1.function, c.0, &c.1).unwrap();
        fails.extend(judge(&c.1.function, &o).map(|m| format!("{}: {m}", c.1.function)));
        assert_eq!(&sig(&o), s);
    }
    assert!(fails.is_empty(), "{}", report(&fails));
    let n = calls.len();
    let (calls, serial) = (&calls, &serial);
    let bad: Vec<String> = std::thread::scope(|s| {
        let hs: Vec<_> =
            (0..4)
                .map(|t| {
                    s.spawn(move || {
                        let mut bad = Vec::new();
                        for _ in 0..3 {
                            for k in 0..n {
                                let i = (t * n / 4 + k) % n;
                                let got = one(&calls[i]);
                                bad.extend((got != serial[i]).then(|| {
                                    format!("thread {t} call {i}: {got} != {}", serial[i])
                                }));
                            }
                        }
                        bad
                    })
                })
                .collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    assert!(bad.is_empty(), "{}", report(&bad));
}

// Independent test records: no core constructor or arithmetic supplies the expectations.
fn record<V: Fl>(exponents: [i32; 7], num: i128, den: i128, pi: i32) -> U<V> {
    U {
        exponents,
        pi,
        factor_num: i128s(num),
        factor_den: i128s(den),
        offset_num: i128s(0),
        offset_den: i128s(1),
        value: V::from_f64(0.0),
    }
}

fn exact_record<V: Fl>(got: &U<V>, exponents: [i32; 7], num: i128, den: i128, pi: i32) {
    assert_eq!(got.exponents, exponents);
    assert_eq!(got.factor_num, i128s(num));
    assert_eq!(got.factor_den, i128s(den));
    assert_eq!(got.pi, pi);
    assert_eq!(got.offset_num, i128s(0));
    assert_eq!(got.offset_den, i128s(1));
}

fn fraction(num: i128, den: i128) -> RmUnitsglueRational {
    RmUnitsglueRational {
        num: i128s(num),
        den: i128s(den),
    }
}

fn text_bytes(t: RmUnitsglueText) -> &'static [u8] {
    assert!(!t.ptr.is_null());
    // SAFETY: callers pass only successful C outputs pointing to static library text.
    unsafe { core::slice::from_raw_parts(t.ptr, t.len) }
}

fn clean_detail() -> D {
    D {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}

macro_rules! checked {
    ($d:ident, $call:expr) => {{
        // SAFETY: pointers refer to separate live records or byte slices of stated length.
        assert_eq!(unsafe { $call }, 0);
        assert_eq!($d, clean_detail());
    }};
}

macro_rules! fresh_c {
    ($test:ident, $v:ty, $product:ident, $quotient:ident, $power:ident, $root:ident,
     $factor:ident, $conversion:ident, $convert:ident, $exact:ident, $parse:ident,
     $text:ident, $find:ident, $prefix:ident, $format:ident, $symbol:ident,
     $arguments:ident, $argument:ident, $check:ident) => {
        mod $test {
            use super::*;
            #[test]
            fn algebra_and_limits() {
                // Given independent rational records, when each C precision runs fresh calls,
                // then exact fields survive and numeric results obey O/X bounds.
                let a = record::<$v>([1, -2, 3, -4, 2, -1, 1], 7, 11, 1);
                let b = record::<$v>([-1, 3, -2, 4, -2, 1, -1], 13, 17, -1);
                let one = record::<$v>([0; 7], 1, 1, 0);
                let mut u = U::<$v>::sentinel();
                let mut d = clean_detail();
                checked!(d, $product(&a, &b, &raw mut u, &raw mut d));
                exact_record(&u, [0, 1, 1, 0, 0, 0, 0], 7 * 13, 11 * 17, 0);
                checked!(d, $quotient(&a, &b, &raw mut u, &raw mut d));
                exact_record(&u, [2, -5, 5, -8, 4, -2, 2], 7 * 17, 11 * 13, 2);
                checked!(d, $power(&a, 2, &raw mut u, &raw mut d));
                exact_record(&u, [2, -4, 6, -8, 4, -2, 2], 7 * 7, 11 * 11, 2);
                let square = u;
                checked!(d, $root(&square, 2, &raw mut u, &raw mut d));
                exact_record(&u, a.exponents, 7, 11, 1);
                let same_dims = record::<$v>(a.exponents, 13, 17, -1);
                let mut map = RmUnitsglueConversion::sentinel();
                checked!(d, $conversion(&a, &same_dims, &raw mut map, &raw mut d));
                assert_eq!(map.ratio, fraction(7 * 17, 11 * 13));
                assert_eq!(map.pi, 2);
                assert_eq!(map.zero, fraction(0, 1));
                let mut r = fraction(0, 1);
                // Given signed i128 endpoints, identity exact conversion preserves every limb.
                for n in [
                    i128::MIN + 1,
                    -((1_i128 << 100) + 37),
                    (1_i128 << 100) + 37,
                    i128::MAX - 1,
                    i128::MAX,
                ] {
                    let input = fraction(n, 1);
                    checked!(d, $exact(&input, &one, &one, &raw mut r, &raw mut d));
                    assert_eq!(r, input);
                }
                let high = record::<$v>(a.exponents, i128::MAX, i128::MAX - 2, -4);
                checked!(d, $product(&high, &one, &raw mut u, &raw mut d));
                exact_record(&u, high.exponents, i128::MAX, i128::MAX - 2, -4);
                checked!(
                    d,
                    $conversion(
                        &high,
                        &record::<$v>(a.exponents, 1, 1, 0),
                        &raw mut map,
                        &raw mut d
                    )
                );
                assert_eq!(map.ratio, fraction(i128::MAX, i128::MAX - 2));
                assert_eq!(map.pi, -4);
                assert_eq!(map.zero, fraction(0, 1));
            }
            #[test]
            fn fresh_o_points() {
                let mut d = clean_detail();
                let mut u = U::<$v>::sentinel();
                // Fresh O points are retained generator output, never core-derived expectations.
                let mut value = <$v>::sentinel();
                let mut count = 0;
                for line in include_str!("../../tests/sverif/generated/fresh_points.tsv")
                    .lines()
                    .filter(|l| !l.starts_with('#'))
                {
                    let f: Vec<_> = line.split('\t').collect();
                    let name = if core::mem::size_of::<$v>() == 4 {
                        "convert_f32"
                    } else {
                        "convert"
                    };
                    if f[0] != name {
                        continue;
                    }
                    let x: $v = f[1].parse().unwrap();
                    let o: f64 = f[4].parse().unwrap();
                    let scale: f64 = f[5].parse().unwrap();
                    let k: f64 = f[6].parse().unwrap();
                    let bound =
                        k * (f64::from(<$v>::EPSILON) * scale + f64::from(<$v>::MIN_POSITIVE));
                    checked!(
                        d,
                        $text(
                            x,
                            f[2].as_ptr(),
                            f[2].len(),
                            f[3].as_ptr(),
                            f[3].len(),
                            &raw mut value,
                            &raw mut d
                        )
                    );
                    assert!((f64::from(value) - o).abs() <= bound, "{line}");
                    if !f[2].starts_with("deg") && !f[3].starts_with("deg") {
                        let mut to = u;
                        checked!(d, $parse(f[2].as_ptr(), f[2].len(), &raw mut u, &raw mut d));
                        checked!(
                            d,
                            $parse(f[3].as_ptr(), f[3].len(), &raw mut to, &raw mut d)
                        );
                        checked!(d, $convert(x, &u, &to, &raw mut value, &raw mut d));
                        assert!((f64::from(value) - o).abs() <= bound, "{line}");
                    }
                    count += 1;
                }
                assert!(count >= 5);
            }
            #[test]
            fn fresh_x_points() {
                let mut d = clean_detail();
                let mut value = <$v>::sentinel();
                // Fresh X points scale retained independent scipy factors by new exact dyadic inputs.
                // O is the exact foot definition; X is read from the generated fixture column.
                let x = VALUES
                    .lines()
                    .filter(|l| !l.starts_with('#'))
                    .map(|l| l.split('\t').collect::<Vec<_>>())
                    .find(|f| f[0] == "factor_value" && f[2] == "ft")
                    .unwrap()[7]
                    .parse::<f64>()
                    .unwrap();
                let foot = record::<$v>([0, 1, 0, 0, 0, 0, 0], 3048, 10000, 0);
                let metre = record::<$v>(foot.exponents, 1, 1, 0);
                checked!(d, $factor(&foot, &raw mut value, &raw mut d));
                let o = 3048.0 / 10000.0;
                let eps = f64::from(<$v>::EPSILON);
                assert!((f64::from(value) - o).abs() <= 0.5 * eps * o);
                assert!((f64::from(value) - x).abs() <= 0.5 * eps * o + (x - o).abs());
                for input in [-117.25, 83.125] {
                    let o = input * 3048.0 / 10000.0;
                    let upstream = input * x;
                    let bound = 4.0 * (eps * o.abs() + f64::from(<$v>::MIN_POSITIVE));
                    checked!(
                        d,
                        $convert(
                            <$v as Float>::from_f64(input),
                            &foot,
                            &metre,
                            &raw mut value,
                            &raw mut d
                        )
                    );
                    assert!((f64::from(value) - o).abs() <= bound);
                    assert!((f64::from(value) - upstream).abs() <= bound + (upstream - o).abs());
                    checked!(
                        d,
                        $text(
                            <$v as Float>::from_f64(input),
                            b"ft".as_ptr(),
                            2,
                            b"m".as_ptr(),
                            1,
                            &raw mut value,
                            &raw mut d
                        )
                    );
                    assert!((f64::from(value) - o).abs() <= bound);
                    assert!((f64::from(value) - upstream).abs() <= bound + (upstream - o).abs());
                }
            }
            #[test]
            fn text_records() {
                let mut d = clean_detail();
                let a = record::<$v>([1, -2, 3, -4, 2, -1, 1], 7, 11, 1);
                let metre = record::<$v>([0, 1, 0, 0, 0, 0, 0], 1, 1, 0);
                let mut u = U::<$v>::sentinel();
                checked!(d, $find(b"dam".as_ptr(), 3, &raw mut u, &raw mut d));
                exact_record(&u, metre.exponents, 10, 1, 0);
                let mut prefix = RmUnitsgluePrefix::sentinel();
                checked!(d, $prefix(b"da".as_ptr(), 2, &raw mut prefix, &raw mut d));
                assert_eq!(prefix.exponent, 1);
                assert_eq!(text_bytes(prefix.symbol), "da".as_bytes());
                assert_eq!(text_bytes(prefix.name), "deca".as_bytes());
                checked!(d, $parse(b"(dam/s)^2".as_ptr(), 9, &raw mut u, &raw mut d));
                exact_record(&u, [0, 2, -2, 0, 0, 0, 0], 100, 1, 0);
                let mut bytes = [0_u8; 64];
                let mut len = 0;
                checked!(
                    d,
                    $format(
                        &a.exponents,
                        bytes.as_mut_ptr(),
                        bytes.len(),
                        &raw mut len,
                        &raw mut d
                    )
                );
                assert_eq!(&bytes[..len], b"kg*m^-2*s^3*A^-4*K^2*mol^-1*cd");
                let mut symbol = RmUnitsglueText::sentinel();
                checked!(d, $symbol(&metre, &raw mut symbol, &raw mut d));
                assert_eq!(text_bytes(symbol), "m".as_bytes());
            }
            #[test]
            fn signature_records() {
                let mut d = clean_detail();
                let mut len = 0;
                let mut map = RmUnitsglueConversion::sentinel();
                let (k, f, v) = ("ricemath-psychro", "calc_from_rel_hum", "si");
                let mut rows = [Arg::<$v>::sentinel(); 10];
                checked!(
                    d,
                    $arguments(
                        k.as_ptr(),
                        k.len(),
                        f.as_ptr(),
                        f.len(),
                        v.as_ptr(),
                        v.len(),
                        rows.as_mut_ptr(),
                        rows.len(),
                        &raw mut len,
                        &raw mut d
                    )
                );
                assert_eq!(len, rows.len());
                let mut arg = Arg::<$v>::sentinel();
                for (name, role, dims) in [
                    ("t_dry_bulb", 0, [0, 0, 0, 0, 1, 0, 0]),
                    ("hum_ratio", 1, [0; 7]),
                ] {
                    checked!(
                        d,
                        $argument(
                            k.as_ptr(),
                            k.len(),
                            f.as_ptr(),
                            f.len(),
                            v.as_ptr(),
                            v.len(),
                            name.as_ptr(),
                            name.len(),
                            &raw mut arg,
                            &raw mut d
                        )
                    );
                    assert_eq!(arg.role, role);
                    assert_eq!(text_bytes(arg.name), name.as_bytes());
                    assert_eq!(text_bytes(arg.krate), k.as_bytes());
                    assert_eq!(text_bytes(arg.function), f.as_bytes());
                    assert_eq!(text_bytes(arg.variant), v.as_bytes());
                    assert_eq!(
                        rows.iter()
                            .find(|r| text_bytes(r.name) == text_bytes(arg.name)),
                        Some(&arg)
                    );
                    assert_eq!(arg.unit.exponents, dims);
                    if role == 1 {
                        exact_record(&arg.unit, dims, 1, 1, 0);
                    } else {
                        assert_eq!(arg.unit.factor_num, i128s(1));
                        assert_eq!(arg.unit.factor_den, i128s(1));
                        assert_eq!(arg.unit.pi, 0);
                        assert_eq!(arg.unit.offset_num, i128s(5463));
                        assert_eq!(arg.unit.offset_den, i128s(20));
                    }
                }
                let supplied = record::<$v>([0; 7], 19, 23, 0);
                checked!(d, $check(&arg, &supplied, &raw mut map, &raw mut d));
                assert_eq!(map.ratio, fraction(19, 23));
                assert_eq!(map.pi, 0);
                assert_eq!(map.zero, fraction(0, 1));
            }
            #[test]
            fn independent_details_and_minimum() {
                let mut d = clean_detail();
                let one = record::<$v>([0; 7], 1, 1, 0);
                let mut u = one;
                let mut r = fraction(37, 41);
                let before_r = r;
                let minimum = fraction(i128::MIN, 1);
                // SAFETY: live disjoint records with valid pointer types.
                let code = unsafe { $exact(&minimum, &one, &one, &raw mut r, &raw mut d) };
                assert_eq!(code, 7);
                assert_eq!(r, before_r);
                let reduced = fraction(i128::MIN, 2);
                checked!(d, $exact(&reduced, &one, &one, &raw mut r, &raw mut d));
                assert_eq!(r, fraction(i128::MIN / 2, 1));
                // Given independent details, interleaved failures and success cannot overwrite old errors.
                let mut first = d;
                assert_eq!(
                    // SAFETY: null input is checked before dereference; other pointers are valid.
                    unsafe { $product(core::ptr::null(), &one, &raw mut u, &raw mut first) },
                    264
                );
                let saved = first;
                let before = u;
                let mut second = d;
                assert_eq!(
                    // SAFETY: valid byte slice and disjoint writable output records.
                    unsafe { $parse(b"m/".as_ptr(), 2, &raw mut u, &raw mut second) },
                    2
                );
                assert_eq!(u, before);
                assert_eq!(second.index, 2);
                assert_eq!(second.set, 4);
                let saved_second = second;
                assert_eq!(text(&first.field), "a");
                checked!(d, $product(&one, &one, &raw mut u, &raw mut d));
                assert_eq!(first, saved);
                assert_eq!(second, saved_second);
                assert_eq!(second.code, 2);
                assert_eq!(second.index, 2);
            }
        }
    };
}

fresh_c!(
    fresh_independent_f64,
    f64,
    rm_unitsglue_product,
    rm_unitsglue_quotient,
    rm_unitsglue_power,
    rm_unitsglue_root,
    rm_unitsglue_factor_value,
    rm_unitsglue_conversion,
    rm_unitsglue_convert,
    rm_unitsglue_convert_exact,
    rm_unitsglue_parse_unit,
    rm_unitsglue_convert_text,
    rm_unitsglue_find_unit,
    rm_unitsglue_find_prefix,
    rm_unitsglue_format_base,
    rm_unitsglue_symbol_of,
    rm_unitsglue_arguments,
    rm_unitsglue_find_argument,
    rm_unitsglue_check_argument
);
fresh_c!(
    fresh_independent_f32,
    f32,
    rm_unitsglue_product_f32,
    rm_unitsglue_quotient_f32,
    rm_unitsglue_power_f32,
    rm_unitsglue_root_f32,
    rm_unitsglue_factor_value_f32,
    rm_unitsglue_conversion_f32,
    rm_unitsglue_convert_f32,
    rm_unitsglue_convert_exact_f32,
    rm_unitsglue_parse_unit_f32,
    rm_unitsglue_convert_text_f32,
    rm_unitsglue_find_unit_f32,
    rm_unitsglue_find_prefix_f32,
    rm_unitsglue_format_base_f32,
    rm_unitsglue_symbol_of_f32,
    rm_unitsglue_arguments_f32,
    rm_unitsglue_find_argument_f32,
    rm_unitsglue_check_argument_f32
);

// ---- ctypes binding checks (D5.11, D5.12, D5.13, D7.3) ----
// A Rust test starts the Python package over the C library built by this workspace and runs one
// controlled checker. Expected values come from the stated unit definitions, not from the binding.
const CTYPES_CHECKER: &str = r#"
import ctypes as ct, sys, os, subprocess
from fractions import Fraction
sys.path.insert(0, sys.argv[1])
import pyrmathunitsglue as g
from pyrmathunitsglue import _errors, _native
krate, function, variant, name, args_ok = sys.argv[2:7]
n_rows = int(sys.argv[7])

def fr(n, d): return Fraction(n, d)
def same(got, want, tol):
    assert abs(got - want) <= tol * abs(want), (got, want)

for s, tol in (("", 1e-12), ("_f32", 1e-6)):
    f = lambda n: getattr(g, n + s)
    m, km, s_ = f("parse_unit")("m"), f("parse_unit")("km"), f("parse_unit")("s")
    assert km.exponents == m.exponents and sum(m.exponents) == 1
    assert (fr(m.factor_num, m.factor_den), fr(km.factor_num, km.factor_den)) == (1, 1000)
    p = f("product")(km, m)
    assert p.exponents == tuple(2 * e for e in m.exponents) and (p.factor_num, p.factor_den) == (1000, 1)
    q = f("quotient")(km, m)
    assert q.exponents == (0,) * 7 and (q.factor_num, q.factor_den) == (1000, 1)
    w = f("power")(km, 2)
    assert w.exponents == p.exponents and (w.factor_num, w.factor_den) == (10**6, 1)
    r = f("root")(w, 2)
    assert (r.exponents, r.factor_num, r.factor_den) == (km.exponents, 1000, 1)
    same(f("factor_value")(km), 1000.0, tol)
    c = f("conversion")(km, m)
    assert (fr(c.ratio.num, c.ratio.den), c.pi, fr(c.zero.num, c.zero.den)) == (1000, 0, 0)
    same(f("convert")(2.0, km, m), 2000.0, tol)
    same(f("convert_text")(2.0, "km", "m"), 2000.0, tol)
    e = f("convert_exact")(g.Rational(3, 7), km, m)
    assert fr(e.num, e.den) == Fraction(3000, 7)
    text = f("format_base")(m.exponents, bytearray(64))
    assert isinstance(text, str) and text
    assert f("symbol_of")(m) == "m"
    assert f("find_unit")("m").exponents == m.exponents
    pre = f("find_prefix")("k")
    assert (pre.symbol, pre.exponent) == ("k", 3)
    rows = f("arguments")(krate, function, variant)
    assert len(rows) == n_rows and rows[0].name == name
    assert f("find_argument")(krate, function, variant, name).name == name
    try:
        f("check_argument")(rows[0], m)
        assert args_ok == "ok"
    except g.UnitsGlueError as err:
        assert err.kind.name == args_ok, (err.kind.name, args_ok, rows[0], str(err))
    for call, cls in ((lambda: f("conversion")(m, s_), g.DimensionMismatchError),
                      (lambda: f("find_unit")("?"), g.UnknownUnitError),
                      (lambda: f("parse_unit")("m*?"), g.UnitSyntaxError),
                      (lambda: f("format_base")((0,) * 7, bytearray()), g.InvalidInputError)):
        try:
            call()
        except cls as err:
            assert type(err) is cls and isinstance(err, g.UnitsGlueError)
        else:
            raise AssertionError(cls)
print("NUMERIC 17x2 OK")

# signed i128 limits keep every limb
for v in [-(1 << 127) + 1, -(1 << 64) - 1, -1, 0, 1, 1 << 64, (1 << 127) - 1]:
    e = g.convert_exact(g.Rational(v, 1), g.parse_unit("m"), g.parse_unit("m"))
    assert (e.num, e.den) == (v, 1), v
for v in (-(1 << 127), (1 << 127) - 1, -1, 1 << 64):
    assert g._functions._decode(g._functions._encode(v, _native.I128)) == v
print("I128 LIMITS OK")

# ten kinds: class names, bases, native detail fields
names = {1: "InvalidInputError", 2: "UnitSyntaxError", 3: "UnknownUnitError",
         4: "PrefixNotAllowedError", 5: "AffineInCompoundError", 6: "DimensionMismatchError",
         7: "NoValueError", 8: "NullPointerError", 9: "PanicError", 10: "UnknownErrorError"}
assert set(_errors.ERRORS) == set(names)
for kind, cname in names.items():
    cls = getattr(g, cname)
    assert cls is _errors.ERRORS[kind] and cls.__name__ == cname
    base = ArithmeticError if kind == 7 else ValueError
    assert issubclass(cls, g.UnitsGlueError) and issubclass(cls, base)
    assert (kind == 7) == issubclass(cls, ArithmeticError)
    assert _errors.ErrorKind(kind).value == kind
    d = _native.Detail()
    d.field, d.reason = b"fld", b"why"
    d.set = 0b11111
    d.expected, d.found, d.index, d.expected_value, d.found_value = 3, 4, 5, 1.5, 2.5
    code = kind | (3 << 8)
    try:
        _errors.check(code, d)
    except cls as err:
        assert type(err) is cls and err.status == code and err.position == 2
        assert (err.name, err.reason) == ("fld", "why")
        assert (err.expected, err.found, err.index, err.expected_value, err.found_value) == (3, 4, 5, 1.5, 2.5)
        assert err.kind == kind and err.kind_name
    else:
        raise AssertionError(kind)
    d.set = 0
    try:
        _errors.check(kind, d)
    except cls as err:
        assert err.position is None
        assert not any(hasattr(err, a) for a in ("expected", "found", "index", "expected_value", "found_value"))
try:
    _errors.check(77, _native.Detail())
except g.UnknownErrorError as err:
    assert err.kind == 77
_errors.check(0, _native.Detail())
print("TEN KINDS OK")

# library-loading failure
env = dict(os.environ, RICEMATH_UNITS_GLUE_LIB="/nonexistent-dir/libmissing.so")
code = ("import sys; sys.path.insert(0, sys.argv[1])\n"
        "try:\n import pyrmathunitsglue\nexcept OSError as e:\n"
        " print(type(e).__name__, 'libmissing.so' in str(e))\n"
        "else:\n print('LOADED')")
out = subprocess.run([sys.executable, "-I", "-c", code, sys.argv[1]], env=env, capture_output=True, text=True)
assert out.stdout.split() == ["LibraryNotFoundError", "True"], (out.stdout, out.stderr)
assert issubclass(g.LibraryNotFoundError, OSError)
print("LIBRARY MISSING OK")
"#;

#[test]
fn ctypes_binding_checker_passes_fresh_numeric_exception_and_limit_checks() {
    if python3_missing() {
        return;
    }
    // Given the 17 ordinary and _f32 entry points, ten error kinds, i128 limits and a missing
    // library, when the controlled Python checker runs over the built C library, then it passes.
    let exe = std::env::current_exe().unwrap();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let target_dir = std::env::var_os("CARGO_TARGET_DIR").map_or_else(
        || root.join("target"),
        |path| {
            let path = std::path::PathBuf::from(path);
            if path.is_absolute() {
                path
            } else {
                root.join(path)
            }
        },
    );
    let target_name = std::env::var("TARGET").ok();
    let library_name = format!(
        "{}ricemath_units_glue_capi.{}",
        std::env::consts::DLL_PREFIX,
        std::env::consts::DLL_EXTENSION
    );
    let mut candidates = Vec::new();
    for base in [target_dir.clone(), root.join("target")] {
        for profile in ["debug", "release"] {
            candidates.push(base.join(profile).join(&library_name));
            if let Some(target) = &target_name {
                candidates.push(base.join(target).join(profile).join(&library_name));
            }
        }
    }
    let lib = candidates
        .into_iter()
        .find(|p| p.is_file())
        .expect("the built C library is next to the test target directory");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../python");
    // The C layer refuses affine argument units by design, so take the first linear run head.
    let key = |r: &Argument| (r.krate, r.function, r.variant);
    let first = g::ARGUMENTS
        .iter()
        .enumerate()
        .find(|(i, r)| {
            !r.unit.is_affine() && g::ARGUMENTS.iter().position(|x| key(x) == key(r)) == Some(*i)
        })
        .map(|(_, r)| r)
        .unwrap();
    let rows = g::ARGUMENTS
        .iter()
        .filter(|r| {
            (r.krate, r.function, r.variant) == (first.krate, first.function, first.variant)
        })
        .count();
    let ok = match g::signature::check_argument(first, &table_unit("m")) {
        Ok(_) => "ok".to_string(),
        Err(e) => code_name(&e),
    };
    let out = std::process::Command::new("python3")
        .args(["-I", "-c", CTYPES_CHECKER])
        .arg(&root)
        .args([first.krate, first.function, first.variant, first.name])
        .arg(&ok)
        .arg(rows.to_string())
        .env("RICEMATH_UNITS_GLUE_LIB", &lib)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{stdout}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    for marker in [
        "NUMERIC 17x2 OK",
        "I128 LIMITS OK",
        "TEN KINDS OK",
        "LIBRARY MISSING OK",
    ] {
        assert!(stdout.contains(marker), "{marker} missing: {stdout}");
    }
}
