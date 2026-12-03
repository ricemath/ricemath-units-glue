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

/// Success.
pub const RM_UNITSGLUE_OK: i32 = 0;
/// `Error::InvalidInput`.
pub const RM_UNITSGLUE_INVALID_INPUT: i32 = 1;
/// `Error::Syntax`.
pub const RM_UNITSGLUE_SYNTAX: i32 = 2;
/// `Error::UnknownUnit`.
pub const RM_UNITSGLUE_UNKNOWN_UNIT: i32 = 3;
/// `Error::PrefixNotAllowed`.
pub const RM_UNITSGLUE_PREFIX_NOT_ALLOWED: i32 = 4;
/// `Error::AffineInCompound`.
pub const RM_UNITSGLUE_AFFINE_IN_COMPOUND: i32 = 5;
/// `Error::DimensionMismatch`.
pub const RM_UNITSGLUE_DIMENSION_MISMATCH: i32 = 6;
/// `Error::NoValue`.
pub const RM_UNITSGLUE_NO_VALUE: i32 = 7;
/// A pointer argument is null.
pub const RM_UNITSGLUE_NULL_POINTER: i32 = 8;
/// The library panicked.
pub const RM_UNITSGLUE_PANIC: i32 = 9;
/// An error kind this library does not know.
pub const RM_UNITSGLUE_UNKNOWN_ERROR: i32 = 10;

/// Detail bit: `expected` is set.
pub const RM_UNITSGLUE_DETAIL_EXPECTED: u32 = 1;
/// Detail bit: `found` is set.
pub const RM_UNITSGLUE_DETAIL_FOUND: u32 = 2;
/// Detail bit: `index` is set.
pub const RM_UNITSGLUE_DETAIL_INDEX: u32 = 4;
/// Detail bit: `expected_value` is set.
pub const RM_UNITSGLUE_DETAIL_EXPECTED_VALUE: u32 = 8;
/// Detail bit: `found_value` is set.
pub const RM_UNITSGLUE_DETAIL_FOUND_VALUE: u32 = 16;

const AFFINE: &str = "an affine unit (degC, degF) cannot enter a product, quotient, power or root";
const NULL_TEXT: &str = "the pointer is null";
const PANIC_TEXT: &str = "the library had an internal error";

fn kind_of(e: &Error) -> i32 {
    match e {
        Error::InvalidInput { .. } => RM_UNITSGLUE_INVALID_INPUT,
        Error::Syntax { .. } => RM_UNITSGLUE_SYNTAX,
        Error::UnknownUnit { .. } => RM_UNITSGLUE_UNKNOWN_UNIT,
        Error::PrefixNotAllowed { .. } => RM_UNITSGLUE_PREFIX_NOT_ALLOWED,
        Error::AffineInCompound { .. } => RM_UNITSGLUE_AFFINE_IN_COMPOUND,
        Error::DimensionMismatch { .. } => RM_UNITSGLUE_DIMENSION_MISMATCH,
        Error::NoValue { .. } => RM_UNITSGLUE_NO_VALUE,
        _ => RM_UNITSGLUE_UNKNOWN_ERROR,
    }
}

fn code_at(kind: i32, position: usize) -> i32 {
    i32::try_from(position)
        .ok()
        .and_then(|p| p.checked_add(1))
        .and_then(|p| p.checked_mul(256))
        .and_then(|p| p.checked_add(kind))
        .unwrap_or(kind)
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
    let kind = kind_of(e);
    position_of(e, params).map_or(kind, |p| code_at(kind, p))
}

/// The error detail as the C caller sees it (208 bytes, caller-owned).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmUnitsglueErrorDetail {
    /// The return code.
    pub code: i32,
    /// Bits of the number fields that are set.
    pub set: u32,
    /// Expected integer.
    pub expected: u64,
    /// Found integer.
    pub found: u64,
    /// Index or byte position.
    pub index: u64,
    /// Expected float.
    pub expected_value: f64,
    /// Found float.
    pub found_value: f64,
    /// Name of the argument, 0 ended.
    pub field: [c_char; 32],
    /// Reason, 0 ended.
    pub reason: [c_char; 128],
}

const ZERO: RmUnitsglueErrorDetail = RmUnitsglueErrorDetail {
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
    Fault {
        code: error_code(e, params),
        field: copy_text(field),
        reason,
        index,
    }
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

fn special(kind: i32, field: &str, reason: &'static str, position: usize) -> Fault {
    Fault {
        code: if kind == RM_UNITSGLUE_NULL_POINTER {
            code_at(kind, position)
        } else {
            kind
        },
        field: copy_text(field),
        reason,
        index: None,
    }
}

/// Writes the detail once (all zero on success) and returns the code.
fn finish(fault: Option<Fault>, detail: *mut RmUnitsglueErrorDetail) -> i32 {
    let (code, d) = fault.map_or((0, ZERO), |f| (f.code, f.detail()));
    if !detail.is_null() {
        // SAFETY: the caller passes a valid, writable `detail` or null; null is excluded above.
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
        Some(special(RM_UNITSGLUE_NULL_POINTER, name, NULL_TEXT, pos))
    } else {
        match guarded(f) {
            Some(Ok(())) => None,
            Some(Err(e)) => Some(fault_of(&e, params)),
            None => Some(special(RM_UNITSGLUE_PANIC, "", PANIC_TEXT, 0)),
        }
    };
    finish(fault, detail)
}

/// Writes one output once; the caller calls it only on success.
fn put<T>(out: *mut T, v: T) {
    // SAFETY: `out` is non-null (checked by `run`) and the caller guarantees it is writable.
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
        Self {
            lo: u64::try_from(v & i128::from(u64::MAX)).unwrap_or(0),
            hi: i64::try_from(v >> 64).unwrap_or(0),
        }
    }
    fn get(self) -> i128 {
        (i128::from(self.hi) << 64) | i128::from(self.lo)
    }
}

/// Converts between a C unit struct and a core `Unit`.
trait Wire: Sized {
    fn read(&self, name: &'static str) -> Result<Unit, Error>;
    fn write(u: &Unit) -> Result<Self, Error>;
}

macro_rules! wire {
    ($(#[$m:meta])* $t:ident, $f:ty, $value:expr) => {
        $(#[$m])*
        #[repr(C)]
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct $t {
            /// Exponents in the order of `BASE_UNITS` (kg, m, s, A, K, mol, cd).
            pub exponents: [i32; 7],
            /// Power of pi.
            pub pi: i32,
            /// Factor numerator.
            pub factor_num: RmUnitsglueI128,
            /// Factor denominator.
            pub factor_den: RmUnitsglueI128,
            /// Offset numerator.
            pub offset_num: RmUnitsglueI128,
            /// Offset denominator.
            pub offset_den: RmUnitsglueI128,
            /// The value of the factor (output only; ignored on input).
            pub value: $f,
        }
        impl Wire for $t {
            fn read(&self, name: &'static str) -> Result<Unit, Error> {
                if self.offset_num.get() != 0 {
                    return Err(Error::InvalidInput { name, reason: AFFINE });
                }
                let factor = Rational::new(self.factor_num.get(), self.factor_den.get())?;
                let [e0, e1, e2, e3, e4, e5, e6] = self.exponents;
                Unit::new(Dimension::new(e0, e1, e2, e3, e4, e5, e6), factor, self.pi)
            }
            fn write(u: &Unit) -> Result<Self, Error> {
                let value: $f = $value(u)?;
                Ok(Self {
                    exponents: u.dimension().exponents,
                    pi: u.pi(),
                    factor_num: RmUnitsglueI128::new(u.factor().numer()),
                    factor_den: RmUnitsglueI128::new(u.factor().denom()),
                    offset_num: RmUnitsglueI128::new(u.offset().numer()),
                    offset_den: RmUnitsglueI128::new(u.offset().denom()),
                    value,
                })
            }
        }
    };
}

wire!(
    /// A unit as a fixed, caller-owned struct (size 104).
    RmUnitsglueUnit,
    f64,
    |u: &Unit| Ok::<f64, Error>(u.value())
);
wire!(
    /// A unit with an `f32` value (size 104).
    RmUnitsglueUnitF32,
    f32,
    |u: &Unit| factor_value::<f32>(u)
);

macro_rules! abi {
    (unit, $w:ty) => { *const $w };
    (out_unit, $w:ty) => { *mut $w };
}
macro_rules! null {
    (unit, $p:ident) => {
        $p.is_null()
    };
    (out_unit, $p:ident) => {
        $p.is_null()
    };
}
macro_rules! names {
    ($($p:ident),*) => { &[$(&[stringify!($p)][..]),*] };
}
macro_rules! bind {
    (unit, $p:ident, $w:ty) => {
        // SAFETY: `run` checked that the pointer is not null; the caller passes a valid struct.
        let $p = unsafe { &*$p }.read(stringify!($p))?;
    };
    (out_unit, $p:ident, $w:ty) => {};
}
macro_rules! sink {
    (unit, $p:ident, $w:ty, $r:ident) => {};
    (out_unit, $p:ident, $w:ty, $r:ident) => {
        put($p, <$w as Wire>::write(&$r)?);
    };
}
macro_rules! export {
    ($doc:literal, $n64:ident, $n32:ident, ($($p:ident : $k:ident),*), $body:expr) => {
        export!(@one $doc, $n64, RmUnitsglueUnit, ($($p : $k),*), $body);
        export!(@one $doc, $n32, RmUnitsglueUnitF32, ($($p : $k),*), $body);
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
            detail: *mut RmUnitsglueErrorDetail,
        ) -> i32 {
            run(names!($($p),*), &[$(null!($k, $p)),*], detail, || {
                $(bind!($k, $p, $w);)*
                let r = $body;
                $(sink!($k, $p, $w, r);)*
                Ok(())
            })
        }
    };
}

export!(
    "The product `a * b` of two linear units.",
    rm_unitsglue_product,
    rm_unitsglue_product_f32,
    (a: unit, b: unit, out: out_unit),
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
    use ricemath_units_glue::{Rational, Unit, product};

    fn unit64(e: [i32; 7], num: i128, den: i128) -> RmUnitsglueUnit {
        RmUnitsglueUnit {
            exponents: e,
            pi: 0,
            factor_num: RmUnitsglueI128::new(num),
            factor_den: RmUnitsglueI128::new(den),
            offset_num: RmUnitsglueI128::new(0),
            offset_den: RmUnitsglueI128::new(1),
            value: 0.0,
        }
    }
    fn unit32(e: [i32; 7], num: i128, den: i128) -> RmUnitsglueUnitF32 {
        let u = unit64(e, num, den);
        RmUnitsglueUnitF32 {
            exponents: u.exponents,
            pi: 0,
            factor_num: u.factor_num,
            factor_den: u.factor_den,
            offset_num: u.offset_num,
            offset_den: u.offset_den,
            value: 0.0,
        }
    }
    fn text(a: &[c_char]) -> String {
        let bytes: Vec<u8> = a
            .iter()
            .take_while(|c| **c != 0)
            .map(|c| c.to_ne_bytes()[0])
            .collect();
        String::from_utf8(bytes).unwrap()
    }

    macro_rules! suite {
        ($m:ident, $w:ident, $mk:ident, $f:ident, $func:ident, $val:expr) => {
            mod $m {
                use super::*;
                const NEWTON: [i32; 7] = [1, 1, -2, 0, 0, 0, 0];
                const METRE: [i32; 7] = [0, 1, 0, 0, 0, 0, 0];

                fn call(
                    a: *const $w,
                    b: *const $w,
                    out: *mut $w,
                    d: *mut RmUnitsglueErrorDetail,
                ) -> i32 {
                    // SAFETY: each pointer is null or points to a live value of its type.
                    unsafe { $func(a, b, out, d) }
                }

                #[test]
                fn newton_metre() {
                    let (a, b) = ($mk(NEWTON, 1, 1), $mk(METRE, 1, 1));
                    let mut out = $mk([0; 7], 5, 7);
                    let mut d = ZERO;
                    let code = call(&a, &b, &mut out, &mut d);
                    assert_eq!(code, 0);
                    assert_eq!(d, ZERO);
                    assert_eq!(out.exponents, [1, 2, -2, 0, 0, 0, 0]);
                    assert_eq!((out.factor_num.get(), out.factor_den.get()), (1, 1));
                    let core = product(&a.read("a").unwrap(), &b.read("b").unwrap()).unwrap();
                    let want: $f = $val(&core);
                    assert_eq!(out.value.to_bits(), want.to_bits());
                    assert_eq!(out.value, 1.0);
                }

                #[test]
                fn km_times_km() {
                    let k = $mk(METRE, 1000, 1);
                    let mut out = $mk([0; 7], 5, 7);
                    assert_eq!(call(&k, &k, &mut out, core::ptr::null_mut()), 0);
                    assert_eq!(out.factor_num.get(), 1_000_000);
                    assert_eq!(out.factor_den.get(), 1);
                }

                #[test]
                fn big_numerator_round_trip() {
                    let n = 10_i128.pow(30);
                    let a = $mk([0; 7], n, 1);
                    let one = $mk([0; 7], 1, 1);
                    let mut out = $mk([0; 7], 5, 7);
                    assert_eq!(call(&a, &one, &mut out, core::ptr::null_mut()), 0);
                    assert_eq!(out.factor_num.get(), n);
                }

                #[test]
                fn affine_is_refused() {
                    let mut a = $mk(METRE, 1, 1);
                    a.offset_num = RmUnitsglueI128::new(27315);
                    a.offset_den = RmUnitsglueI128::new(100);
                    let b = $mk(METRE, 1, 1);
                    let before = $mk([0; 7], 5, 7);
                    let mut out = before;
                    let mut d = ZERO;
                    assert_eq!(call(&a, &b, &mut out, &mut d), 257);
                    assert_eq!(d.code, 257);
                    assert_eq!(text(&d.field), "a");
                    assert_eq!(text(&d.reason), AFFINE);
                    assert_eq!(out, before);
                }

                #[test]
                fn nulls() {
                    let a = $mk(METRE, 1, 1);
                    let mut out = $mk([0; 7], 5, 7);
                    let mut d = ZERO;
                    let nul = core::ptr::null::<$w>();
                    assert_eq!(call(&a, nul, &mut out, &mut d), 520);
                    assert_eq!(text(&d.field), "b");
                    assert_eq!(text(&d.reason), NULL_TEXT);
                    let code = call(&a, &a, core::ptr::null_mut(), &mut d);
                    assert_eq!(code, 776);
                    assert_eq!(text(&d.field), "out");
                    assert_eq!(
                        call(&a, &a, core::ptr::null_mut(), core::ptr::null_mut()),
                        776
                    );
                }
            }
        };
    }

    suite!(
        f64s,
        RmUnitsglueUnit,
        unit64,
        f64,
        rm_unitsglue_product,
        |u: &Unit| u.value()
    );
    suite!(
        f32s,
        RmUnitsglueUnitF32,
        unit32,
        f32,
        rm_unitsglue_product_f32,
        |u: &Unit| { factor_value::<f32>(u).unwrap() }
    );

    #[test]
    fn layout() {
        assert_eq!(size_of::<RmUnitsglueI128>(), 16);
        assert_eq!(size_of::<RmUnitsglueErrorDetail>(), 208);
        assert_eq!(size_of::<RmUnitsglueUnit>(), 104);
        assert_eq!(size_of::<RmUnitsglueUnitF32>(), 104);
        let o = [
            offset_of!(RmUnitsglueErrorDetail, code),
            offset_of!(RmUnitsglueErrorDetail, set),
            offset_of!(RmUnitsglueErrorDetail, expected),
            offset_of!(RmUnitsglueErrorDetail, found),
            offset_of!(RmUnitsglueErrorDetail, index),
            offset_of!(RmUnitsglueErrorDetail, expected_value),
            offset_of!(RmUnitsglueErrorDetail, found_value),
            offset_of!(RmUnitsglueErrorDetail, field),
            offset_of!(RmUnitsglueErrorDetail, reason),
        ];
        assert_eq!(o, [0, 4, 8, 16, 24, 32, 40, 48, 80]);
        let u = [
            offset_of!(RmUnitsglueUnit, exponents),
            offset_of!(RmUnitsglueUnit, pi),
            offset_of!(RmUnitsglueUnit, factor_num),
            offset_of!(RmUnitsglueUnit, factor_den),
            offset_of!(RmUnitsglueUnit, offset_num),
            offset_of!(RmUnitsglueUnit, offset_den),
            offset_of!(RmUnitsglueUnit, value),
        ];
        assert_eq!(u, [0, 28, 32, 48, 64, 80, 96]);
        assert_eq!(offset_of!(RmUnitsglueUnitF32, value), 96);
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
        let _ = Rational::ZERO;
    }
}
