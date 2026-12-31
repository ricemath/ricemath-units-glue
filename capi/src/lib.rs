//! C library over `ricemath-units-glue`: stateless error codes, a caller-owned error detail,
//! fixed `#[repr(C)]` unit structs and one export macro. No allocation, no stored state.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::{CStr, c_char};
use core::mem::{align_of, offset_of, size_of};
use ricemath_units_glue as g;
use ricemath_units_glue::{
    Argument, Conversion, Dimension, Error, Fraction, Prefix, Role, Unit, algebra, factor_value,
    rational,
};

#[cfg(feature = "std")]
extern crate std;

#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn halt(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

macro_rules! consts {
    ($($t:ty: $n:ident = $v:expr, $d:literal;)*) => { $(#[doc = $d] pub const $n: $t = $v;)* };
}
consts! {
    i32: RM_UNITSGLUE_OK = 0, "Success.";
    i32: RM_UNITSGLUE_INVALID_INPUT = 1, "`Error::InvalidInput`.";
    i32: RM_UNITSGLUE_SYNTAX = 2, "`Error::Syntax`.";
    i32: RM_UNITSGLUE_UNKNOWN_UNIT = 3, "`Error::UnknownUnit`.";
    i32: RM_UNITSGLUE_PREFIX_NOT_ALLOWED = 4, "`Error::PrefixNotAllowed`.";
    i32: RM_UNITSGLUE_AFFINE_IN_COMPOUND = 5, "`Error::AffineInCompound`.";
    i32: RM_UNITSGLUE_DIMENSION_MISMATCH = 6, "`Error::DimensionMismatch`.";
    i32: RM_UNITSGLUE_NO_VALUE = 7, "`Error::NoValue`.";
    i32: RM_UNITSGLUE_NULL_POINTER = 8, "A pointer argument is null.";
    i32: RM_UNITSGLUE_PANIC = 9, "The library panicked.";
    i32: RM_UNITSGLUE_UNKNOWN_ERROR = 10, "An error kind this library does not know.";
    u32: RM_UNITSGLUE_DETAIL_EXPECTED = 1, "Detail bit: `expected` is set.";
    u32: RM_UNITSGLUE_DETAIL_FOUND = 2, "Detail bit: `found` is set.";
    u32: RM_UNITSGLUE_DETAIL_INDEX = 4, "Detail bit: `index` is set.";
    u32: RM_UNITSGLUE_DETAIL_EXPECTED_VALUE = 8, "Detail bit: `expected_value` is set.";
    u32: RM_UNITSGLUE_DETAIL_FOUND_VALUE = 16, "Detail bit: `found_value` is set.";
}

const AFFINE: &str = "an affine unit (degC, degF) cannot enter a product, quotient, power or root";
const NULL_TEXT: &str = "the pointer is null";
const PANIC_TEXT: &str = "the library had an internal error";

fn code_at(kind: i32, pos: usize) -> i32 {
    let p = i32::try_from(pos).unwrap_or(0);
    p.saturating_add(1).saturating_mul(256).saturating_add(kind)
}

fn position_of(e: &Error, params: &[&[&str]]) -> Option<usize> {
    match e {
        Error::InvalidInput { name, .. } => params.iter().position(|p| p.contains(name)),
        _ => None,
    }
}

/// The code of a core error: `kind + 256 * (position + 1)`, or the kind alone.
/// `params[k]` holds the core error names of C parameter `k`.
#[must_use]
pub fn error_code(e: &Error, params: &[&[&str]]) -> i32 {
    let kind = match e {
        Error::InvalidInput { .. } => RM_UNITSGLUE_INVALID_INPUT,
        Error::Syntax { .. } => RM_UNITSGLUE_SYNTAX,
        Error::UnknownUnit { .. } => RM_UNITSGLUE_UNKNOWN_UNIT,
        Error::PrefixNotAllowed { .. } => RM_UNITSGLUE_PREFIX_NOT_ALLOWED,
        Error::AffineInCompound { .. } => RM_UNITSGLUE_AFFINE_IN_COMPOUND,
        Error::DimensionMismatch { .. } => RM_UNITSGLUE_DIMENSION_MISMATCH,
        Error::NoValue { .. } => RM_UNITSGLUE_NO_VALUE,
        _ => RM_UNITSGLUE_UNKNOWN_ERROR,
    };
    position_of(e, params).map_or(kind, |p| code_at(kind, p))
}

macro_rules! detail {
    ($($f:ident: $t:ty = $z:expr, $d:literal;)*) => {
        /// The error detail as the C caller sees it (208 bytes, caller-owned).
        #[repr(C)]
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct RmUnitsglueErrorDetail { $(#[doc = $d] pub $f: $t,)* }
        const ZERO: RmUnitsglueErrorDetail = RmUnitsglueErrorDetail { $($f: $z,)* };
    };
}
detail! {
    code: i32 = 0, "The return code.";
    set: u32 = 0, "Bits of the number fields that are set.";
    expected: u64 = 0, "Expected integer.";
    found: u64 = 0, "Found integer.";
    index: u64 = 0, "Index or byte position.";
    expected_value: f64 = 0.0, "Expected float.";
    found_value: f64 = 0.0, "Found float.";
    field: [c_char; 32] = [0; 32], "Name of the argument, 0 ended.";
    reason: [c_char; 128] = [0; 128], "Reason, 0 ended.";
}

/// A failure: the code, the argument name and the reason.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fault {
    code: i32,
    field: [c_char; 32],
    reason: &'static str,
    index: Option<usize>,
}

fn copy_text<const N: usize>(s: &str) -> [c_char; N] {
    let mut cut = N.saturating_sub(1).min(s.len());
    while !s.is_char_boundary(cut) {
        cut = cut.saturating_sub(1);
    }
    let mut out = [0; N];
    for (d, b) in out.iter_mut().zip(s.bytes().take(cut)) {
        *d = c_char::from_ne_bytes([b]);
    }
    out
}

#[rustfmt::skip]
fn fault(code: i32, field: &str, reason: &'static str, index: Option<usize>) -> Fault {
    Fault { code, field: copy_text(field), reason, index }
}

/// The fault of a core error.
#[must_use]
pub fn fault_of(e: &Error, params: &[&[&str]]) -> Fault {
    let (field, reason, index) = match *e {
        Error::InvalidInput { name, reason } => {
            (position_of(e, params).map_or("", |_| name), reason, None)
        }
        Error::Syntax { position, reason } => ("", reason, Some(position)),
        Error::UnknownUnit { position }
        | Error::PrefixNotAllowed { position }
        | Error::AffineInCompound { position } => ("", "", Some(position)),
        Error::NoValue { reason } => ("", reason, None),
        _ => ("", "", None),
    };
    fault(error_code(e, params), field, reason, index)
}

impl Fault {
    /// The detail struct of this fault.
    #[must_use]
    #[rustfmt::skip]
    pub fn detail(&self) -> RmUnitsglueErrorDetail {
        let index = self.index.and_then(|i| u64::try_from(i).ok());
        RmUnitsglueErrorDetail {
            code: self.code,
            set: u32::from(index.is_some()) * RM_UNITSGLUE_DETAIL_INDEX,
            index: index.unwrap_or(0),
            field: self.field,
            reason: copy_text(self.reason),
            ..ZERO
        }
    }
}

/// Writes the detail once (all zero on success) and returns the code.
fn finish(fault: Option<Fault>, detail: *mut RmUnitsglueErrorDetail) -> i32 {
    let (code, d) = fault.map_or((0, ZERO), |f| (f.code, f.detail()));
    if !detail.is_null() {
        // SAFETY: `detail` is not null (checked above) and the caller passes a writable struct.
        unsafe {
            detail.write(d);
        };
    }
    code
}

fn guarded<F: FnOnce() -> Result<(), Error>>(f: F) -> Option<Result<(), Error>> {
    #[cfg(feature = "std")]
    return std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)).ok();
    #[cfg(not(feature = "std"))]
    return Some(f());
}

/// Null checks (the first null wins), then the core call, then the detail.
#[rustfmt::skip]
fn run<F: FnOnce() -> Result<(), Error>>(
    params: &[&[&str]],
    nulls: &[bool],
    detail: *mut RmUnitsglueErrorDetail,
    f: F,
) -> i32 {
    let fault = if let Some(pos) = nulls.iter().position(|n| *n) {
        let name = params.get(pos).and_then(|p| p.first()).copied().unwrap_or("");
        Some(fault(code_at(RM_UNITSGLUE_NULL_POINTER, pos), name, NULL_TEXT, None))
    } else {
        match guarded(f) {
            Some(Ok(())) => None,
            Some(Err(e)) => Some(fault_of(&e, params)),
            None => Some(fault(RM_UNITSGLUE_PANIC, "", PANIC_TEXT, None)),
        }
    };
    finish(fault, detail)
}

/// Writes one output once; the caller calls it only on success.
fn put<T>(out: *mut T, v: T) {
    // SAFETY: `out` is not null (checked by `run`) and the caller guarantees it is writable.
    unsafe {
        out.write(v);
    };
}

/// An `i128` split in two (C has no portable 128-bit type).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmUnitsglueI128 {
    /// Low 64 bits.
    pub lo: u64,
    /// High 64 bits, signed.
    pub hi: i64,
}

impl RmUnitsglueI128 {
    #[rustfmt::skip]
    fn new(v: i128) -> Self {
        let lo = u64::try_from(v & i128::from(u64::MAX)).unwrap_or(0);
        Self { lo, hi: i64::try_from(v >> 64).unwrap_or(0) }
    }
    fn get(self) -> i128 {
        (i128::from(self.hi) << 64) | i128::from(self.lo)
    }
}

/// The float type of the `value` field.
pub trait Val: Copy + Default {
    /// The value of a unit in this float type.
    ///
    /// # Errors
    /// The core error when the value does not fit.
    fn of(u: &Unit) -> Result<Self, Error>;
}
#[rustfmt::skip]
impl Val for f64 { fn of(u: &Unit) -> Result<Self, Error> { Ok(u.value()) } }
#[rustfmt::skip]
impl Val for f32 { fn of(u: &Unit) -> Result<Self, Error> { factor_value::<f32>(u) } }

macro_rules! unit_struct {
    ($($f:ident: $t:ty, $d:literal;)*) => {
        /// A unit as a fixed, caller-owned struct (size 104).
        #[repr(C)]
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct RmUnitsglueUnitOf<V> { $(#[doc = $d] pub $f: $t,)* }
    };
}
unit_struct! {
    exponents: [i32; 7], "Exponents in the order of `BASE_UNITS` (kg, m, s, A, K, mol, cd).";
    pi: i32, "Power of pi.";
    factor_num: RmUnitsglueI128, "Factor numerator.";
    factor_den: RmUnitsglueI128, "Factor denominator.";
    offset_num: RmUnitsglueI128, "Offset numerator.";
    offset_den: RmUnitsglueI128, "Offset denominator.";
    value: V, "The value of the factor (output only; ignored on input).";
}
/// A unit with an `f64` value.
pub type RmUnitsglueUnit = RmUnitsglueUnitOf<f64>;
/// A unit with an `f32` value.
pub type RmUnitsglueUnitF32 = RmUnitsglueUnitOf<f32>;

impl<V: Val> RmUnitsglueUnitOf<V> {
    /// The one input helper: rejects an affine unit, else builds the core unit.
    #[rustfmt::skip]
    fn read(p: *const Self, name: &'static str) -> Result<Unit, Error> {
        // SAFETY: `run` checked that the pointer is not null; the caller passes a valid struct.
        Self::get(unsafe { &*p }, name)
    }
    #[rustfmt::skip]
    fn get(s: &Self, name: &'static str) -> Result<Unit, Error> {
        if s.offset_num.get() != 0 {
            return Err(Error::InvalidInput { name, reason: AFFINE });
        }
        let factor = rational::new(s.factor_num.get(), s.factor_den.get())?;
        let [e0, e1, e2, e3, e4, e5, e6] = s.exponents;
        Unit::new(Dimension::new(e0, e1, e2, e3, e4, e5, e6), factor, s.pi)
    }
    fn write(u: &Unit) -> Result<Self, Error> {
        Ok(Self {
            exponents: u.dimension().exponents,
            pi: u.pi(),
            factor_num: RmUnitsglueI128::new(u.factor().numer()),
            factor_den: RmUnitsglueI128::new(u.factor().denom()),
            offset_num: RmUnitsglueI128::new(u.offset().numer()),
            offset_den: RmUnitsglueI128::new(u.offset().denom()),
            value: V::of(u)?,
        })
    }
}

/// Text of static data: pointer and byte length (not 0 ended).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmUnitsglueText {
    /// First byte.
    pub ptr: *const u8,
    /// Number of bytes.
    pub len: usize,
}
#[rustfmt::skip]
impl From<&'static str> for RmUnitsglueText {
    fn from(s: &'static str) -> Self { Self { ptr: s.as_ptr(), len: s.len() } }
}

/// An exact fraction.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmUnitsglueRational {
    /// Numerator.
    pub num: RmUnitsglueI128,
    /// Denominator.
    pub den: RmUnitsglueI128,
}
#[rustfmt::skip]
impl From<Fraction> for RmUnitsglueRational {
    fn from(r: Fraction) -> Self {
        Self { num: RmUnitsglueI128::new(r.numer()), den: RmUnitsglueI128::new(r.denom()) }
    }
}

/// A conversion map `(v - zero) * ratio * pi^pi`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmUnitsglueConversion {
    /// The exact ratio of the factors.
    pub ratio: RmUnitsglueRational,
    /// Power of pi.
    pub pi: i32,
    /// The zero offset.
    pub zero: RmUnitsglueRational,
}
#[rustfmt::skip]
impl From<Conversion> for RmUnitsglueConversion {
    fn from(c: Conversion) -> Self {
        Self { ratio: c.ratio().into(), pi: c.pi(), zero: c.zero().into() }
    }
}

/// A prefix of the table.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmUnitsgluePrefix {
    /// The symbol.
    pub symbol: RmUnitsglueText,
    /// The name.
    pub name: RmUnitsglueText,
    /// The power of ten.
    pub exponent: i32,
}
#[rustfmt::skip]
impl From<&Prefix> for RmUnitsgluePrefix {
    fn from(p: &Prefix) -> Self {
        Self { symbol: p.symbol.into(), name: p.name.into(), exponent: p.exponent }
    }
}

/// The counts of one table conversion.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmUnitsglueTableSummary {
    /// The number of rows that were converted.
    pub converted: usize,
    /// The number of rows with an error.
    pub failed: usize,
    /// The index of the first row with an error (0 when `has_first_failed` is 0).
    pub first_failed: usize,
    /// 1 when `first_failed` is set, else 0.
    pub has_first_failed: i32,
    /// The exponents of the dimension of the target unit.
    pub dimension: [i32; 7],
}

/// An argument row of the signature table (role 0 is input, 1 is output).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmUnitsglueArgumentOf<V> {
    /// The crate name.
    pub krate: RmUnitsglueText,
    /// The function name.
    pub function: RmUnitsglueText,
    /// The variant name.
    pub variant: RmUnitsglueText,
    /// The argument name.
    pub name: RmUnitsglueText,
    /// The unit as stated.
    pub stated: RmUnitsglueText,
    /// The unit expression.
    pub expression: RmUnitsglueText,
    /// Role code.
    pub role: i32,
    /// The unit.
    pub unit: RmUnitsglueUnitOf<V>,
}
impl<V: Val> RmUnitsglueArgumentOf<V> {
    #[rustfmt::skip]
    fn of(a: &Argument) -> Result<Self, Error> {
        let t = RmUnitsglueText::from;
        Ok(Self {
            krate: t(a.krate), function: t(a.function), variant: t(a.variant),
            name: t(a.name), stated: t(a.stated), expression: t(a.expression),
            role: i32::from(a.role == Role::Output),
            unit: RmUnitsglueUnitOf::<V>::write(&a.unit)?,
        })
    }
}

/// Reads one C parameter: the null test and the core value.
trait Rd: Sized {
    type O;
    fn miss(&self) -> bool;
    fn rd(self, name: &'static str) -> Result<Self::O, Error>;
}
macro_rules! pass {
    ($($t:ty),*) => { $(#[rustfmt::skip] impl Rd for $t {
        type O = Self; fn miss(&self) -> bool { false }
        fn rd(self, _: &'static str) -> Result<Self, Error> { Ok(self) }
    })* };
}
pass!(f64, f32, i32, usize);
macro_rules! rd_ptr {
    ($($t:ty),*) => { $(#[rustfmt::skip] impl Rd for *const $t {
        type O = Self; fn miss(&self) -> bool { self.is_null() }
        fn rd(self, _: &'static str) -> Result<Self, Error> { Ok(self) }
    })* };
}
rd_ptr!(f64, f32, usize, *const u8);
macro_rules! rd {
    ($(<$($g:ident: $b:ident)?> $t:ty => $o:ty, |$s:ident, $n:ident| $e:expr;)*) => {$(
        #[rustfmt::skip]
        impl<$($g: $b)?> Rd for $t {
            type O = $o; fn miss(&self) -> bool { self.is_null() }
            fn rd($s, $n: &'static str) -> Result<$o, Error> { $e }
        }
    )*};
}
rd! {
    <T: Sized> *mut T => Self, |self, _n| Ok(self);
    <> *const u8 => Self, |self, _n| Ok(self);
    <V: Val> *const RmUnitsglueUnitOf<V> => Unit, |self, n| RmUnitsglueUnitOf::<V>::read(self, n);
    // SAFETY: the pointer is not null (checked by `run`); the caller passes a valid struct.
    <V: Val> *const RmUnitsglueArgumentOf<V> => Unit, |self, n| RmUnitsglueUnitOf::<V>::get(unsafe { &(*self).unit }, n);
    // SAFETY: the pointer is not null (checked by `run`); the caller passes a valid struct.
    <> *const RmUnitsglueRational => Fraction, |self, _n| { let r = unsafe { self.read() }; rational::new(r.num.get(), r.den.get()) };
    // SAFETY: the pointer is not null (checked by `run`); the caller passes 7 integers.
    <> *const [i32; 7] => Dimension, |self, _n| { let [a, b, c, d, e, f, g] = unsafe { self.read() }; Ok(Dimension::new(a, b, c, d, e, f, g)) };
}

/// The text of a pointer and a length.
fn txt<'a>(p: *const u8, n: usize) -> Result<&'a str, Error> {
    // SAFETY: `run` checked that `p` is not null; the caller passes `n` readable bytes.
    let s = unsafe { core::slice::from_raw_parts(p, n) };
    core::str::from_utf8(s).map_err(|_| Error::InvalidInput {
        name: "text",
        reason: "must be UTF-8",
    })
}
/// The caller buffer of a pointer and a length.
fn bytes<'a>(p: *mut u8, n: usize) -> &'a mut [u8] {
    // SAFETY: `run` checked that `p` is not null; the caller passes `n` writable bytes.
    unsafe { core::slice::from_raw_parts_mut(p, n) }
}

/// The argument rules of every C function (f64 is `double`, the `_f32` twin has `float`).
/// Integers keep their width (`u64` is `uint64_t`, `i64` `int64_t`, `usize` `size_t`, `u32`
/// `uint32_t`); `bool` is `int32_t` 0 or 1; an enum without data is an `int32_t` code.
/// A slice is a pointer and a `size_t` length (an empty slice is a pointer that is not null
/// with length 0); a text is a slice of UTF-8 bytes. A result struct is a `#[repr(C)]` mirror
/// with a `From` of the core struct. An `Option` result is the value and an `int32_t` flag.
/// A `Vec` result is a caller buffer, its capacity and a written count. A callback is a C
/// function pointer with a `void *ctx`. Outputs come last, then `detail`.
macro_rules! abi {
    ($v:ty; unit) => { *const RmUnitsglueUnitOf<$v> };
    ($v:ty; unit_out) => { *mut RmUnitsglueUnitOf<$v> };
    ($v:ty; arg) => { *const RmUnitsglueArgumentOf<$v> };
    ($v:ty; arg_out) => { *mut RmUnitsglueArgumentOf<$v> };
    ($v:ty; val) => { $v };
    ($v:ty; val_out) => { *mut $v };
    ($v:ty; vals) => { *const $v };
    ($v:ty; vals_out) => { *mut $v };
    ($v:ty; meas_out) => { *mut crate::uncertain::RmMeasuredOf<$v> };
    ($v:ty; $($t:tt)*) => { $($t)* };
}
macro_rules! export {
    ($doc:literal, $n64:ident, $n32:ident, $ps:tt, $body:block) => {
        export!(@one $doc, $n64, f64, $ps, $body);
        export!(@one $doc, $n32, f32, $ps, $body);
    };
    (@one $doc:literal, $name:ident, $v:ty, ($($p:ident : [$($k:tt)+]),*), $body:block) => {
        #[doc = $doc]
        ///
        /// # Safety
        ///
        /// Each pointer is null or valid for its type; `detail` is null or writable.
        /// The return value is 0 or `kind + 256 * (position + 1)`.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            $($p: abi!($v; $($k)+),)*
            detail: *mut RmUnitsglueErrorDetail,
        ) -> i32 {
            type V = $v;
            type W = RmUnitsglueUnitOf<V>;
            let _: core::marker::PhantomData<(V, W)> = core::marker::PhantomData;
            let nulls = [$($p.miss()),*];
            run(&[$(&[stringify!($p)][..]),*], &nulls, detail, || {
                $(let $p = $p.rd(stringify!($p))?;)*
                $body
                Ok(())
            })
        }
    };
}

export!("The product `a * b` of two linear units.", rm_unitsglue_product, rm_unitsglue_product_f32,
    (a: [unit], b: [unit], out: [unit_out]), { put(out, W::write(&algebra::product(&a, &b)?)?) });
export!("The quotient `a / b` of two linear units.", rm_unitsglue_quotient, rm_unitsglue_quotient_f32,
    (a: [unit], b: [unit], out: [unit_out]), { put(out, W::write(&algebra::quotient(&a, &b)?)?) });
export!("The power `u ^ k` of a linear unit.", rm_unitsglue_power, rm_unitsglue_power_f32,
    (u: [unit], k: [i32], out: [unit_out]), { put(out, W::write(&algebra::power(&u, k)?)?) });
export!("The root of order `n` of a linear unit.", rm_unitsglue_root, rm_unitsglue_root_f32,
    (u: [unit], n: [i32], out: [unit_out]), { put(out, W::write(&algebra::root(&u, n)?)?) });
export!("The value of the factor of a unit.", rm_unitsglue_factor_value, rm_unitsglue_factor_value_f32,
    (u: [unit], out: [val_out]), { put(out, factor_value::<V>(&u)?) });
export!("The conversion map from one unit to another.", rm_unitsglue_conversion, rm_unitsglue_conversion_f32,
    (from: [unit], to: [unit], out: [*mut RmUnitsglueConversion]), { put(out, g::conversion(&from, &to)?.into()) });
export!("Converts `value` from one unit to another.", rm_unitsglue_convert, rm_unitsglue_convert_f32,
    (value: [val], from: [unit], to: [unit], out: [val_out]), { put(out, g::convert(value, &from, &to)?) });
export!("Converts an exact fraction from one unit to another.", rm_unitsglue_convert_exact, rm_unitsglue_convert_exact_f32,
    (value: [*const RmUnitsglueRational], from: [unit], to: [unit], out: [*mut RmUnitsglueRational]),
    { put(out, g::convert_exact(value, &from, &to)?.into()) });
export!("The base form of 7 exponents, written into `buf`; `out` is the byte count.", rm_unitsglue_format_base, rm_unitsglue_format_base_f32,
    (d: [*const [i32; 7]], buf: [*mut u8], buf_len: [usize], out: [*mut usize]),
    { put(out, g::format_base(d, bytes(buf, buf_len))?.len()) });
export!("The symbol of a unit of the table.", rm_unitsglue_symbol_of, rm_unitsglue_symbol_of_f32,
    (u: [unit], out: [*mut RmUnitsglueText]), { put(out, g::symbol_of(&u)?.into()) });
export!("The unit of a symbol, with or without a prefix.", rm_unitsglue_find_unit, rm_unitsglue_find_unit_f32,
    (symbol: [*const u8], symbol_len: [usize], out: [unit_out]), { put(out, W::write(&g::find_unit(txt(symbol, symbol_len)?)?)?) });
export!("The prefix of a symbol.", rm_unitsglue_find_prefix, rm_unitsglue_find_prefix_f32,
    (symbol: [*const u8], symbol_len: [usize], out: [*mut RmUnitsgluePrefix]), { put(out, g::find_prefix(txt(symbol, symbol_len)?)?.into()) });
export!("The unit of a unit expression.", rm_unitsglue_parse_unit, rm_unitsglue_parse_unit_f32,
    (text: [*const u8], text_len: [usize], out: [unit_out]), { put(out, W::write(&g::parse_unit(txt(text, text_len)?)?)?) });
export!("Converts `value` between two unit expressions.", rm_unitsglue_convert_text, rm_unitsglue_convert_text_f32,
    (value: [val], from: [*const u8], from_len: [usize], to: [*const u8], to_len: [usize], out: [val_out]),
    { put(out, g::convert_text(value, txt(from, from_len)?, txt(to, to_len)?)?) });
export!("Converts a table of values, each with its own unit text, to one unit `to`; `row_status[i]` is 0 or the error kind of row i, and `out[i]` is NaN for a bad row.",
rm_unitsglue_convert_table, rm_unitsglue_convert_table_f32,
(values: [vals], rows: [usize], from_units: [*const *const u8], from_lens: [*const usize],
 to: [*const u8], to_len: [usize], out: [vals_out], row_status: [*mut i32],
 summary: [*mut RmUnitsglueTableSummary]),
{
    let target = g::parse_unit(txt(to, to_len)?)?;
    let mut sum = RmUnitsglueTableSummary {
        converted: 0, failed: 0, first_failed: 0, has_first_failed: 0,
        dimension: target.dimension().exponents,
    };
    // SAFETY: `run` checked that the pointer is not null; the caller passes `rows` entries.
    let vs = unsafe { core::slice::from_raw_parts(values, rows) };
    // SAFETY: `run` checked that the pointer is not null; the caller passes `rows` entries.
    let us = unsafe { core::slice::from_raw_parts(from_units, rows) };
    // SAFETY: `run` checked that the pointer is not null; the caller passes `rows` entries.
    let ls = unsafe { core::slice::from_raw_parts(from_lens, rows) };
    // SAFETY: `run` checked that the pointer is not null; the caller passes `rows` entries.
    let os = unsafe { core::slice::from_raw_parts_mut(out, rows) };
    // SAFETY: `run` checked that the pointer is not null; the caller passes `rows` entries.
    let ss = unsafe { core::slice::from_raw_parts_mut(row_status, rows) };
    for (i, ((v, u), l)) in vs.iter().zip(us).zip(ls).enumerate() {
        if u.is_null() {
            return Err(Error::InvalidInput { name: "from_units", reason: NULL_TEXT });
        }
        let text = txt(*u, *l)?;
        let (mut o, mut e) = ([V::NAN], [None]);
        let r = g::whole_task::convert_table(&[*v], &[text], txt(to, to_len)?, &mut o, &mut e)?;
        if let (Some(po), Some(ps)) = (os.get_mut(i), ss.get_mut(i)) {
            *po = o.first().copied().unwrap_or(V::NAN);
            *ps = e.first().copied().flatten().map_or(0, |x| error_code(&x, &[]));
        }
        sum.converted += r.converted;
        sum.failed += r.failed;
        if r.failed > 0 && sum.has_first_failed == 0 {
            sum.first_failed = i;
            sum.has_first_failed = 1;
        }
    }
    put(summary, sum);
});
export!("Copies the argument rows of a function into `buf`; `count` is the row count; `buf_cap` must hold them all.",
rm_unitsglue_arguments, rm_unitsglue_arguments_f32,
(krate: [*const u8], krate_len: [usize], function: [*const u8], function_len: [usize],
 variant: [*const u8], variant_len: [usize], buf: [arg_out], buf_cap: [usize], count: [*mut usize]),
{
    let rows = g::arguments(txt(krate, krate_len)?, txt(function, function_len)?, txt(variant, variant_len)?)?;
    if rows.len() > buf_cap {
        return Err(Error::InvalidInput { name: "buf_cap", reason: "is too small for the rows" });
    }
    for r in rows {
        RmUnitsglueArgumentOf::<V>::of(r)?;
    }
    for (i, r) in rows.iter().enumerate() {
        // SAFETY: `i < buf_cap` and the caller's buffer holds `buf_cap` rows.
        let slot = unsafe { buf.add(i) };
        put(slot, RmUnitsglueArgumentOf::<V>::of(r)?);
    }
    put(count, rows.len());
});
export!("One argument row of a function.", rm_unitsglue_find_argument, rm_unitsglue_find_argument_f32,
(krate: [*const u8], krate_len: [usize], function: [*const u8], function_len: [usize],
 variant: [*const u8], variant_len: [usize], name: [*const u8], name_len: [usize], out: [arg_out]),
{
    let r = g::find_argument(txt(krate, krate_len)?, txt(function, function_len)?, txt(variant, variant_len)?, txt(name, name_len)?)?;
    put(out, RmUnitsglueArgumentOf::<V>::of(r)?);
});
export!("The conversion map from a unit to the unit of an argument row.", rm_unitsglue_check_argument, rm_unitsglue_check_argument_f32,
(argument: [arg], unit: [unit], out: [*mut RmUnitsglueConversion]),
{
    let row = Argument { krate: "", function: "", variant: "", role: Role::Input, name: "", stated: "", expression: "", unit: argument };
    put(out, g::check_argument(&row, &unit)?.into());
});

/// The kind of a code (`code & 255`).
#[unsafe(no_mangle)]
pub extern "C" fn rm_unitsglue_error_kind(code: i32) -> i32 {
    code & 255
}

/// The name of the kind of a code, as a static C text.
#[unsafe(no_mangle)]
pub extern "C" fn rm_unitsglue_error_kind_name(code: i32) -> *const c_char {
    #[rustfmt::skip]
    const NAMES: [&CStr; 10] = [
        c"ok", c"invalid_input", c"syntax", c"unknown_unit", c"prefix_not_allowed",
        c"affine_in_compound", c"dimension_mismatch", c"no_value", c"null_pointer", c"panic",
    ];
    let i = usize::try_from(code & 255).unwrap_or(usize::MAX);
    NAMES.get(i).copied().unwrap_or(c"unknown").as_ptr()
}

/// Runs a function of the bulk table on many rows. Returns 0 when the call ran (a bad row has NaN results and a status that is not 0 in `row_status`), -1 for an unknown function id, -2 for a wrong number of input columns, -3 for a wrong number of output columns, -4 for a column of a wrong length, -5 for a null pointer; after a negative return nothing is written. `inputs` holds one pointer for each input of the function, `input_lens` the length of each (the number of rows, or 1 to use the one value for every row); `outputs` holds one pointer for each result, each valid for `rows` values; `row_status` is valid for `rows` values. A bulk call has no formula of its own; each row uses the plain function of the table, and the sources of that function are listed in the `# References` of its Rust doc: `convert` (spec/convert.yaml), `convert_u` (spec/uncertain.yaml), `factor_value` (spec/algebra.yaml).
/// # Safety
/// Each pointer is null or valid as stated above.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_unitsglue_call_batch(
    function: u32,
    rows: usize,
    inputs: *mut *const f64,
    input_lens: *const usize,
    outputs: *mut *mut f64,
    row_status: *mut i32,
) -> i32 {
    const NULL: i32 = -5;
    let Some(entry) = g::bulk::BULK_FUNCTIONS.iter().find(|f| f.id == function) else {
        return -1;
    };
    let (n_in, n_out) = (entry.inputs.len(), entry.outputs.len());
    if inputs.is_null()
        || input_lens.is_null()
        || outputs.is_null()
        || (rows > 0 && row_status.is_null())
    {
        return NULL;
    }
    let mut ins: [&[f64]; g::bulk::MAX_INPUTS] = [&[]; g::bulk::MAX_INPUTS];
    for (i, slot) in ins.iter_mut().enumerate().take(n_in) {
        // SAFETY: `inputs` is not null and holds one pointer for each input of the function.
        let ptr = unsafe { inputs.wrapping_add(i).read() };
        // SAFETY: `input_lens` is not null and holds one length for each input of the function.
        let len = unsafe { input_lens.wrapping_add(i).read() };
        if len > 0 {
            if ptr.is_null() {
                return NULL;
            }
            // SAFETY: the pointer is not null and the caller passes `len` readable values.
            *slot = unsafe { core::slice::from_raw_parts(ptr, len) };
        }
    }
    let mut outs: [&mut [f64]; g::bulk::MAX_OUTPUTS] = [&mut [], &mut []];
    for (i, slot) in outs.iter_mut().enumerate().take(n_out) {
        // SAFETY: `outputs` is not null and holds one pointer for each result of the function.
        let ptr = unsafe { outputs.wrapping_add(i).read() };
        if rows > 0 {
            if ptr.is_null() {
                return NULL;
            }
            // SAFETY: the pointer is not null and the caller passes `rows` writable values.
            *slot = unsafe { core::slice::from_raw_parts_mut(ptr, rows) };
        }
    }
    let status: &mut [i32] = if rows > 0 {
        // SAFETY: `row_status` is not null and the caller passes `rows` writable values.
        unsafe { core::slice::from_raw_parts_mut(row_status, rows) }
    } else {
        &mut []
    };
    let (Some(ins), Some(outs)) = (ins.get(..n_in), outs.get_mut(..n_out)) else {
        return -2;
    };
    match g::bulk::call_batch(function, ins, outs, status) {
        Ok(()) => 0,
        Err(g::bulk::CallError::UnknownFunction) => -1,
        Err(g::bulk::CallError::InputCount) => -2,
        Err(g::bulk::CallError::OutputCount) => -3,
        Err(_) => -4,
    }
}

/// Finds the id of a bulk function from its name (UTF-8 bytes and a length). Returns the id, or -1 when the name is not in the table or the text is null or not UTF-8. The ids are the ones that `rm_unitsglue_call_batch` takes. A bulk call has no formula of its own; the sources of each plain function are listed in the `# References` of its Rust doc.
/// # Safety
/// `name` is null or valid for `len` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_unitsglue_bulk_find(name: *const u8, len: usize) -> i32 {
    if name.is_null() {
        return -1;
    }
    let Ok(text) = txt(name, len) else { return -1 };
    g::bulk::BULK_FUNCTIONS
        .iter()
        .find(|f| f.name == text)
        .and_then(|f| i32::try_from(f.id).ok())
        .unwrap_or(-1)
}

/// Gives the shape of a bulk function: the number of inputs plus 256 times the number of results, or -1 when the id is not in the table. The ids are the ones that `rm_unitsglue_call_batch` takes. A bulk call has no formula of its own; the sources of each plain function are listed in the `# References` of its Rust doc.
#[unsafe(no_mangle)]
pub extern "C" fn rm_unitsglue_bulk_shape(function: u32) -> i32 {
    g::bulk::BULK_FUNCTIONS
        .iter()
        .find(|f| f.id == function)
        .and_then(|f| i32::try_from(f.inputs.len() + 256 * f.outputs.len()).ok())
        .unwrap_or(-1)
}

pub mod uncertain;

/// The most limits for one result column in a statistics structure.
pub const RM_UNITSGLUE_STATS_MAX_LIMITS: usize = 16;
/// The most histogram bins for one result column in a statistics structure.
pub const RM_UNITSGLUE_STATS_MAX_BINS: usize = 512;

const MAX_LIMITS: usize = RM_UNITSGLUE_STATS_MAX_LIMITS;
const MAX_BINS: usize = RM_UNITSGLUE_STATS_MAX_BINS;
const MAX_STATS_SIZE: usize = 4096;
const BAD_SIZE: i32 = -6;
const BAD_PART: i32 = -7;

const _: () = assert!(
    size_of::<g::bulk::RunningSummary>() == size_of::<RmUnitsglueSummary>()
        && align_of::<g::bulk::RunningSummary>() <= align_of::<RmUnitsglueSummary>()
);

/// A running summary of results, as caller-owned opaque storage.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmUnitsglueSummary {
    /// Opaque state: make it with `rm_unitsglue_summary_init` and read it with the summary functions.
    #[cfg(target_pointer_width = "64")]
    pub state: [u64; 10],
    /// Opaque state: make it with `rm_unitsglue_summary_init` and read it with the summary functions.
    #[cfg(target_pointer_width = "32")]
    pub state: [u64; 7],
}

/// The counts on each side of one limit. A caller sets limit and starts both counts at 0.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmUnitsglueLimit {
    /// The limit.
    pub limit: f64,
    /// The rows with a result below the limit.
    pub below: u64,
    /// The rows with a result at the limit or above it.
    pub at_or_above: u64,
}

/// The statistics of one result column. The first field is the size of this struct as the caller built it, so that the struct can grow; a part that is null or zero is not wanted.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmUnitsglueStats {
    /// The size in bytes of this struct as the caller built it (at least the size of version 1, at most 4096, a multiple of 8).
    pub size: usize,
    /// The summary of all rows, or null.
    pub summary: *mut RmUnitsglueSummary,
    /// The limits (`limit_count` entries, at most 16), or null.
    pub limits: *mut RmUnitsglueLimit,
    /// The number of limits.
    pub limit_count: usize,
    /// The bin counts of the histogram (`hist_bins` entries, at most 512), or null.
    pub hist_counts: *mut u64,
    /// The number of histogram bins.
    pub hist_bins: usize,
    /// The lower edge of the histogram.
    pub hist_low: f64,
    /// The upper edge of the histogram.
    pub hist_high: f64,
    /// The rows below the lower edge.
    pub hist_below: u64,
    /// The rows at the upper edge or above it.
    pub hist_above: u64,
    /// The group number of each row of the whole file (`group_id_count` entries), or null.
    pub group_ids: *const u32,
    /// The number of group numbers.
    pub group_id_count: usize,
    /// One summary for each group (`group_count` entries), or null.
    pub groups: *mut RmUnitsglueSummary,
    /// The number of groups.
    pub group_count: usize,
}

/// The address of a `u64` field of a statistics struct, from its offset.
fn field(raw: *mut RmUnitsglueStats, offset: usize) -> *mut u64 {
    raw.wrapping_byte_add(offset).cast::<u64>()
}

/// One prepared column: the Rust statistics parts made from the C struct, and the copies to write back.
struct Col<'a> {
    raw: *mut RmUnitsglueStats,
    s: RmUnitsglueStats,
    summary: Option<&'a mut g::bulk::RunningSummary>,
    lims: [g::bulk::LimitCount; MAX_LIMITS],
    nlim: usize,
    saved: [u64; MAX_BINS],
    nbins: usize,
    hist: Option<g::bulk::Histogram<'a>>,
    gids: &'a [u32],
    gsums: Option<&'a mut [g::bulk::RunningSummary]>,
}

impl<'a> Col<'a> {
    /// Checks the size field, then copies the struct. `Ok(None)` for a null pointer.
    ///
    /// # Safety
    /// The pointer is null or valid for the size in its first field (at least a `usize`).
    unsafe fn read(raw: *mut RmUnitsglueStats) -> Result<Option<RmUnitsglueStats>, i32> {
        if raw.is_null() {
            return Ok(None);
        }
        // SAFETY: the pointer is not null and starts with the size field.
        let size = unsafe { raw.cast::<usize>().read() };
        if size < size_of::<RmUnitsglueStats>() || size > MAX_STATS_SIZE || size % 8 != 0 {
            return Err(BAD_SIZE);
        }
        // SAFETY: the caller gave at least the size of version 1, which is `size_of` of this struct.
        Ok(Some(unsafe { raw.read() }))
    }

    /// Makes the Rust parts of one column. The bin counts are saved, then zeroed by the histogram.
    ///
    /// # Safety
    /// Each pointer of `s` is null or valid as its count says, and a summary was made by `rm_unitsglue_summary_init`.
    unsafe fn prepare(
        raw: *mut RmUnitsglueStats,
        s: RmUnitsglueStats,
        with_hist: bool,
    ) -> Result<Self, i32> {
        let mut col = Col {
            raw,
            s,
            summary: None,
            lims: [g::bulk::LimitCount::new(0.0); MAX_LIMITS],
            nlim: 0,
            saved: [0; MAX_BINS],
            nbins: 0,
            hist: None,
            gids: &[],
            gsums: None,
        };
        if !s.summary.is_null() {
            // SAFETY: made by `rm_unitsglue_summary_init`, the same layout as the Rust summary.
            col.summary = Some(unsafe { &mut *s.summary.cast::<g::bulk::RunningSummary>() });
        }
        if s.limit_count > MAX_LIMITS || (s.limit_count > 0 && s.limits.is_null()) {
            return Err(BAD_PART);
        }
        for (i, slot) in col.lims.iter_mut().enumerate().take(s.limit_count) {
            // SAFETY: `limits` is not null and holds `limit_count` entries.
            let l = unsafe { s.limits.wrapping_add(i).read() };
            *slot = g::bulk::LimitCount {
                limit: l.limit,
                below: l.below,
                at_or_above: l.at_or_above,
            };
        }
        col.nlim = s.limit_count;
        if !s.hist_counts.is_null() && with_hist {
            if s.hist_bins == 0 || s.hist_bins > MAX_BINS {
                return Err(BAD_PART);
            }
            // SAFETY: `hist_counts` is not null and holds `hist_bins` values.
            let counts = unsafe { core::slice::from_raw_parts_mut(s.hist_counts, s.hist_bins) };
            for (to, from) in col.saved.iter_mut().zip(counts.iter()) {
                *to = *from;
            }
            col.nbins = s.hist_bins;
            let h = g::bulk::Histogram::new(s.hist_low, s.hist_high, counts);
            col.hist = Some(h.map_err(|_| BAD_PART)?);
        }
        if s.group_count > 0 {
            if s.groups.is_null() || (s.group_id_count > 0 && s.group_ids.is_null()) {
                return Err(BAD_PART);
            }
            if s.group_id_count > 0 {
                // SAFETY: `group_ids` is not null and holds `group_id_count` values.
                col.gids = unsafe { core::slice::from_raw_parts(s.group_ids, s.group_id_count) };
            }
            // SAFETY: `groups` is not null and holds `group_count` summaries made by init.
            let sums = unsafe {
                core::slice::from_raw_parts_mut(
                    s.groups.cast::<g::bulk::RunningSummary>(),
                    s.group_count,
                )
            };
            col.gsums = Some(sums);
        }
        Ok(col)
    }

    fn parts(&mut self) -> g::bulk::BulkStatistics<'_, 'a> {
        g::bulk::BulkStatistics {
            summary: self.summary.as_deref_mut(),
            limits: self.lims.get_mut(..self.nlim).unwrap_or(&mut []),
            histogram: self.hist.as_mut(),
            groups: self.gsums.as_deref_mut().map(|summaries| g::bulk::Groups {
                ids: self.gids,
                summaries,
            }),
        }
    }

    /// Ends the column: on success the counts continue in the caller's struct; on failure the saved bin counts return.
    ///
    /// # Safety
    /// The pointers are the ones that `prepare` used.
    unsafe fn close(&mut self, ok: bool) {
        let (below, above) = self.hist.take().map_or((0, 0), |h| (h.below(), h.above()));
        if self.nbins > 0 {
            // SAFETY: the histogram is dropped; the pointer holds `nbins` values.
            let counts = unsafe { core::slice::from_raw_parts_mut(self.s.hist_counts, self.nbins) };
            for (c, old) in counts.iter_mut().zip(self.saved.iter()) {
                *c = if ok { c.wrapping_add(*old) } else { *old };
            }
        }
        if !ok {
            return;
        }
        if self.nbins > 0 {
            // SAFETY: the struct is writable for the size that was checked.
            unsafe {
                field(self.raw, offset_of!(RmUnitsglueStats, hist_below))
                    .write(self.s.hist_below.wrapping_add(below));
            };
            // SAFETY: the struct is writable for the size that was checked.
            unsafe {
                field(self.raw, offset_of!(RmUnitsglueStats, hist_above))
                    .write(self.s.hist_above.wrapping_add(above));
            };
        }
        for (i, l) in self.lims.iter().enumerate().take(self.nlim) {
            let out = RmUnitsglueLimit {
                limit: l.limit,
                below: l.below,
                at_or_above: l.at_or_above,
            };
            // SAFETY: `limits` holds `limit_count` writable entries.
            unsafe {
                self.s.limits.wrapping_add(i).write(out);
            };
        }
    }
}

/// Makes an empty summary in a caller-owned block. Returns 0, or -5 for a null pointer.
/// # Safety
/// The pointer is null or valid for writing one summary.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_unitsglue_summary_init(summary: *mut RmUnitsglueSummary) -> i32 {
    if summary.is_null() {
        return -5;
    }
    // SAFETY: the pointer is not null and the caller owns a block of the size of the Rust summary.
    unsafe {
        summary
            .cast::<g::bulk::RunningSummary>()
            .write(g::bulk::RunningSummary::new());
    };
    0
}

/// # Safety
/// The pointer is null or a summary made by init.
unsafe fn summary_ref<'a>(p: *const RmUnitsglueSummary) -> Option<&'a g::bulk::RunningSummary> {
    // SAFETY: the pointer is null or valid and initialised, as the caller states.
    unsafe { p.cast::<g::bulk::RunningSummary>().as_ref() }
}

/// Merges the summary `other` into `into` (for example the parts of four threads). The statistics describe the results of the formula, not the uncertainty of the inputs. Returns 0, or -5 for a null pointer.
/// # Safety
/// Each pointer is null or a summary made by init.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_unitsglue_summary_merge(
    into: *mut RmUnitsglueSummary,
    other: *const RmUnitsglueSummary,
) -> i32 {
    // SAFETY: the pointer is null or a summary made by init.
    let (Some(b), false) = (unsafe { summary_ref(other) }, into.is_null()) else {
        return -5;
    };
    let b = *b;
    // SAFETY: not null and made by init.
    unsafe { (*into.cast::<g::bulk::RunningSummary>()).merge(&b) };
    0
}

/// Gives the number of good rows of a summary (0 for a null pointer). A failed row is not in this count.
/// # Safety
/// The pointer is null or a summary made by init.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_unitsglue_summary_count(summary: *const RmUnitsglueSummary) -> u64 {
    // SAFETY: the pointer is null or a summary made by init.
    unsafe { summary_ref(summary) }.map_or(0, g::bulk::RunningSummary::count)
}

/// Gives the number of failed rows of a summary (0 for a null pointer). A failed row is counted and left out of the mean, the limits and the histogram.
/// # Safety
/// The pointer is null or a summary made by init.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_unitsglue_summary_failed(summary: *const RmUnitsglueSummary) -> u64 {
    // SAFETY: the pointer is null or a summary made by init.
    unsafe { summary_ref(summary) }.map_or(0, g::bulk::RunningSummary::failed)
}

/// Writes the mean of the good rows to `out`. Returns 0, -7 when there is no good row, or -5 for a null pointer.
/// # Safety
/// `summary` is null or made by init; `out` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_unitsglue_summary_mean(
    summary: *const RmUnitsglueSummary,
    out: *mut f64,
) -> i32 {
    // SAFETY: the pointer is null or a summary made by init.
    let Some(s) = (unsafe { summary_ref(summary) }) else {
        return -5;
    };
    if out.is_null() {
        return -5;
    }
    let Some(v) = s.mean() else { return BAD_PART };
    // SAFETY: `out` is not null and writable.
    unsafe {
        out.write(v);
    };
    0
}

/// Writes the sample standard deviation of the good rows to `out`. Returns 0, -7 when there are fewer than two good rows, or -5 for a null pointer.
/// # Safety
/// `summary` is null or made by init; `out` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_unitsglue_summary_std_dev(
    summary: *const RmUnitsglueSummary,
    out: *mut f64,
) -> i32 {
    // SAFETY: the pointer is null or a summary made by init.
    let Some(s) = (unsafe { summary_ref(summary) }) else {
        return -5;
    };
    if out.is_null() {
        return -5;
    }
    let Some(v) = s.std_dev() else {
        return BAD_PART;
    };
    // SAFETY: `out` is not null and writable.
    unsafe {
        out.write(v);
    };
    0
}

/// Writes the smallest result and its row number in the whole file. Returns 0, -7 when there is no good row, or -5 for a null pointer.
/// # Safety
/// `summary` is null or made by init; `row` and `value` are null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_unitsglue_summary_min(
    summary: *const RmUnitsglueSummary,
    row: *mut u64,
    value: *mut f64,
) -> i32 {
    // SAFETY: the pointer is null or a summary made by init.
    let Some(s) = (unsafe { summary_ref(summary) }) else {
        return -5;
    };
    if row.is_null() || value.is_null() {
        return -5;
    }
    let Some((r, v)) = s.min() else {
        return BAD_PART;
    };
    // SAFETY: `row` is not null and writable.
    unsafe {
        row.write(r);
    };
    // SAFETY: `value` is not null and writable.
    unsafe {
        value.write(v);
    };
    0
}

/// Writes the largest result and its row number in the whole file. Returns 0, -7 when there is no good row, or -5 for a null pointer.
/// # Safety
/// `summary` is null or made by init; `row` and `value` are null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_unitsglue_summary_max(
    summary: *const RmUnitsglueSummary,
    row: *mut u64,
    value: *mut f64,
) -> i32 {
    // SAFETY: the pointer is null or a summary made by init.
    let Some(s) = (unsafe { summary_ref(summary) }) else {
        return -5;
    };
    if row.is_null() || value.is_null() {
        return -5;
    }
    let Some((r, v)) = s.max() else {
        return BAD_PART;
    };
    // SAFETY: `row` is not null and writable.
    unsafe {
        row.write(r);
    };
    // SAFETY: `value` is not null and writable.
    unsafe {
        value.write(v);
    };
    0
}

/// The numbers of one statistics call.
struct Call {
    function: u32,
    rows: usize,
    first_row: u64,
}

/// Runs the Rust call over the prepared columns and gives the C code.
fn run_parts(
    call: &Call,
    ins: Option<&[&[f64]]>,
    outs: Option<&mut [&mut [f64]]>,
    each: Option<&mut [i32]>,
    cols: &mut [Option<Col<'_>>],
) -> i32 {
    let mut parts: [Option<g::bulk::BulkStatistics<'_, '_>>; g::bulk::MAX_OUTPUTS] = [None, None];
    for (slot, col) in parts.iter_mut().zip(cols.iter_mut()) {
        *slot = col.as_mut().map(Col::parts);
    }
    let n_out = g::bulk::BULK_FUNCTIONS
        .iter()
        .find(|f| f.id == call.function)
        .map_or(0, |f| f.outputs.len());
    let (Some(ins), Some(parts)) = (ins, parts.get_mut(..n_out)) else {
        return -2;
    };
    let run = g::bulk::call_batch_stats(
        call.function,
        ins,
        outs,
        each,
        call.rows,
        call.first_row,
        parts,
    );
    match run {
        Ok(()) => 0,
        Err(g::bulk::StatsCallError::Call(g::bulk::CallError::UnknownFunction)) => -1,
        Err(g::bulk::StatsCallError::Call(g::bulk::CallError::InputCount)) => -2,
        Err(g::bulk::StatsCallError::Call(g::bulk::CallError::OutputCount)) => -3,
        Err(g::bulk::StatsCallError::Call(_)) => -4,
        Err(g::bulk::StatsCallError::Statistics(_)) => BAD_PART,
    }
}

/// Runs a function of the bulk table on many rows and fills statistics of the results in the same pass. The codes -1 to -5 are those of `rm_unitsglue_call_batch`; -6 is a statistics structure whose size field is not valid, and -7 is a statistics part that is wrong (a group number that is not below `group_count`, too few group numbers, a bad histogram, too many limits or bins). After a negative return nothing is written. `first_row` is the number of the first row of this call in the whole file, so a file in chunks has correct row numbers and the same structures continue over the chunks. `outputs` may be null, or hold only null pointers, when only the statistics are wanted; `row_status` may be null. `stats` is null (no statistics: the result bits are those of `rm_unitsglue_call_batch`) or holds one pointer for each result of the function; a null entry means none for that column. The statistics describe the results of the formula, not the uncertainty of the inputs; a failed row is counted and left out of the mean, the limits and the histogram; a percentile from a histogram is a range between two bin edges. Sources: Welford (1962), doi:10.1080/00401706.1962.10490022, and Chan, Golub and `LeVeque` (1983), doi:10.1080/00031305.1983.10483115 (locator missing, read none); the code is in the `# References` of the Rust `call_batch_stats`.
/// # Safety
/// Each pointer is null or valid as stated above.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_unitsglue_call_batch_stats(
    function: u32,
    rows: usize,
    first_row: u64,
    inputs: *mut *const f64,
    input_lens: *const usize,
    outputs: *mut *mut f64,
    row_status: *mut i32,
    stats: *mut *mut RmUnitsglueStats,
) -> i32 {
    let Some(entry) = g::bulk::BULK_FUNCTIONS.iter().find(|f| f.id == function) else {
        return -1;
    };
    let (n_in, n_out) = (entry.inputs.len(), entry.outputs.len());
    if inputs.is_null() || input_lens.is_null() {
        return -5;
    }
    let mut ins: [&[f64]; g::bulk::MAX_INPUTS] = [&[]; g::bulk::MAX_INPUTS];
    for (i, slot) in ins.iter_mut().enumerate().take(n_in) {
        // SAFETY: `inputs` is not null and holds one pointer for each input of the function.
        let ptr = unsafe { inputs.wrapping_add(i).read() };
        // SAFETY: `input_lens` is not null and holds one length for each input of the function.
        let len = unsafe { input_lens.wrapping_add(i).read() };
        if len > 0 {
            if ptr.is_null() {
                return -5;
            }
            // SAFETY: the pointer is not null and the caller passes `len` readable values.
            *slot = unsafe { core::slice::from_raw_parts(ptr, len) };
        }
    }
    let mut outs: [&mut [f64]; g::bulk::MAX_OUTPUTS] = [&mut [], &mut []];
    let mut absent = 0;
    for (i, slot) in outs.iter_mut().enumerate().take(n_out) {
        let ptr = if outputs.is_null() {
            core::ptr::null_mut()
        } else {
            // SAFETY: `outputs` is not null and holds one pointer for each result of the function.
            unsafe { outputs.wrapping_add(i).read() }
        };
        if ptr.is_null() {
            absent += 1;
        } else if rows > 0 {
            // SAFETY: the pointer is not null and the caller passes `rows` writable values.
            *slot = unsafe { core::slice::from_raw_parts_mut(ptr, rows) };
        }
    }
    if absent != 0 && absent != n_out {
        return -5;
    }
    let each: Option<&mut [i32]> = if row_status.is_null() {
        None
    } else if rows > 0 {
        // SAFETY: `row_status` is not null and the caller passes `rows` writable values.
        Some(unsafe { core::slice::from_raw_parts_mut(row_status, rows) })
    } else {
        Some(&mut [])
    };
    let mut cols: [Option<Col<'_>>; g::bulk::MAX_OUTPUTS] = [None, None];
    let mut failure = 0;
    for (i, slot) in cols.iter_mut().enumerate().take(n_out) {
        if stats.is_null() {
            break;
        }
        // SAFETY: `stats` is not null and holds one pointer for each result of the function.
        let raw = unsafe { stats.wrapping_add(i).read() };
        // SAFETY: the pointer is null or valid for its size field.
        let made = unsafe { Col::read(raw) }.and_then(|opt| match opt {
            // SAFETY: the pointers of the struct are valid as stated.
            Some(s) => unsafe { Col::prepare(raw, s, true) }.map(Some),
            None => Ok(None),
        });
        match made {
            Ok(col) => *slot = col,
            Err(code) => {
                failure = code;
                break;
            }
        }
    }
    let result = if failure == 0 {
        let outs_opt = (absent == 0).then(|| outs.get_mut(..n_out)).flatten();
        let call = Call {
            function,
            rows,
            first_row,
        };
        run_parts(&call, ins.get(..n_in), outs_opt, each, &mut cols)
    } else {
        failure
    };
    for col in cols.iter_mut().flatten() {
        // SAFETY: the pointers are the ones that `prepare` used.
        unsafe { col.close(result == 0) };
    }
    result
}

/// Merges the statistics structure `other` into `into`, for example the parts of four threads that each had its own first row. Both must have the same parts: the same limits, the same histogram edges and bins, the same number of groups. The counts and the smallest and largest result with their rows agree with one call; the last bits of the mean and the standard deviation can differ. Returns 0, -5 for a null pointer, -6 for a size field that is not valid, or -7 when the parts do not fit.
/// # Safety
/// Each pointer is null or valid as the struct says; `other` is read only.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_unitsglue_stats_merge(
    into: *mut RmUnitsglueStats,
    other: *const RmUnitsglueStats,
) -> i32 {
    if into.is_null() || other.is_null() {
        return -5;
    }
    let other = other.cast_mut();
    // SAFETY: the pointers are not null and valid for their size fields.
    let a = unsafe { Col::read(into) };
    // SAFETY: the pointer is not null and valid for its size field.
    let b = unsafe { Col::read(other) };
    let (Ok(Some(a)), Ok(Some(b))) = (a, b) else {
        return BAD_SIZE;
    };
    if a.hist_counts.is_null() != b.hist_counts.is_null()
        || a.hist_bins != b.hist_bins
        || a.hist_low.to_bits() != b.hist_low.to_bits()
        || a.hist_high.to_bits() != b.hist_high.to_bits()
        || a.hist_bins > MAX_BINS
    {
        return BAD_PART;
    }
    // SAFETY: the pointers of the structs are valid as stated; no histogram is made.
    let x = unsafe { Col::prepare(into, a, false) };
    // SAFETY: as above.
    let y = unsafe { Col::prepare(other, b, false) };
    let (Ok(mut x), Ok(mut y)) = (x, y) else {
        return BAD_PART;
    };
    let merged = g::bulk::merge_statistics(&mut x.parts(), &y.parts());
    if merged.is_err() {
        return BAD_PART;
    }
    // SAFETY: the pointers are the ones that `prepare` used; no histogram was made.
    unsafe { x.close(true) };
    if !a.hist_counts.is_null() {
        // SAFETY: both hold `hist_bins` values; the structs are valid.
        let ca = unsafe { core::slice::from_raw_parts_mut(a.hist_counts, a.hist_bins) };
        // SAFETY: as above.
        let cb = unsafe { core::slice::from_raw_parts(b.hist_counts, b.hist_bins) };
        for (p, q) in ca.iter_mut().zip(cb.iter()) {
            *p = p.wrapping_add(*q);
        }
        // SAFETY: the struct is writable for the size that was checked.
        unsafe {
            field(into, offset_of!(RmUnitsglueStats, hist_below))
                .write(a.hist_below.wrapping_add(b.hist_below));
        };
        // SAFETY: the struct is writable for the size that was checked.
        unsafe {
            field(into, offset_of!(RmUnitsglueStats, hist_above))
                .write(a.hist_above.wrapping_add(b.hist_above));
        };
    }
    0
}

static VERSION_C: &str = concat!(env!("CARGO_PKG_VERSION"), "\0");

/// The library version as a static C text.
#[unsafe(no_mangle)]
pub extern "C" fn rm_unitsglue_version() -> *const c_char {
    VERSION_C.as_ptr().cast()
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{offset_of, size_of};
    use core::ptr::{null, null_mut};

    #[test]
    fn copied_text_truncates_inside_first_multibyte_character() {
        // Given a capacity cutting the first UTF-8 character, when copied,
        // then no partial character is written and both bytes remain zero.
        assert_eq!(copy_text::<2>("µ"), [0; 2]);
    }

    #[test]
    fn copied_text_respects_exact_capacity_and_utf8_boundaries() {
        // Given capacities at and around a UTF-8 boundary, when text is copied,
        // then the complete prefix fits and the final byte is zero.
        assert_eq!(copy_text::<0>("abc"), []);
        assert_eq!(copy_text::<1>("abc"), [0]);
        assert_eq!(copy_text::<3>("abc"), [97, 98, 0]);
        assert_eq!(copy_text::<4>("abc"), [97, 98, 99, 0]);
        assert_eq!(copy_text::<3>("aµz"), [97, 0, 0]);
        assert_eq!(
            copy_text::<4>("aµz"),
            [
                97,
                c_char::from_ne_bytes([0xc2]),
                c_char::from_ne_bytes([0xb5]),
                0
            ]
        );
        assert_eq!(copy_text::<4>(""), [0; 4]);
    }

    type U<V> = RmUnitsglueUnitOf<V>;
    type D = RmUnitsglueErrorDetail;
    type Call<V> = unsafe extern "C" fn(*const U<V>, *const U<V>, *mut U<V>, *mut D) -> i32;
    const NEWTON: [i32; 7] = [1, 1, -2, 0, 0, 0, 0];
    const METRE: [i32; 7] = [0, 1, 0, 0, 0, 0, 0];

    #[rustfmt::skip]
    fn mk<V: Val>(exponents: [i32; 7], n: i128, d: i128) -> U<V> {
        let i = RmUnitsglueI128::new;
        U { exponents, pi: 0, factor_num: i(n), factor_den: i(d), offset_num: i(0), offset_den: i(1), value: V::default() }
    }
    #[rustfmt::skip]
    fn text(a: &[c_char]) -> String {
        let end = a.iter().position(|c| *c == 0).unwrap_or(a.len());
        a.iter().take(end).map(|c| char::from(c.to_ne_bytes()[0])).collect()
    }

    /// One scenario for both float types; `bits` gives the bits of a value of type `V`.
    #[rustfmt::skip]
    fn check<V: Val + PartialEq + core::fmt::Debug>(f: Call<V>, bits: impl Fn(V) -> u64) {
        // SAFETY: each pointer is null or points to a live value of its type.
        let call =
            |a: *const U<V>, b: *const U<V>, o: *mut U<V>, d: *mut D| unsafe { f(a, b, o, d) };
        let (a, m, one) = (mk::<V>(NEWTON, 1, 1), mk::<V>(METRE, 1, 1), mk::<V>([0; 7], 1, 1));
        let (before, none) = (mk::<V>([0; 7], 5, 7), null_mut::<D>());
        let (mut out, mut d) = (before, ZERO);
        let (pa, pm, po, pd) = (&raw const a, &raw const m, &raw mut out, &raw mut d);
        assert_eq!(call(pa, pm, po, pd), 0);
        assert_eq!(d, ZERO);
        assert_eq!(out.exponents, [1, 2, -2, 0, 0, 0, 0]);
        assert_eq!((out.factor_num.get(), out.factor_den.get()), (1, 1));
        let core = algebra::product(&U::read(pa, "a").unwrap(), &U::read(pm, "b").unwrap()).unwrap();
        assert_eq!(bits(out.value), bits(V::of(&core).unwrap()));
        assert_eq!(core.value(), 1.0);
        let km = mk::<V>(METRE, 1000, 1);
        assert_eq!(call(&raw const km, &raw const km, po, none), 0);
        assert_eq!(out.factor_num.get(), 1_000_000);
        let big = mk::<V>([0; 7], 10_i128.pow(30), 1);
        assert_eq!(call(&raw const big, &raw const one, po, none), 0);
        assert_eq!(out.factor_num.get(), 10_i128.pow(30));

        out = before;
        let mut hot = m;
        hot.offset_num = RmUnitsglueI128::new(27315);
        assert_eq!(call(&raw const hot, pm, po, pd), 257);
        assert_eq!((d.code, text(&d.field), text(&d.reason)), (257, "a".into(), AFFINE.into()));
        assert_eq!(out, before);
        assert_eq!(call(pa, null(), po, pd), 520);
        assert_eq!((text(&d.field), text(&d.reason)), ("b".into(), NULL_TEXT.into()));
        assert_eq!(call(pa, pa, null_mut(), pd), 776);
        assert_eq!(text(&d.field), "out");
        assert_eq!(call(pa, pa, null_mut(), none), 776);
        assert_eq!(out, before);
    }

    #[test]
    fn product_f64() {
        check::<f64>(rm_unitsglue_product, f64::to_bits);
    }

    #[test]
    fn product_f32() {
        check::<f32>(rm_unitsglue_product_f32, |v| u64::from(v.to_bits()));
    }

    type T = RmUnitsglueText;
    type A<V> = RmUnitsglueArgumentOf<V>;
    trait Lit: Val {
        fn lit(x: f32) -> Self;
    }
    #[rustfmt::skip]
    impl Lit for f64 { fn lit(x: f32) -> Self { f64::from(x) } }
    #[rustfmt::skip]
    impl Lit for f32 { fn lit(x: f32) -> Self { x } }

    #[rustfmt::skip]
    fn cu(s: &str) -> Unit { g::find_unit(s).unwrap() }
    #[rustfmt::skip]
    fn uw<V: Val>(s: &str) -> U<V> { U::write(&cu(s)).unwrap() }
    #[rustfmt::skip]
    fn syn() -> &'static str {
        let Err(Error::Syntax { reason, .. }) = g::parse_unit("m/") else { panic!("syntax error expected") };
        reason
    }
    #[rustfmt::skip]
    fn row() -> &'static Argument { g::ARGUMENTS.iter().find(|a| !a.unit.is_affine()).unwrap() }

    macro_rules! call {
        ($f:ident($($a:expr),*)) => {
            // SAFETY: each pointer is null or points to a live value of its type.
            |o, d| unsafe { $f($($a,)* o, d) }
        };
    }
    macro_rules! twin {
        ($t:ident, $f:ident, $n64:ident, $n32:ident, $body:block) => {
            #[test]
            fn $t() {
                {
                    type V = f64;
                    let _ = core::marker::PhantomData::<V>;
                    let $f = $n64;
                    $body
                }
                {
                    type V = f32;
                    let _ = core::marker::PhantomData::<V>;
                    let $f = $n32;
                    $body
                }
            }
        };
    }

    /// The error, null `out` and null `detail` cases; `pos` is the position of `out`.
    #[rustfmt::skip]
    fn probe<O: Copy + PartialEq + core::fmt::Debug>(
        ok: impl Fn(*mut O, *mut D) -> i32,
        bad: impl Fn(*mut O, *mut D) -> i32,
        (init, exp): (O, O),
        pos: usize,
        want: (i32, &str, &str),
    ) {
        let (mut o, mut d) = (init, ZERO);
        assert_eq!(ok(&raw mut o, null_mut()), 0);
        assert_eq!(std::format!("{o:?}"), std::format!("{exp:?}"));
        o = init;
        assert_eq!(bad(&raw mut o, &raw mut d), want.0);
        assert_eq!((d.code, text(&d.field), text(&d.reason)), (want.0, want.1.into(), want.2.into()));
        assert_eq!(o, init);
        assert_eq!(bad(&raw mut o, null_mut()), want.0);
        let null_out = code_at(RM_UNITSGLUE_NULL_POINTER, pos);
        assert_eq!(ok(null_mut(), &raw mut d), null_out);
        assert_eq!(d.code, null_out);
        assert_eq!(ok(null_mut(), null_mut()), null_out);
        assert_eq!(o, init);
    }

    #[rustfmt::skip]
    mod fns {
        use super::*;
        twin!(quotient, f, rm_unitsglue_quotient, rm_unitsglue_quotient_f32, {
            let (m, s, hot, i) = (uw::<V>("m"), uw::<V>("s"), uw::<V>("degC"), mk::<V>([0; 7], 5, 7));
            let exp = U::write(&g::quotient(&cu("m"), &cu("s")).unwrap()).unwrap();
            probe(call!(f(&raw const m, &raw const s)), call!(f(&raw const hot, &raw const s)), (i, exp), 2, (257, "a", AFFINE));
        });
        twin!(power, f, rm_unitsglue_power, rm_unitsglue_power_f32, {
            let (m, hot, i) = (uw::<V>("m"), uw::<V>("degC"), mk::<V>([0; 7], 5, 7));
            let exp = U::write(&g::power(&cu("m"), 3).unwrap()).unwrap();
            probe(call!(f(&raw const m, 3)), call!(f(&raw const hot, 3)), (i, exp), 2, (257, "u", AFFINE));
        });
        twin!(root, f, rm_unitsglue_root, rm_unitsglue_root_f32, {
            let sq0 = g::power(&cu("m"), 2).unwrap();
            let (sq, hot, i) = (U::<V>::write(&sq0).unwrap(), uw::<V>("degC"), mk::<V>([0; 7], 5, 7));
            let exp = U::write(&g::root(&sq0, 2).unwrap()).unwrap();
            probe(call!(f(&raw const sq, 2)), call!(f(&raw const hot, 2)), (i, exp), 2, (257, "u", AFFINE));
        });
        twin!(factor_value, f, rm_unitsglue_factor_value, rm_unitsglue_factor_value_f32, {
            let (km, hot) = (uw::<V>("km"), uw::<V>("degC"));
            let exp = g::factor_value::<V>(&cu("km")).unwrap();
            probe(call!(f(&raw const km)), call!(f(&raw const hot)), (V::default(), exp), 1, (257, "u", AFFINE));
        });
        twin!(conversion, f, rm_unitsglue_conversion, rm_unitsglue_conversion_f32, {
            let (km, m, s) = (uw::<V>("km"), uw::<V>("m"), uw::<V>("s"));
            let i = RmUnitsglueConversion::from(g::conversion(&cu("m"), &cu("m")).unwrap());
            let exp = g::conversion(&cu("km"), &cu("m")).unwrap().into();
            probe(call!(f(&raw const km, &raw const m)), call!(f(&raw const m, &raw const s)), (i, exp), 2, (6, "", ""));
        });
        twin!(convert, f, rm_unitsglue_convert, rm_unitsglue_convert_f32, {
            let (km, m, s, x) = (uw::<V>("km"), uw::<V>("m"), uw::<V>("s"), V::lit(2.5));
            let exp = g::convert(x, &cu("km"), &cu("m")).unwrap();
            probe(call!(f(x, &raw const km, &raw const m)), call!(f(x, &raw const m, &raw const s)), (V::default(), exp), 3, (6, "", ""));
        });
        twin!(convert_exact, f, rm_unitsglue_convert_exact, rm_unitsglue_convert_exact_f32, {
            let (km, m, s) = (uw::<V>("km"), uw::<V>("m"), uw::<V>("s"));
            let (r, i) = (RmUnitsglueRational::from(rational::new(3, 2).unwrap()), RmUnitsglueRational::from(rational::from_int(0).unwrap()));
            let exp = g::convert_exact(rational::new(3, 2).unwrap(), &cu("km"), &cu("m")).unwrap().into();
            probe(call!(f(&raw const r, &raw const km, &raw const m)), call!(f(&raw const r, &raw const m, &raw const s)), (i, exp), 3, (6, "", ""));
        });
        twin!(format_base, f, rm_unitsglue_format_base, rm_unitsglue_format_base_f32, {
            let (d, mut buf, mut want) = (METRE, [0_u8; 16], [0_u8; 16]);
            let pb = buf.as_mut_ptr();
            let [e0, e1, e2, e3, e4, e5, e6] = d;
            let exp = g::format_base(Dimension::new(e0, e1, e2, e3, e4, e5, e6), &mut want).unwrap().len();
            probe(call!(f(&raw const d, pb, 16_usize)), call!(f(&raw const d, pb, 0_usize)), (99, exp), 3, (513, "buf", "is too short for the text"));
            assert_eq!(buf.get(..exp).unwrap(), want.get(..exp).unwrap());
        });
        twin!(symbol_of, f, rm_unitsglue_symbol_of, rm_unitsglue_symbol_of_f32, {
            let (m, km) = (uw::<V>("m"), uw::<V>("km"));
            let exp = g::symbol_of(&cu("m")).unwrap().into();
            probe(call!(f(&raw const m)), call!(f(&raw const km)), (T { ptr: null(), len: 0 }, exp), 1, (257, "u", "no unit of the table is equal"));
        });
        twin!(find_unit, f, rm_unitsglue_find_unit, rm_unitsglue_find_unit_f32, {
            let (t, z) = ("km", "zzz");
            probe(call!(f(t.as_ptr(), t.len())), call!(f(z.as_ptr(), z.len())), (mk::<V>([0; 7], 5, 7), uw::<V>("km")), 2, (3, "", ""));
        });
        twin!(find_prefix, f, rm_unitsglue_find_prefix, rm_unitsglue_find_prefix_f32, {
            let (t, z) = ("k", "zz");
            let i = RmUnitsgluePrefix::from(g::find_prefix("M").unwrap());
            probe(call!(f(t.as_ptr(), t.len())), call!(f(z.as_ptr(), z.len())), (i, g::find_prefix("k").unwrap().into()), 2, (3, "", ""));
        });
        twin!(parse_unit, f, rm_unitsglue_parse_unit, rm_unitsglue_parse_unit_f32, {
            let (t, z) = ("m/s", "m/");
            let exp = U::write(&g::parse_unit("m/s").unwrap()).unwrap();
            probe(call!(f(t.as_ptr(), t.len())), call!(f(z.as_ptr(), z.len())), (mk::<V>([0; 7], 5, 7), exp), 2, (2, "", syn()));
        });
        twin!(convert_text, f, rm_unitsglue_convert_text, rm_unitsglue_convert_text_f32, {
            let (a, b, bad, x) = ("km", "m", "m/", V::lit(2.5));
            let exp = g::convert_text(x, "km", "m").unwrap();
            probe(call!(f(x, a.as_ptr(), a.len(), b.as_ptr(), b.len())), call!(f(x, bad.as_ptr(), bad.len(), b.as_ptr(), b.len())), (V::default(), exp), 5, (2, "", syn()));
        });
        twin!(arguments, f, rm_unitsglue_arguments, rm_unitsglue_arguments_f32, {
            let r = row();
            let (k, fun, var) = (r.krate, r.function, r.variant);
            let mut buf = [A::<V>::of(r).unwrap(); 64];
            let pb = buf.as_mut_ptr();
            let ok = call!(f(k.as_ptr(), k.len(), fun.as_ptr(), fun.len(), var.as_ptr(), var.len(), pb, 64_usize));
            let rows = g::arguments(k, fun, var).unwrap();
            let z = "zz";
            probe(ok, call!(f(z.as_ptr(), z.len(), fun.as_ptr(), fun.len(), var.as_ptr(), var.len(), pb, 64_usize)), (99, rows.len()), 8, (257, "krate", "not in the signature table"));
            assert!(buf.iter().zip(rows).all(|(got, want)| *got == A::<V>::of(want).unwrap()));
            let mut small = 99_usize;
            assert_eq!(call!(f(k.as_ptr(), k.len(), fun.as_ptr(), fun.len(), var.as_ptr(), var.len(), pb, 0_usize))(&raw mut small, null_mut()), code_at(RM_UNITSGLUE_INVALID_INPUT, 7));
            assert_eq!(small, 99);
        });
        twin!(find_argument, f, rm_unitsglue_find_argument, rm_unitsglue_find_argument_f32, {
            let r = row();
            let (k, fun, var, nm, z) = (r.krate, r.function, r.variant, r.name, "zz");
            let i = A::<V>::of(g::ARGUMENTS.last().unwrap()).unwrap();
            let exp = A::<V>::of(g::find_argument(k, fun, var, nm).unwrap()).unwrap();
            probe(call!(f(k.as_ptr(), k.len(), fun.as_ptr(), fun.len(), var.as_ptr(), var.len(), nm.as_ptr(), nm.len())), call!(f(z.as_ptr(), z.len(), fun.as_ptr(), fun.len(), var.as_ptr(), var.len(), nm.as_ptr(), nm.len())), (i, exp), 8, (257, "krate", "not in the signature table"));
        });
        twin!(check_argument, f, rm_unitsglue_check_argument, rm_unitsglue_check_argument_f32, {
            let r = row();
            let (a, u, hot) = (A::<V>::of(r).unwrap(), U::<V>::write(&r.unit).unwrap(), uw::<V>("degC"));
            let i = RmUnitsglueConversion::from(g::conversion(&cu("m"), &cu("m")).unwrap());
            let exp = g::check_argument(r, &r.unit).unwrap().into();
            probe(call!(f(&raw const a, &raw const u)), call!(f(&raw const a, &raw const hot)), (i, exp), 2, (513, "unit", AFFINE));
        });
    }

    #[test]
    #[rustfmt::skip]
    fn layout_new() {
        macro_rules! lay {
            ($t:ty: $s:expr, [$($o:expr),*], $($f:ident),*) => {
                assert_eq!((size_of::<$t>(), [$(offset_of!($t, $f)),*]), ($s, [$($o),*]))
            };
        }
        let align_up = |value: usize, align: usize| (value + align - 1) / align * align;
        let ptr = size_of::<usize>();
        let text_size = 2 * ptr;
        lay!(T: text_size, [0, ptr], ptr, len);
        let rational_align = align_of::<RmUnitsglueRational>();
        let rational_size = size_of::<RmUnitsglueRational>();
        lay!(RmUnitsglueRational: rational_size, [0, 16], num, den);
        let conversion_zero = align_up(rational_size + size_of::<i32>(), rational_align);
        let conversion_align = rational_align.max(align_of::<i32>());
        let conversion_size = align_up(conversion_zero + rational_size, conversion_align);
        lay!(RmUnitsglueConversion: conversion_size, [0, rational_size, conversion_zero], ratio, pi, zero);
        let prefix_exponent = align_up(2 * text_size, align_of::<i32>());
        let prefix_align = align_of::<RmUnitsglueText>().max(align_of::<i32>());
        let prefix_size = align_up(prefix_exponent + size_of::<i32>(), prefix_align);
        lay!(RmUnitsgluePrefix: prefix_size, [0, text_size, prefix_exponent], symbol, name, exponent);
        let unit_offset = align_up(6 * text_size + size_of::<i32>(), align_of::<RmUnitsglueUnit>());
        let argument_align = align_of::<RmUnitsglueUnit>().max(align_of::<i32>()).max(align_of::<RmUnitsglueText>());
        let argument_size = align_up(unit_offset + size_of::<RmUnitsglueUnit>(), argument_align);
        let argument_offsets = [0, text_size, 2 * text_size, 3 * text_size, 4 * text_size, 5 * text_size, 6 * text_size, unit_offset];
        assert_eq!(
            (size_of::<A<f64>>(), [offset_of!(A<f64>, krate), offset_of!(A<f64>, function), offset_of!(A<f64>, variant), offset_of!(A<f64>, name), offset_of!(A<f64>, stated), offset_of!(A<f64>, expression), offset_of!(A<f64>, role), offset_of!(A<f64>, unit)]),
            (argument_size, argument_offsets)
        );
        assert_eq!(
            (size_of::<A<f32>>(), [offset_of!(A<f32>, krate), offset_of!(A<f32>, function), offset_of!(A<f32>, variant), offset_of!(A<f32>, name), offset_of!(A<f32>, stated), offset_of!(A<f32>, expression), offset_of!(A<f32>, role), offset_of!(A<f32>, unit)]),
            (argument_size, argument_offsets)
        );
    }

    #[test]
    #[rustfmt::skip]
    fn layout() {
        assert_eq!((size_of::<RmUnitsglueI128>(), size_of::<D>()), (16, 208));
        assert_eq!(size_of::<RmUnitsglueUnit>() + size_of::<RmUnitsglueUnitF32>(), 208);
        macro_rules! offs {
            ($t:ty: $($f:ident),*) => { [$(offset_of!($t, $f)),*] };
        }
        assert_eq!(offs!(D: code, set, expected, found, index), [0, 4, 8, 16, 24]);
        assert_eq!(offs!(D: expected_value, found_value, field, reason), [32, 40, 48, 80]);
        let u = [0, 28, 32, 48, 64, 80, 96];
        assert_eq!(offs!(RmUnitsglueUnit: exponents, pi, factor_num, factor_den, offset_num, offset_den, value), u);
        assert_eq!(offs!(RmUnitsglueUnitF32: exponents, pi, factor_num, factor_den, offset_num, offset_den, value), u);
    }

    #[test]
    fn fixed_functions() {
        assert_eq!(rm_unitsglue_error_kind(520), 8);
        // SAFETY: the function returns a static 0-ended text.
        let n = unsafe { CStr::from_ptr(rm_unitsglue_error_kind_name(257)) };
        assert_eq!(n.to_bytes(), b"invalid_input");
        // SAFETY: the function returns a static 0-ended text.
        let v = unsafe { CStr::from_ptr(rm_unitsglue_version()) };
        assert_eq!(v.to_str().unwrap(), ricemath_units_glue::VERSION);
    }
}
