//! Independent signed high and unsigned low halves through the C exact API.

use ricemath_units_glue as g;
use ricemath_units_glue_capi as c;

#[test]
fn i128_halves_sign_and_extremes_round_trip() {
    // Given independently chosen limb boundaries, when the C API converts an
    // exact scalar, then the full result and cleared detail match the core.
    let core_unit = g::parse_unit("1").unwrap();
    let one = c::RmUnitsglueI128 { hi: 0, lo: 1 };
    let zero = c::RmUnitsglueI128 { hi: 0, lo: 0 };
    let unit = c::RmUnitsglueUnit {
        exponents: [0; 7],
        pi: 0,
        factor_num: one,
        factor_den: one,
        offset_num: zero,
        offset_den: one,
        value: 1.0,
    };
    let clean = c::RmUnitsglueErrorDetail {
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
    for hi in [i64::MIN, -1, 0, 1, i64::MAX] {
        for lo in [0, 1, 1_u64 << 63, u64::MAX] {
            // Assemble independently of the bitwise reconstruction under test.
            let integer = i128::from(hi) * (1_i128 << 64) + i128::from(lo);
            let expected = g::Rational::new(integer, 1)
                .and_then(|value| g::convert_exact(value, &core_unit, &core_unit));
            let input = c::RmUnitsglueRational {
                num: c::RmUnitsglueI128 { hi, lo },
                den: one,
            };
            let sentinel = c::RmUnitsglueRational {
                num: zero,
                den: one,
            };
            let mut out = sentinel;
            let mut detail = c::fault_of(&g::Error::UnknownUnit { position: 9 }, &[]).detail();
            // SAFETY: inputs and separate writable outputs are live and aligned.
            let code = unsafe {
                c::rm_unitsglue_convert_exact(
                    &raw const input,
                    &raw const unit,
                    &raw const unit,
                    &raw mut out,
                    &raw mut detail,
                )
            };
            let (expected_code, expected_name) = match expected {
                Ok(value) => {
                    assert_eq!(out, c::RmUnitsglueRational::from(value));
                    assert_eq!(detail, clean);
                    (0, c"ok")
                }
                Err(error) => {
                    assert!(matches!(error, g::Error::NoValue { .. }));
                    assert_eq!(out, sentinel);
                    assert_eq!(detail, c::fault_of(&error, &[]).detail());
                    (7, c"no_value")
                }
            };
            assert_eq!(code, expected_code, "hi={hi}, lo={lo}");
            assert_eq!(c::rm_unitsglue_error_kind(code), expected_code);
            // SAFETY: the export returns a static, zero-terminated C string.
            let name = unsafe { core::ffi::CStr::from_ptr(c::rm_unitsglue_error_kind_name(code)) };
            assert_eq!(name, expected_name);
        }
    }
}
