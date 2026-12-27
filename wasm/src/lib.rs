//! WebAssembly module over `ricemath-units-glue`: a plain C ABI with no import. A call is a
//! function number and a list of `f64` values in the module memory; the result is a list of
//! `f64` values. The f32 call rounds each float argument to `f32`. See `docs/wasm.md`.
use core::cell::RefCell;
use core::ffi::{CStr, c_char};
use ricemath_units_glue as g;
use ricemath_units_glue::{
    Argument, Conversion, Dimension, Error, Float, Fraction, Role, Unit, rational,
};
use ricemath_units_glue_capi as c;

/// The status of a call with a wrong argument count, an unknown number or a list that is too long.
pub const RM_UNITSGLUE_WASM_BAD_CALL: i32 = 100;
const MAX_VALUES: usize = 16_777_216;
const AFFINE: &str = "an affine unit (degC, degF) cannot enter a product, quotient, power or root";

/// The function names; the index is the function number (the order of the C export lines).
pub const FUNCTION_NAMES: [&CStr; 18] = [
    c"product",
    c"quotient",
    c"power",
    c"root",
    c"factor_value",
    c"conversion",
    c"convert",
    c"convert_exact",
    c"format_base",
    c"symbol_of",
    c"find_unit",
    c"find_prefix",
    c"parse_unit",
    c"convert_text",
    c"arguments",
    c"find_argument",
    c"check_argument",
    c"convert_table",
];

/// A failed call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// A wrong count, an unknown number or a list that is too long.
    BadCall(&'static str),
    /// An error of the core, as the C library states it.
    Core(c::Fault),
}

enum E {
    Bad(&'static str),
    Core(Error),
}
impl From<Error> for E {
    fn from(e: Error) -> Self {
        Self::Core(e)
    }
}
type R<V> = Result<V, E>;

/// The C parameter names of a function (the positions of the C codes).
fn names(function: u32) -> &'static [&'static str] {
    match function {
        0 | 1 => &["a", "b", "out"],
        2 => &["u", "k", "out"],
        3 => &["u", "n", "out"],
        4 | 9 => &["u", "out"],
        5 => &["from", "to", "out"],
        6 | 7 => &["value", "from", "to", "out"],
        8 => &["d", "buf", "buf_len", "out"],
        10 | 11 => &["symbol", "symbol_len", "out"],
        12 => &["text", "text_len", "out"],
        13 => &["value", "from", "from_len", "to", "to_len", "out"],
        14 => &[
            "krate",
            "krate_len",
            "function",
            "function_len",
            "variant",
            "variant_len",
            "buf",
            "buf_cap",
            "count",
        ],
        15 => &[
            "krate",
            "krate_len",
            "function",
            "function_len",
            "variant",
            "variant_len",
            "name",
            "name_len",
            "out",
        ],
        16 => &["argument", "unit", "out"],
        17 => &[
            "values",
            "rows",
            "from_units",
            "from_lens",
            "to",
            "to_len",
            "out",
        ],
        18 => &[
            "value", "std_dev", "from", "from_len", "to", "to_len", "out",
        ],
        19 => &["value", "std_dev", "from", "to", "out"],
        _ => &[],
    }
}

/// The integer of a float, or `None` when it is not an integer of 62 bits.
fn int_of(x: f64) -> Option<i64> {
    let bits = x.to_bits();
    if bits << 1 == 0 {
        return Some(0);
    }
    let shift = i32::try_from((bits >> 52) & 0x7ff).ok()? - 1075;
    let m = (bits & ((1 << 52) - 1)) | (1 << 52);
    let v = if shift >= 0 {
        if shift > 10 {
            return None;
        }
        m << shift
    } else {
        let s = u32::try_from(-shift).ok().filter(|s| *s <= 52)?;
        if m & ((1 << s) - 1) != 0 {
            return None;
        }
        m >> s
    };
    let v = i64::try_from(v).ok()?;
    Some(if bits >> 63 == 1 { -v } else { v })
}

struct Rd<'a> {
    a: &'a [f64],
}
impl<'a> Rd<'a> {
    fn take(&mut self, n: usize) -> R<&'a [f64]> {
        let (head, tail) = self.a.split_at_checked(n).ok_or(E::Bad("too few values"))?;
        self.a = tail;
        Ok(head)
    }
    fn one(&mut self) -> R<f64> {
        self.take(1)?
            .first()
            .copied()
            .ok_or(E::Bad("too few values"))
    }
    fn int(&mut self) -> R<i64> {
        int_of(self.one()?).ok_or(E::Bad("not an integer"))
    }
    fn i32(&mut self) -> R<i32> {
        i32::try_from(self.int()?).map_err(|_| E::Bad("not an i32"))
    }
    fn len(&mut self) -> R<usize> {
        usize::try_from(self.int()?).map_err(|_| E::Bad("not a length"))
    }
    fn dims(&mut self) -> R<Dimension> {
        let mut e = [0; 7];
        for s in &mut e {
            *s = self.i32()?;
        }
        let [a, b, c, d, e, f, g] = e;
        Ok(Dimension::new(a, b, c, d, e, f, g))
    }
    fn big(&mut self) -> R<i128> {
        let mut b = [0u8; 16];
        for ch in b.chunks_exact_mut(4) {
            let limb = u32::try_from(self.int()?).map_err(|_| E::Bad("not a 32 bit limb"))?;
            ch.copy_from_slice(&limb.to_le_bytes());
        }
        Ok(i128::from_le_bytes(b))
    }
    fn rational(&mut self) -> R<Fraction> {
        let (n, d) = (self.big()?, self.big()?);
        Ok(rational::new(n, d)?)
    }
    fn unit(&mut self, name: &'static str) -> R<Unit> {
        let (dim, pi) = (self.dims()?, self.i32()?);
        let (num, den, offset) = (self.big()?, self.big()?, self.big()?);
        self.big()?;
        self.one()?;
        if offset != 0 {
            return Err(E::Core(Error::InvalidInput {
                name,
                reason: AFFINE,
            }));
        }
        Ok(Unit::new(dim, rational::new(num, den)?, pi)?)
    }
    fn text_n(&mut self, n: usize) -> R<String> {
        let bytes: Option<Vec<u8>> = self
            .take(n)?
            .iter()
            .map(|x| int_of(*x).and_then(|v| u8::try_from(v).ok()))
            .collect();
        String::from_utf8(bytes.ok_or(E::Bad("not a byte"))?).map_err(|_| {
            E::Core(Error::InvalidInput {
                name: "text",
                reason: "must be UTF-8",
            })
        })
    }
    fn text(&mut self) -> R<String> {
        let n = self.len()?;
        self.text_n(n)
    }
    fn rest(&mut self) -> R<String> {
        self.text_n(self.a.len())
    }
    fn done(&self) -> R<()> {
        if self.a.is_empty() {
            Ok(())
        } else {
            Err(E::Bad("too many values"))
        }
    }
}

fn put_n(o: &mut Vec<f64>, n: usize) {
    o.push(f64::from(u32::try_from(n).unwrap_or(u32::MAX)));
}
fn put_big(o: &mut Vec<f64>, v: i128) {
    for ch in v.to_le_bytes().chunks_exact(4) {
        if let Ok(b) = <[u8; 4]>::try_from(ch) {
            o.push(f64::from(u32::from_le_bytes(b)));
        }
    }
}
fn put_rat(o: &mut Vec<f64>, r: Fraction) {
    put_big(o, r.numer());
    put_big(o, r.denom());
}
fn put_conv(o: &mut Vec<f64>, k: &Conversion) {
    put_rat(o, k.ratio());
    o.push(f64::from(k.pi()));
    put_rat(o, k.zero());
}
fn put_text(o: &mut Vec<f64>, s: &str) {
    o.extend(s.bytes().map(f64::from));
}
fn put_lp(o: &mut Vec<f64>, s: &str) {
    put_n(o, s.len());
    put_text(o, s);
}
fn put_unit<T: Float>(o: &mut Vec<f64>, u: &Unit) -> R<()> {
    o.extend(u.dimension().exponents.iter().map(|e| f64::from(*e)));
    o.push(f64::from(u.pi()));
    put_rat(o, u.factor());
    put_rat(o, u.offset());
    o.push(g::factor_value::<T>(u)?.to_f64());
    Ok(())
}
fn put_row<T: Float>(o: &mut Vec<f64>, a: &Argument) -> R<()> {
    o.push(f64::from(a.role == Role::Output));
    put_unit::<T>(o, &a.unit)?;
    for s in [
        a.krate,
        a.function,
        a.variant,
        a.name,
        a.stated,
        a.expression,
    ] {
        put_lp(o, s);
    }
    Ok(())
}

fn exec_algebra<T: Float>(f: u32, r: &mut Rd<'_>, o: &mut Vec<f64>) -> R<()> {
    match f {
        0 | 1 => {
            let (a, b) = (r.unit("a")?, r.unit("b")?);
            r.done()?;
            put_unit::<T>(
                o,
                &if f == 0 {
                    g::product(&a, &b)?
                } else {
                    g::quotient(&a, &b)?
                },
            )
        }
        2 | 3 => {
            let (u, k) = (r.unit("u")?, r.i32()?);
            r.done()?;
            put_unit::<T>(
                o,
                &if f == 2 {
                    g::power(&u, k)?
                } else {
                    g::root(&u, k)?
                },
            )
        }
        4 => {
            let u = r.unit("u")?;
            r.done()?;
            o.push(g::factor_value::<T>(&u)?.to_f64());
            Ok(())
        }
        _ => {
            let (from, to) = (r.unit("from")?, r.unit("to")?);
            r.done()?;
            put_conv(o, &g::conversion(&from, &to)?);
            Ok(())
        }
    }
}

fn exec_convert<T: Float>(f: u32, r: &mut Rd<'_>, o: &mut Vec<f64>) -> R<()> {
    match f {
        6 => {
            let value = T::from_f64(r.one()?);
            let (from, to) = (r.unit("from")?, r.unit("to")?);
            r.done()?;
            o.push(g::convert(value, &from, &to)?.to_f64());
        }
        7 => {
            let value = r.rational()?;
            let (from, to) = (r.unit("from")?, r.unit("to")?);
            r.done()?;
            put_rat(o, g::convert_exact(value, &from, &to)?);
        }
        8 => {
            let (d, cap) = (r.dims()?, r.len()?);
            r.done()?;
            if cap > MAX_VALUES {
                return Err(E::Bad("the buffer is too long"));
            }
            put_text(o, g::format_base(d, &mut vec![0u8; cap])?);
        }
        _ => {
            let u = r.unit("u")?;
            r.done()?;
            put_text(o, g::symbol_of(&u)?);
        }
    }
    Ok(())
}

fn exec_text<T: Float>(f: u32, r: &mut Rd<'_>, o: &mut Vec<f64>) -> R<()> {
    match f {
        10 => put_unit::<T>(o, &g::find_unit(&r.rest()?)?)?,
        11 => {
            let p = g::find_prefix(&r.rest()?)?;
            o.push(f64::from(p.exponent));
            put_lp(o, p.symbol);
            put_text(o, p.name);
        }
        12 => put_unit::<T>(o, &g::parse_unit(&r.rest()?)?)?,
        _ => {
            let value = T::from_f64(r.one()?);
            let from = r.text()?;
            o.push(g::convert_text(value, &from, &r.rest()?)?.to_f64());
        }
    }
    Ok(())
}

fn exec_signature<T: Float>(f: u32, r: &mut Rd<'_>, o: &mut Vec<f64>) -> R<()> {
    match f {
        14 => {
            let (k, n) = (r.text()?, r.text()?);
            let rows = g::arguments(&k, &n, &r.rest()?)?;
            put_n(o, rows.len());
            rows.iter().try_for_each(|a| put_row::<T>(o, a))
        }
        15 => {
            let (k, n, v) = (r.text()?, r.text()?, r.text()?);
            put_row::<T>(o, g::find_argument(&k, &n, &v, &r.rest()?)?)
        }
        _ => {
            let (argument, unit) = (r.unit("argument")?, r.unit("unit")?);
            r.done()?;
            let row = Argument {
                krate: "",
                function: "",
                variant: "",
                role: Role::Input,
                name: "",
                stated: "",
                expression: "",
                unit: argument,
            };
            put_conv(o, &g::check_argument(&row, &unit)?);
            Ok(())
        }
    }
}

/// Number of the call that converts a table: `rows`, the values, the length-prefixed `to`, then
/// one length-prefixed text for each row. The result is converted, failed, 1 or 0 for a first
/// failed row, its index, the 7 exponents of `to`, the values and the status codes of the rows.
fn exec_table<T: Float>(r: &mut Rd<'_>, o: &mut Vec<f64>) -> R<()> {
    let rows = r.len()?;
    let values: Vec<T> = r.take(rows)?.iter().map(|x| T::from_f64(*x)).collect();
    let to = r.text()?;
    let mut texts = Vec::new();
    for _ in 0..rows {
        texts.push(r.text()?);
    }
    r.done()?;
    let refs: Vec<&str> = texts.iter().map(String::as_str).collect();
    let mut out = vec![T::from_f64(f64::NAN); rows];
    let mut errors = vec![None; rows];
    let s = g::whole_task::convert_table(&values, &refs, &to, &mut out, &mut errors)?;
    put_n(o, s.converted);
    put_n(o, s.failed);
    o.push(f64::from(s.first_failed.is_some()));
    put_n(o, s.first_failed.unwrap_or(0));
    o.extend(s.dimension.exponents.iter().map(|e| f64::from(*e)));
    o.extend(out.iter().map(|x| x.to_f64()));
    o.extend(
        errors
            .iter()
            .map(|e| e.as_ref().map_or(0.0, |e| f64::from(c::error_code(e, &[])))),
    );
    Ok(())
}

/// Number of the call that converts a value with its standard deviation between two unit texts:
/// value, `std_dev`, length-prefixed `from`, `to` to the end. The result is value, `std_dev`.
pub const MEASURED_TEXT: u32 = 18;
/// Number of the same call with two units: value, `std_dev`, `from`, `to`.
pub const MEASURED_UNITS: u32 = 19;

fn exec_measured<T: Float>(f: u32, r: &mut Rd<'_>, o: &mut Vec<f64>) -> R<()> {
    let value = T::from_f64(r.one()?);
    let std_dev = T::from_f64(r.one()?);
    let m = g::uncertain::Measured::new(value, std_dev).map_err(Error::from)?;
    let m = if f == MEASURED_TEXT {
        let from = r.text()?;
        g::uncertain::convert_text_u(m, &from, &r.rest()?)?
    } else {
        let (from, to) = (r.unit("from")?, r.unit("to")?);
        r.done()?;
        g::uncertain::convert_u(m, &from, &to)?
    };
    o.push(m.value().to_f64());
    o.push(m.std_dev().to_f64());
    Ok(())
}

/// Calls function number `function` on the argument list and fills `out` (empty on a failure).
///
/// # Errors
/// [`Fault::BadCall`] for a wrong count, an unknown number or more than 16777216 values;
/// [`Fault::Core`] for an error of the core.
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    let mut r = Rd { a: args };
    let res = if args.len() > MAX_VALUES {
        Err(E::Bad("more than 16777216 values"))
    } else {
        match function {
            0..=5 => exec_algebra::<T>(function, &mut r, out),
            6..=9 => exec_convert::<T>(function, &mut r, out),
            10..=13 => exec_text::<T>(function, &mut r, out),
            14..=16 => exec_signature::<T>(function, &mut r, out),
            17 => exec_table::<T>(&mut r, out),
            MEASURED_TEXT | MEASURED_UNITS => exec_measured::<T>(function, &mut r, out),
            _ => Err(E::Bad("unknown function number")),
        }
    };
    res.map_err(|e| {
        out.clear();
        match e {
            E::Bad(t) => Fault::BadCall(t),
            E::Core(e) => {
                let slices: Vec<&[&str]> =
                    names(function).iter().map(core::slice::from_ref).collect();
                Fault::Core(c::fault_of(&e, &slices))
            }
        }
    })
}

#[derive(Debug)]
struct State {
    args: Vec<f64>,
    result: Vec<f64>,
    detail: c::RmUnitsglueErrorDetail,
    stats: Vec<Vec<g::bulk::RunningSummary>>,
}
const ZERO: c::RmUnitsglueErrorDetail = c::RmUnitsglueErrorDetail {
    code: 0,
    set: 0,
    expected: 0,
    found: 0,
    index: 0,
    expected_value: 0.0,
    found_value: 0.0,
    field: [0; 32],
    reason: [0; 128],
};
std::thread_local! {
    static STATE: RefCell<State> =
        const { RefCell::new(State { args: Vec::new(), result: Vec::new(), detail: ZERO, stats: Vec::new() }) };
}

fn addr<T: ?Sized>(p: *const T) -> u32 {
    u32::try_from(p.addr()).unwrap_or(0)
}

fn run<T: Float>(function: u32) -> i32 {
    run_with(|args, result| call::<T>(function, args, result))
}

fn run_with(f: impl FnOnce(&[f64], &mut Vec<f64>) -> Result<(), Fault>) -> i32 {
    STATE.with_borrow_mut(|s| {
        let State {
            args,
            result,
            detail,
            ..
        } = s;
        *detail = ZERO;
        match f(args, result) {
            Ok(()) => 0,
            Err(Fault::BadCall(t)) => {
                detail.code = RM_UNITSGLUE_WASM_BAD_CALL;
                for (d, b) in detail.reason.iter_mut().zip(t.bytes().take(127)) {
                    *d = c_char::from_ne_bytes([b]);
                }
                RM_UNITSGLUE_WASM_BAD_CALL
            }
            Err(Fault::Core(f)) => {
                *detail = f.detail();
                detail.code
            }
        }
    })
}

/// Runs a function of the bulk table on a whole column with one call.
///
/// `args` holds one length for each input of the function, then the values of each input
/// column in order. The number of rows is the longest column; a column has that length or the
/// length 1 (its value is used for every row). `out` gets the result columns one after the
/// other (each has one value for each row), then one status code for each row. A bad row has
/// NaN results and a status that is not 0.
///
/// # Errors
/// [`Fault::BadCall`] for an unknown function, a wrong count of values, a column of a wrong
/// length or more than 16777216 values.
pub fn call_batch(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    let entry = g::bulk::BULK_FUNCTIONS
        .iter()
        .find(|f| f.id == function)
        .ok_or(Fault::BadCall("unknown bulk function"))?;
    if args.len() > MAX_VALUES {
        return Err(Fault::BadCall("more than 16777216 values"));
    }
    let bad = Fault::BadCall("a bulk column has a wrong length or count");
    let n_in = entry.inputs.len();
    let (lens, mut rest) = args.split_at_checked(n_in).ok_or(bad)?;
    let mut columns: Vec<&[f64]> = Vec::with_capacity(n_in);
    for len in lens {
        let n = int_of(*len)
            .and_then(|v| usize::try_from(v).ok())
            .ok_or(bad)?;
        let (head, tail) = rest.split_at_checked(n).ok_or(bad)?;
        columns.push(head);
        rest = tail;
    }
    if !rest.is_empty() {
        return Err(bad);
    }
    let rows = columns.iter().map(|c| c.len()).max().unwrap_or(0);
    let n_out = entry.outputs.len();
    if rows.saturating_mul(n_out + 1) > MAX_VALUES {
        return Err(Fault::BadCall("more than 16777216 values"));
    }
    out.resize(rows * n_out, 0.0);
    let mut status = vec![0_i32; rows];
    let mut outs: [&mut [f64]; g::bulk::MAX_OUTPUTS] = [&mut [], &mut []];
    if rows > 0 {
        for (slot, chunk) in outs.iter_mut().zip(out.chunks_mut(rows)) {
            *slot = chunk;
        }
    }
    let outs = outs.get_mut(..n_out).ok_or(bad)?;
    g::bulk::call_batch(function, &columns, outs, &mut status).map_err(|_| bad)?;
    out.extend(status.iter().map(|s| f64::from(*s)));
    Ok(())
}

/// Sizes the argument list (all 0.0) and returns its address; above 16777216 values the next
/// call answers 100.
#[unsafe(no_mangle)]
pub extern "C" fn rm_unitsglue_wasm_args(count: u32) -> u32 {
    STATE.with_borrow_mut(|s| {
        s.args.clear();
        s.args.resize(
            usize::try_from(count)
                .unwrap_or(usize::MAX)
                .min(MAX_VALUES + 1),
            0.0,
        );
        addr(s.args.as_ptr())
    })
}
/// Calls function `function` with `f64` arithmetic; returns the status (0, a C code or 100).
#[unsafe(no_mangle)]
pub extern "C" fn rm_unitsglue_wasm_call(function: u32) -> i32 {
    run::<f64>(function)
}
/// Calls function `function` with `f32` arithmetic; returns the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_unitsglue_wasm_call_f32(function: u32) -> i32 {
    run::<f32>(function)
}
/// Calls bulk function `function` (an id of the bulk table) on the columns in the argument list
/// with one call; returns the status (0 or 100). The result list holds the result columns, then
/// one status for each row.
#[unsafe(no_mangle)]
pub extern "C" fn rm_unitsglue_wasm_call_batch(function: u32) -> i32 {
    run_with(|args, result| call_batch(function, args, result))
}
/// The number of values that one result column of a statistics read has.
pub const STATS_FIELDS: usize = 8;
/// The status of a statistics call with a handle that is not in use.
const NO_HANDLE: Fault = Fault::BadCall("unknown statistics handle");

/// Makes statistics for `columns` result columns (an empty running summary for each) and returns
/// the handle, or `u32::MAX` when `columns` is above 16.
#[unsafe(no_mangle)]
pub extern "C" fn rm_unitsglue_wasm_stats_new(columns: u32) -> u32 {
    STATE.with_borrow_mut(|s| {
        let n = usize::try_from(columns).unwrap_or(usize::MAX);
        if n > 16 {
            return u32::MAX;
        }
        s.stats.push(vec![g::bulk::RunningSummary::new(); n]);
        u32::try_from(s.stats.len() - 1).unwrap_or(u32::MAX)
    })
}
/// Gives the memory of the statistics `handle` back (the handle stays, with no columns).
#[unsafe(no_mangle)]
pub extern "C" fn rm_unitsglue_wasm_stats_free(handle: u32) {
    STATE.with_borrow_mut(|s| {
        if let Some(v) = s
            .stats
            .get_mut(usize::try_from(handle).unwrap_or(usize::MAX))
        {
            *v = Vec::new();
        }
    });
}
/// Calls bulk function `function` like `rm_unitsglue_wasm_call_batch` and fills the statistics of
/// the results in the same call. The argument list starts with the statistics handle and the
/// number of the first row of this call in the whole file, then the list of `call_batch`. The
/// result list is the one of `call_batch`. A failed row is counted and left out of the mean, the
/// minimum and the maximum. Returns the status (0 or 100); on a failure nothing changes.
#[unsafe(no_mangle)]
pub extern "C" fn rm_unitsglue_wasm_call_batch_stats(function: u32) -> i32 {
    STATE.with_borrow_mut(|s| {
        let State {
            args,
            result,
            detail,
            stats,
        } = s;
        *detail = ZERO;
        let mut run = || -> Result<(), Fault> {
            let (head, rest) = args.split_at_checked(2).ok_or(NO_HANDLE)?;
            let handle = head
                .first()
                .and_then(|v| int_of(*v))
                .and_then(|v| usize::try_from(v).ok())
                .ok_or(NO_HANDLE)?;
            let first = head
                .get(1)
                .and_then(|v| int_of(*v))
                .and_then(|v| u64::try_from(v).ok())
                .ok_or(Fault::BadCall("the first row is not a whole number"))?;
            let sums = stats.get_mut(handle).ok_or(NO_HANDLE)?;
            call_batch(function, rest, result)?;
            let n_out = sums.len();
            if g::bulk::BULK_FUNCTIONS
                .iter()
                .find(|f| f.id == function)
                .is_none_or(|f| f.outputs.len() != n_out)
            {
                result.clear();
                return Err(Fault::BadCall("the statistics have a wrong column count"));
            }
            let rows = result.len() / (n_out + 1);
            let (columns, codes) = result.split_at(rows * n_out);
            let mut next = sums.clone();
            for (sum, column) in next.iter_mut().zip(columns.chunks(rows.max(1))) {
                for (i, (v, code)) in column.iter().zip(codes).enumerate() {
                    if *code == 0.0 {
                        sum.push(first.saturating_add(u64::try_from(i).unwrap_or(0)), *v);
                    } else {
                        sum.push_failed();
                    }
                }
            }
            *sums = next;
            Ok(())
        };
        match run() {
            Ok(()) => 0,
            Err(f) => fault_status(detail, f),
        }
    })
}
/// Merges the statistics `other` into the statistics `into` (the same number of columns), for
/// example the parts of two workers. Returns 0, or 100 for a bad handle or a different count.
#[unsafe(no_mangle)]
pub extern "C" fn rm_unitsglue_wasm_stats_merge(into: u32, other: u32) -> i32 {
    STATE.with_borrow_mut(|s| {
        s.detail = ZERO;
        let a = usize::try_from(into).unwrap_or(usize::MAX);
        let b = usize::try_from(other).unwrap_or(usize::MAX);
        let part = match s.stats.get(b) {
            Some(p) if s.stats.get(a).is_some_and(|x| x.len() == p.len()) => p.clone(),
            _ => return fault_status(&mut s.detail, NO_HANDLE),
        };
        if let Some(target) = s.stats.get_mut(a) {
            for (t, p) in target.iter_mut().zip(&part) {
                t.merge(p);
            }
        }
        0
    })
}
/// Reads the statistics `handle` into the result list: for each column eight values (the count
/// of good rows, the count of failed rows, the mean, the sample standard deviation, the row of the
/// minimum, the minimum, the row of the maximum, the maximum). A value that does not exist is NaN
/// (a row is 0). Returns 0 or 100.
#[unsafe(no_mangle)]
pub extern "C" fn rm_unitsglue_wasm_stats_read(handle: u32) -> i32 {
    STATE.with_borrow_mut(|s| {
        s.detail = ZERO;
        let Some(sums) = s.stats.get(usize::try_from(handle).unwrap_or(usize::MAX)) else {
            return fault_status(&mut s.detail, NO_HANDLE);
        };
        s.result.clear();
        for sum in sums {
            let (min_row, min) = sum.min().map_or((0.0, f64::NAN), |(r, v)| (u64_f64(r), v));
            let (max_row, max) = sum.max().map_or((0.0, f64::NAN), |(r, v)| (u64_f64(r), v));
            s.result.extend([
                u64_f64(sum.count()),
                u64_f64(sum.failed()),
                sum.mean().unwrap_or(f64::NAN),
                sum.std_dev().unwrap_or(f64::NAN),
                min_row,
                min,
                max_row,
                max,
            ]);
        }
        0
    })
}
/// A count as `f64`, from its two 32-bit halves (exact up to 2^53).
fn u64_f64(v: u64) -> f64 {
    f64::from(u32::try_from(v >> 32).unwrap_or(u32::MAX)) * 4_294_967_296.0
        + f64::from(u32::try_from(v & 0xFFFF_FFFF).unwrap_or(0))
}
/// Writes a fault to the detail and returns its status.
fn fault_status(detail: &mut c::RmUnitsglueErrorDetail, fault: Fault) -> i32 {
    match fault {
        Fault::BadCall(t) => {
            detail.code = RM_UNITSGLUE_WASM_BAD_CALL;
            for (d, b) in detail.reason.iter_mut().zip(t.bytes().take(127)) {
                *d = c_char::from_ne_bytes([b]);
            }
            RM_UNITSGLUE_WASM_BAD_CALL
        }
        Fault::Core(f) => {
            *detail = f.detail();
            detail.code
        }
    }
}
/// Finds the index in the unit table (the unit of a bulk call) of the symbol whose UTF-8 bytes
/// are the argument list, one byte for each value; the result list has the one index. Returns 0
/// or 100.
#[unsafe(no_mangle)]
pub extern "C" fn rm_unitsglue_wasm_unit_index() -> i32 {
    run_with(|args, result| {
        result.clear();
        let bytes: Option<Vec<u8>> = args
            .iter()
            .map(|v| int_of(*v).and_then(|n| u8::try_from(n).ok()))
            .collect();
        let text = bytes
            .and_then(|b| String::from_utf8(b).ok())
            .ok_or(Fault::BadCall("expected UTF-8 text"))?;
        let index = g::UNITS
            .iter()
            .position(|d| d.symbol == text)
            .ok_or(Fault::BadCall("unknown unit symbol"))?;
        result.push(f64::from(u32::try_from(index).unwrap_or(u32::MAX)));
        Ok(())
    })
}
/// The address of the result list (valid until the next call).
#[unsafe(no_mangle)]
pub extern "C" fn rm_unitsglue_wasm_result_ptr() -> u32 {
    STATE.with_borrow(|s| addr(s.result.as_ptr()))
}
/// The number of `f64` values of the result list.
#[unsafe(no_mangle)]
pub extern "C" fn rm_unitsglue_wasm_result_len() -> u32 {
    STATE.with_borrow(|s| u32::try_from(s.result.len()).unwrap_or(u32::MAX))
}
/// The address of the error detail (the struct of the C library, 208 bytes) of the last call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_unitsglue_wasm_error_ptr() -> u32 {
    STATE.with_borrow(|s| addr(&raw const s.detail))
}
/// The number of functions.
#[unsafe(no_mangle)]
pub extern "C" fn rm_unitsglue_wasm_function_count() -> u32 {
    u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0)
}
/// The address of the 0 ended name of a function, or 0 for an unknown number.
#[unsafe(no_mangle)]
pub extern "C" fn rm_unitsglue_wasm_function_name(function: u32) -> u32 {
    let i = usize::try_from(function).unwrap_or(usize::MAX);
    FUNCTION_NAMES.get(i).map_or(0, |n| addr(n.as_ptr()))
}
/// The address of the 0 ended name of a status (`bad_call` for 100).
#[unsafe(no_mangle)]
pub extern "C" fn rm_unitsglue_wasm_status_name(status: i32) -> u32 {
    if status == RM_UNITSGLUE_WASM_BAD_CALL {
        return addr(c"bad_call".as_ptr());
    }
    addr(c::rm_unitsglue_error_kind_name(status))
}
/// The address of the 0 ended library version.
#[unsafe(no_mangle)]
pub extern "C" fn rm_unitsglue_wasm_version() -> u32 {
    addr(c::rm_unitsglue_version())
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::fmt::Debug;

    fn ok<V>(r: Result<V, Error>) -> V {
        r.unwrap_or_else(|_| std::process::abort())
    }
    fn un(s: &str) -> Unit {
        ok(g::find_unit(s))
    }
    fn rec<T: Float>(u: &Unit) -> Vec<f64> {
        let mut o = Vec::new();
        assert!(put_unit::<T>(&mut o, u).is_ok());
        o
    }
    fn tx(s: &str) -> Vec<f64> {
        let mut o = Vec::new();
        put_text(&mut o, s);
        o
    }
    fn lp(s: &str) -> Vec<f64> {
        let mut o = Vec::new();
        put_lp(&mut o, s);
        o
    }
    fn bits(v: &[f64]) -> Vec<u64> {
        v.iter().map(|x| x.to_bits()).collect()
    }
    /// Calls with the float type and returns the result list.
    fn go<T: Float>(f: u32, args: &[&[f64]]) -> Vec<f64> {
        let mut out = vec![1.0];
        let r = call::<T>(f, &args.concat(), &mut out);
        assert_eq!(r, Ok(()), "function {f}");
        out
    }
    fn conv(k: &Conversion) -> Vec<f64> {
        let mut o = Vec::new();
        put_conv(&mut o, k);
        o
    }
    fn rat(r: Fraction) -> Vec<f64> {
        let mut o = Vec::new();
        put_rat(&mut o, r);
        o
    }
    fn row<T: Float>(a: &Argument) -> Vec<f64> {
        let mut o = Vec::new();
        assert!(put_row::<T>(&mut o, a).is_ok());
        o
    }
    fn same(got: &[f64], want: &[f64]) {
        assert_eq!(bits(got), bits(want));
    }

    fn every_function<T: Float>() {
        let (m, ft, psi) = (un("m"), un("ft"), un("psi"));
        let (rm, rf, rp) = (rec::<T>(&m), rec::<T>(&ft), rec::<T>(&psi));
        let sq = ok(g::power(&m, 2));
        same(
            &go::<T>(0, &[&rm, &rf]),
            &rec::<T>(&ok(g::product(&m, &ft))),
        );
        same(
            &go::<T>(1, &[&rm, &rf]),
            &rec::<T>(&ok(g::quotient(&m, &ft))),
        );
        same(&go::<T>(2, &[&rm, &[2.0]]), &rec::<T>(&sq));
        same(
            &go::<T>(3, &[&rec::<T>(&sq), &[2.0]]),
            &rec::<T>(&ok(g::root(&sq, 2))),
        );
        same(
            &go::<T>(4, &[&rf]),
            &[ok(g::factor_value::<T>(&ft)).to_f64()],
        );
        same(&go::<T>(5, &[&rf, &rm]), &conv(&ok(g::conversion(&ft, &m))));
        let want = ok(g::convert(T::from_f64(3.1), &ft, &m)).to_f64();
        same(&go::<T>(6, &[&[3.1], &rf, &rm]), &[want]);
        let half = ok(rational::new(1, 2));
        let exact = rat(ok(g::convert_exact(half, &ft, &m)));
        same(&go::<T>(7, &[&rat(half), &rf, &rm]), &exact);
        let mut buf = [0u8; 64];
        let base = ok(g::format_base(
            Dimension::new(1, 1, -2, 0, 0, 0, 0),
            &mut buf,
        ));
        same(
            &go::<T>(8, &[&[1.0, 1.0, -2.0, 0.0, 0.0, 0.0, 0.0], &[64.0]]),
            &tx(base),
        );
        same(&go::<T>(9, &[&rp]), &tx(ok(g::symbol_of(&psi))));
        same(&go::<T>(10, &[&tx("ft")]), &rf);
        let p = ok(g::find_prefix("k"));
        let want = [vec![f64::from(p.exponent)], lp(p.symbol), tx(p.name)].concat();
        same(&go::<T>(11, &[&tx("k")]), &want);
        same(
            &go::<T>(12, &[&tx("m/s")]),
            &rec::<T>(&ok(g::parse_unit("m/s"))),
        );
        let want = ok(g::convert_text(T::from_f64(2.5), "ft", "m")).to_f64();
        same(&go::<T>(13, &[&[2.5], &lp("ft"), &tx("m")]), &[want]);
        let Some(a) = g::ARGUMENTS.iter().find(|a| !a.unit.is_affine()) else {
            return;
        };
        let keys = [lp(a.krate), lp(a.function), tx(a.variant)].concat();
        let rows = ok(g::arguments(a.krate, a.function, a.variant));
        let mut want = vec![f64::from(u32::try_from(rows.len()).unwrap_or(0))];
        for r in rows {
            want.extend(row::<T>(r));
        }
        same(&go::<T>(14, &[&keys]), &want);
        let found = ok(g::find_argument(a.krate, a.function, a.variant, a.name));
        let keys = [lp(a.krate), lp(a.function), lp(a.variant), tx(a.name)].concat();
        same(&go::<T>(15, &[&keys]), &row::<T>(found));
        let want = conv(&ok(g::check_argument(a, &a.unit)));
        same(
            &go::<T>(16, &[&rec::<T>(&a.unit), &rec::<T>(&a.unit)]),
            &want,
        );
    }

    #[test]
    fn every_function_gives_the_core_bits() {
        every_function::<f64>();
        every_function::<f32>();
    }

    #[test]
    fn unit_record_round_trips() {
        let u = ok(g::parse_unit("lbf/in^2"));
        assert_eq!(Rd { a: &rec::<f64>(&u) }.unit("u").ok(), Some(u));
    }

    fn fails<V: Debug>(function: u32, args: &[&[f64]], core: Result<V, Error>) -> c::Fault {
        let e = core.err();
        assert!(e.is_some());
        let Some(e) = e else { std::process::abort() };
        let slices: Vec<&[&str]> = names(function).iter().map(core::slice::from_ref).collect();
        let mut out = vec![1.0];
        let r = call::<f64>(function, &args.concat(), &mut out);
        assert_eq!(out, Vec::<f64>::new());
        let want = Err(Fault::Core(c::fault_of(&e, &slices)));
        assert_eq!(r, want);
        let Err(Fault::Core(f)) = r else {
            std::process::abort()
        };
        assert_eq!(f.detail().code, c::error_code(&e, &slices));
        f
    }

    #[test]
    fn a_core_error_gives_its_c_code_and_detail() {
        let (m, kg) = (un("m"), un("kg"));
        let (rm, rk) = (rec::<f64>(&m), rec::<f64>(&kg));
        let f = fails(3, &[&rm, &[0.0]], g::root(&m, 0));
        assert_eq!(f.detail().code, 2 * 256 + c::RM_UNITSGLUE_INVALID_INPUT);
        assert_eq!(
            f.detail().field.first().copied(),
            Some(c_char::from_ne_bytes(*b"n"))
        );
        fails(6, &[&[1.0], &rm, &rk], g::convert(1.0, &m, &kg));
        fails(10, &[&tx("zz_none")], g::find_unit("zz_none"));
        fails(12, &[&tx("m +")], g::parse_unit("m +"));
        fails(
            15,
            &[&lp("x"), &lp("y"), &lp("z"), &tx("w")],
            g::find_argument("x", "y", "z", "w"),
        );
        let d = Dimension::new(1, 1, -2, 0, 0, 0, 0);
        let mut none: [u8; 0] = [];
        let args = [&[1.0, 1.0, -2.0, 0.0, 0.0, 0.0, 0.0][..], &[0.0]];
        fails(8, &args, g::format_base(d, &mut none).map(str::len));
    }

    #[test]
    fn a_bad_call_gives_100_and_an_empty_result() {
        let mut out = vec![1.0];
        for (f, args) in [
            (0, vec![1.0]),
            (99, vec![]),
            (2, vec![]),
            (4, [rec::<f64>(&un("m")), vec![7.0]].concat()),
        ] {
            assert!(
                matches!(call::<f64>(f, &args, &mut out), Err(Fault::BadCall(_))),
                "{f}"
            );
            assert_eq!(out, Vec::<f64>::new());
        }
        let too_long = vec![0.0; MAX_VALUES + 1];
        assert!(matches!(
            call::<f32>(10, &too_long, &mut out),
            Err(Fault::BadCall(_))
        ));
        rm_unitsglue_wasm_args(1);
        assert_eq!(rm_unitsglue_wasm_call(0), RM_UNITSGLUE_WASM_BAD_CALL);
        assert_eq!(rm_unitsglue_wasm_call_f32(99), 100);
        assert_eq!(rm_unitsglue_wasm_result_len(), 0);
        assert_eq!(rm_unitsglue_wasm_function_count(), 18);
    }

    #[test]
    fn function_names_count_the_c_export_lines() {
        let source = include_str!("../../capi/src/lib.rs");
        let without_c_export = 0;
        assert_eq!(
            FUNCTION_NAMES.len(),
            source.matches("\nexport!(\"").count() + without_c_export
        );
    }

    fn unit_index(symbol: &str) -> f64 {
        let at = g::UNITS.iter().position(|d| d.symbol == symbol);
        f64::from(u32::try_from(at.unwrap_or(0)).unwrap_or(0))
    }
    /// The args list of a bulk `convert`: three lengths, then the values of the columns.
    fn batch_args(columns: [&[f64]; 3]) -> Vec<f64> {
        let mut a: Vec<f64> = columns
            .iter()
            .map(|c| f64::from(u32::try_from(c.len()).unwrap_or(0)))
            .collect();
        for c in columns {
            a.extend_from_slice(c);
        }
        a
    }

    #[test]
    fn bulk_bad_row_is_marked_with_the_c_code() {
        // Given one bad row, then the good rows have the plain call and the bad row has code 1.
        let (ft, m) = (unit_index("ft"), unit_index("m"));
        let mut out = Vec::new();
        assert!(
            call_batch(
                0,
                &batch_args([&[1.0, f64::NAN, 2.0], &[ft], &[m]]),
                &mut out
            )
            .is_ok()
        );
        assert_eq!(out.len(), 6);
        assert!(out.get(1).is_some_and(|x| x.is_nan()));
        assert_eq!(out.get(3..), Some(&[0.0, 1.0, 0.0][..]));
        let plain: f64 = ok(g::convert(1.0, &un("ft"), &un("m")));
        assert_eq!(out.first().map(|x| x.to_bits()), Some(plain.to_bits()));
    }

    #[test]
    fn bulk_edge_lengths_agree_with_c() {
        // Given an empty column, then 0 rows; given columns of different length, then an error.
        let mut out = Vec::new();
        assert!(call_batch(0, &batch_args([&[], &[], &[]]), &mut out).is_ok());
        assert_eq!(out.len(), 0);
        let wrong = batch_args([&[1.0, 2.0, 3.0], &[1.0, 1.0], &[1.0]]);
        assert!(matches!(
            call_batch(0, &wrong, &mut out),
            Err(Fault::BadCall(_))
        ));
        assert!(matches!(
            call_batch(9, &[], &mut out),
            Err(Fault::BadCall(_))
        ));
    }
}
