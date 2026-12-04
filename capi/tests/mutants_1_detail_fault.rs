//! Regression tests for C error details and the exported error-code helpers.

use core::ffi::{CStr, c_char};
use core::ptr::null_mut;
use ricemath_units_glue::{self as g, Error};
use ricemath_units_glue_capi as c;

fn text(chars: &[c_char]) -> Vec<u8> {
    chars
        .iter()
        .take_while(|ch| **ch != 0)
        .map(|ch| ch.to_ne_bytes()[0])
        .collect()
}

fn detail() -> c::RmUnitsglueErrorDetail {
    c::RmUnitsglueErrorDetail {
        code: -1,
        set: u32::MAX,
        expected: u64::MAX,
        found: u64::MAX,
        index: u64::MAX,
        expected_value: -1.0,
        found_value: -1.0,
        field: [1; 32],
        reason: [1; 128],
    }
}

fn numeric_slots(d: &c::RmUnitsglueErrorDetail, set: u32, index: u64) {
    assert_eq!((d.set, d.index), (set, index));
    assert_eq!((d.expected, d.found), (0, 0));
    assert_eq!(d.expected_value.to_bits(), 0.0_f64.to_bits());
    assert_eq!(d.found_value.to_bits(), 0.0_f64.to_bits());
}

#[test]
fn all_exported_kind_codes_and_names_are_exact() {
    // Given every documented kind and an unknown low byte, when decoded through
    // the exports, then parameter bits do not alter the numeric kind or name.
    for (kind, name) in [
        (0, c"ok"),
        (1, c"invalid_input"),
        (2, c"syntax"),
        (3, c"unknown_unit"),
        (4, c"prefix_not_allowed"),
        (5, c"affine_in_compound"),
        (6, c"dimension_mismatch"),
        (7, c"no_value"),
        (8, c"null_pointer"),
        (9, c"panic"),
        (10, c"unknown"),
        (255, c"unknown"),
    ] {
        for high in [0, 256, 768, i32::MIN, -256] {
            let code = high | kind;
            assert_eq!(c::rm_unitsglue_error_kind(code), kind);
            // SAFETY: the export returns a static, zero-terminated C string.
            let actual = unsafe { CStr::from_ptr(c::rm_unitsglue_error_kind_name(code)) };
            assert_eq!(actual, name);
        }
    }
}

#[test]
fn no_value_preserves_core_reason_and_output_bits() {
    // Given an overflowing exact factor, when converted through both C twins,
    // then the core reason survives and all numeric detail bits remain clear.
    let reference = g::convert_text::<f64>(1.0, "Qm", "qm");
    let Err(Error::NoValue { reason }) = reference else {
        assert!(matches!(reference, Err(Error::NoValue { .. })));
        return;
    };
    let mut d = detail();
    let mut out = f64::from_bits(0x7ff8_1234_5678_9abc);
    let before = out.to_bits();
    // SAFETY: strings are readable for their lengths; outputs are disjoint live values.
    let code = unsafe {
        c::rm_unitsglue_convert_text(
            1.0,
            b"Qm".as_ptr(),
            2,
            b"qm".as_ptr(),
            2,
            &raw mut out,
            &raw mut d,
        )
    };
    assert_eq!((code, d.code), (7, 7));
    assert_eq!(text(&d.reason), reason.as_bytes());
    assert_eq!(d.reason.last(), Some(&0));
    assert_eq!(d.field, [0; 32]);
    numeric_slots(&d, 0, 0);
    assert_eq!(out.to_bits(), before);

    let reference32 = g::convert_text::<f32>(1.0, "Qm", "qm");
    assert_eq!(reference32, Err(Error::NoValue { reason }));
    let mut out32 = f32::from_bits(0x7fc0_1234);
    let before32 = out32.to_bits();
    // SAFETY: strings and output storage are valid and disjoint.
    let code32 = unsafe {
        c::rm_unitsglue_convert_text_f32(
            1.0,
            b"Qm".as_ptr(),
            2,
            b"qm".as_ptr(),
            2,
            &raw mut out32,
            &raw mut d,
        )
    };
    assert_eq!((code32, d.code), (7, 7));
    assert_eq!(text(&d.reason), reason.as_bytes());
    numeric_slots(&d, 0, 0);
    assert_eq!(out32.to_bits(), before32);
}

#[test]
fn syntax_index_bit_is_exact_even_at_byte_zero() {
    // Given syntax errors at zero and a later byte, when called through C,
    // then only INDEX is set, matching the core byte position and reason.
    for input in ["/m", "m/"] {
        let reference = g::convert_text::<f64>(1.0, input, "m");
        let Err(Error::Syntax { position, reason }) = reference else {
            assert!(matches!(reference, Err(Error::Syntax { .. })));
            continue;
        };
        let mut d = detail();
        let mut out = -123.0_f64;
        // SAFETY: input bytes and disjoint output values remain valid for the call.
        let code = unsafe {
            c::rm_unitsglue_convert_text(
                1.0,
                input.as_ptr(),
                input.len(),
                b"m".as_ptr(),
                1,
                &raw mut out,
                &raw mut d,
            )
        };
        assert_eq!((code, d.code), (2, 2));
        numeric_slots(&d, 4, u64::try_from(position).unwrap());
        assert_eq!(text(&d.reason), reason.as_bytes());
        assert_eq!(d.field, [0; 32]);
        assert_eq!(out.to_bits(), (-123.0_f64).to_bits());
    }
}

#[test]
fn null_detail_and_success_clear_are_caller_visible() {
    // Given a null source-text input, when called with optional detail, then the
    // exact packed code is returned and the output is unchanged.
    let mut d = detail();
    let mut out = -123.0_f64;
    // SAFETY: null input is checked before reading; other pointers are valid and disjoint.
    let code = unsafe {
        c::rm_unitsglue_convert_text(
            1.0,
            core::ptr::null(),
            0,
            b"m".as_ptr(),
            1,
            &raw mut out,
            &raw mut d,
        )
    };
    assert_eq!((code, d.code), (520, 520));
    assert_eq!(text(&d.field), b"from");
    assert_eq!(text(&d.reason), b"the pointer is null");
    numeric_slots(&d, 0, 0);
    assert_eq!(out.to_bits(), (-123.0_f64).to_bits());
    // SAFETY: text and output are live; null detail explicitly suppresses its write.
    let code = unsafe {
        c::rm_unitsglue_convert_text(
            1.0,
            b"m".as_ptr(),
            1,
            b"m".as_ptr(),
            1,
            &raw mut out,
            null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert_eq!(
        out.to_bits(),
        g::convert_text::<f64>(1.0, "m", "m").unwrap().to_bits()
    );
    // SAFETY: text and disjoint output storage are valid for the call.
    let code = unsafe {
        c::rm_unitsglue_convert_text(
            1.0,
            b"m".as_ptr(),
            1,
            b"m".as_ptr(),
            1,
            &raw mut out,
            &raw mut d,
        )
    };
    assert_eq!((code, d.code), (0, 0));
    numeric_slots(&d, 0, 0);
    assert_eq!(d.field, [0; 32]);
    assert_eq!(d.reason, [0; 128]);
}
