//! C library over `ricemath-units-glue`: stateless error codes, a caller-owned error detail,
//! fixed `#[repr(C)]` unit structs and one export macro. No allocation, no stored state.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::{CStr, c_char};
use ricemath_units_glue::{Dimension, Error, Rational, Unit, algebra, factor_value};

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

fn fault(code: i32, field: &str, reason: &'static str, index: Option<usize>) -> Fault {
    let field = copy_text(field);
    Fault {
        code,
        field,
        reason,
        index,
    }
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
    pub fn detail(&self) -> RmUnitsglueErrorDetail {
        let index = self.index.and_then(|i| u64::try_from(i).ok());
        RmUnitsglueErrorDetail {
            code: self.code,
            set: if index.is_some() {
                RM_UNITSGLUE_DETAIL_INDEX
            } else {
                0
            },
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
        unsafe { detail.write(d) };
    }
    code
}

#[cfg(feature = "std")]
fn guarded<F: FnOnce() -> Result<(), Error>>(f: F) -> Option<Result<(), Error>> {
    std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)).ok()
}

#[cfg(not(feature = "std"))]
fn guarded<F: FnOnce() -> Result<(), Error>>(f: F) -> Option<Result<(), Error>> {
    Some(f())
}

/// Null checks (the first null wins), then the core call, then the detail.
fn run<F: FnOnce() -> Result<(), Error>>(
    params: &[&[&str]],
    nulls: &[bool],
    detail: *mut RmUnitsglueErrorDetail,
    f: F,
) -> i32 {
    let fault = if let Some(pos) = nulls.iter().position(|n| *n) {
        let name = params
            .get(pos)
            .and_then(|p| p.first())
            .copied()
            .unwrap_or("");
        Some(fault(
            code_at(RM_UNITSGLUE_NULL_POINTER, pos),
            name,
            NULL_TEXT,
            None,
        ))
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
    unsafe { out.write(v) };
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
    fn new(v: i128) -> Self {
        let lo = u64::try_from(v & i128::from(u64::MAX)).unwrap_or(0);
        Self {
            lo,
            hi: i64::try_from(v >> 64).unwrap_or(0),
        }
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
impl Val for f64 {
    fn of(u: &Unit) -> Result<Self, Error> {
        Ok(u.value())
    }
}
impl Val for f32 {
    fn of(u: &Unit) -> Result<Self, Error> {
        factor_value::<f32>(u)
    }
}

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
    fn read(p: *const Self, name: &'static str) -> Result<Unit, Error> {
        // SAFETY: `run` checked that the pointer is not null; the caller passes a valid struct.
        let s = unsafe { &*p };
        if s.offset_num.get() != 0 {
            return Err(Error::InvalidInput {
                name,
                reason: AFFINE,
            });
        }
        let factor = Rational::new(s.factor_num.get(), s.factor_den.get())?;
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

macro_rules! abi {
    (unit, $w:ty) => { *const $w };
}
macro_rules! null {
    (unit, $p:ident) => {
        $p.is_null()
    };
}
macro_rules! names {
    ($($p:ident),*) => { &[$(&[stringify!($p)][..]),*, &["out"][..]] };
}
macro_rules! export {
    ($doc:literal, $n64:ident, $n32:ident, $ps:tt, $body:expr) => {
        export!(@one $doc, $n64, RmUnitsglueUnit, $ps, $body);
        export!(@one $doc, $n32, RmUnitsglueUnitF32, $ps, $body);
    };
    (@one $doc:literal, $name:ident, $w:ty, ($($p:ident : $k:ident),*), $body:expr) => {
        #[doc = $doc]
        ///
        /// # Safety
        ///
        /// Each pointer is null or valid for its type; `detail` is null or writable.
        /// The return value is 0 or `kind + 256 * (position + 1)`.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            $($p: abi!($k, $w),)*
            out: *mut $w,
            detail: *mut RmUnitsglueErrorDetail,
        ) -> i32 {
            let nulls = [$(null!($k, $p),)* out.is_null()];
            run(names!($($p),*), &nulls, detail, || {
                $(let $p = <$w>::read($p, stringify!($p))?;)*
                put(out, <$w>::write(&$body)?);
                Ok(())
            })
        }
    };
}

export!(
    "The product `a * b` of two linear units.",
    rm_unitsglue_product,
    rm_unitsglue_product_f32,
    (a: unit, b: unit),
    algebra::product(&a, &b)?
);

/// The kind of a code (`code & 255`).
#[unsafe(no_mangle)]
pub extern "C" fn rm_unitsglue_error_kind(code: i32) -> i32 {
    code & 255
}

/// The name of the kind of a code, as a static C text.
#[unsafe(no_mangle)]
pub extern "C" fn rm_unitsglue_error_kind_name(code: i32) -> *const c_char {
    let text: &'static CStr = match code & 255 {
        RM_UNITSGLUE_OK => c"ok",
        RM_UNITSGLUE_INVALID_INPUT => c"invalid_input",
        RM_UNITSGLUE_SYNTAX => c"syntax",
        RM_UNITSGLUE_UNKNOWN_UNIT => c"unknown_unit",
        RM_UNITSGLUE_PREFIX_NOT_ALLOWED => c"prefix_not_allowed",
        RM_UNITSGLUE_AFFINE_IN_COMPOUND => c"affine_in_compound",
        RM_UNITSGLUE_DIMENSION_MISMATCH => c"dimension_mismatch",
        RM_UNITSGLUE_NO_VALUE => c"no_value",
        RM_UNITSGLUE_NULL_POINTER => c"null_pointer",
        RM_UNITSGLUE_PANIC => c"panic",
        _ => c"unknown",
    };
    text.as_ptr()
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

    type U<V> = RmUnitsglueUnitOf<V>;
    type D = RmUnitsglueErrorDetail;
    type Call<V> = unsafe extern "C" fn(*const U<V>, *const U<V>, *mut U<V>, *mut D) -> i32;
    const NEWTON: [i32; 7] = [1, 1, -2, 0, 0, 0, 0];
    const METRE: [i32; 7] = [0, 1, 0, 0, 0, 0, 0];

    fn mk<V: Val>(exponents: [i32; 7], n: i128, d: i128) -> U<V> {
        let i = RmUnitsglueI128::new;
        let value = V::default();
        U {
            exponents,
            pi: 0,
            factor_num: i(n),
            factor_den: i(d),
            offset_num: i(0),
            offset_den: i(1),
            value,
        }
    }
    fn text(a: &[c_char]) -> String {
        let end = a.iter().position(|c| *c == 0).unwrap_or(a.len());
        a.iter()
            .take(end)
            .map(|c| char::from(c.to_ne_bytes()[0]))
            .collect()
    }

    /// One scenario for both float types; `bits` gives the bits of a value of type `V`.
    fn check<V: Val + PartialEq + core::fmt::Debug>(f: Call<V>, bits: impl Fn(V) -> u64) {
        // SAFETY: each pointer is null or points to a live value of its type.
        let call =
            |a: *const U<V>, b: *const U<V>, o: *mut U<V>, d: *mut D| unsafe { f(a, b, o, d) };
        let (a, m, one) = (
            mk::<V>(NEWTON, 1, 1),
            mk::<V>(METRE, 1, 1),
            mk::<V>([0; 7], 1, 1),
        );
        let (before, none) = (mk::<V>([0; 7], 5, 7), null_mut::<D>());
        let (mut out, mut d) = (before, ZERO);
        let (pa, pm, po, pd) = (&raw const a, &raw const m, &raw mut out, &raw mut d);
        assert_eq!(call(pa, pm, po, pd), 0);
        assert_eq!(d, ZERO);
        assert_eq!(out.exponents, [1, 2, -2, 0, 0, 0, 0]);
        assert_eq!((out.factor_num.get(), out.factor_den.get()), (1, 1));
        let core =
            algebra::product(&U::read(pa, "a").unwrap(), &U::read(pm, "b").unwrap()).unwrap();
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
        assert_eq!(
            (d.code, text(&d.field), text(&d.reason)),
            (257, "a".into(), AFFINE.into())
        );
        assert_eq!(out, before);
        assert_eq!(call(pa, null(), po, pd), 520);
        assert_eq!(
            (text(&d.field), text(&d.reason)),
            ("b".into(), NULL_TEXT.into())
        );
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

    #[test]
    fn layout() {
        assert_eq!((size_of::<RmUnitsglueI128>(), size_of::<D>()), (16, 208));
        assert_eq!(
            (
                size_of::<RmUnitsglueUnit>(),
                size_of::<RmUnitsglueUnitF32>()
            ),
            (104, 104)
        );
        let d = [
            offset_of!(D, code),
            offset_of!(D, set),
            offset_of!(D, expected),
            offset_of!(D, found),
        ];
        assert_eq!(d, [0, 4, 8, 16]);
        let d = [
            offset_of!(D, index),
            offset_of!(D, expected_value),
            offset_of!(D, found_value),
        ];
        assert_eq!(d, [24, 32, 40]);
        assert_eq!((offset_of!(D, field), offset_of!(D, reason)), (48, 80));
        macro_rules! unit {
            ($t:ty) => {
                [
                    offset_of!($t, pi),
                    offset_of!($t, factor_num),
                    offset_of!($t, factor_den),
                    offset_of!($t, offset_num),
                    offset_of!($t, offset_den),
                    offset_of!($t, value),
                ]
            };
        }
        assert_eq!(unit!(RmUnitsglueUnit), [28, 32, 48, 64, 80, 96]);
        assert_eq!(unit!(RmUnitsglueUnitF32), [28, 32, 48, 64, 80, 96]);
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
