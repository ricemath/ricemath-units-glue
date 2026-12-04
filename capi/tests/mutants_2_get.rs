//! C caller coverage for signed, split 128-bit rational inputs.

use core::ffi::CStr;
use ricemath_units_glue as g;
use ricemath_units_glue_capi as c;

#[test]
fn split_integer_boundaries_match_core_exact_conversion() {
    // Given both signed extremes and values crossing the 64-bit split, when
    // either precision converts an exact scalar, then its bits match the core.
    let core_unit = g::parse_unit("1").unwrap();
    let one = c::RmUnitsglueI128 { lo: 1, hi: 0 };
    let zero = c::RmUnitsglueI128 { lo: 0, hi: 0 };
    let unit = c::RmUnitsglueUnitOf {
        exponents: [0; 7],
        pi: 0,
        factor_num: one,
        factor_den: one,
        offset_num: zero,
        offset_den: one,
        value: 1.0_f64,
    };
    let unit_f32 = c::RmUnitsglueUnitOf {
        exponents: unit.exponents,
        pi: unit.pi,
        factor_num: one,
        factor_den: one,
        offset_num: zero,
        offset_den: one,
        value: 1.0_f32,
    };
    let cases = [
        i128::MIN,
        i128::MIN + 1,
        -(1_i128 << 64) - 1,
        -(1_i128 << 64),
        -1,
        0,
        1,
        i128::from(u64::MAX),
        1_i128 << 64,
        (1_i128 << 64) + 1,
        i128::MAX,
    ];
    for n in cases {
        let scalar = g::Rational::new(n, 1).unwrap();
        let expected =
            c::RmUnitsglueRational::from(g::convert_exact(scalar, &core_unit, &core_unit).unwrap());
        let input = c::RmUnitsglueRational::from(scalar);
        for single_precision in [false, true] {
            let mut out = c::RmUnitsglueRational {
                num: zero,
                den: one,
            };
            let mut detail = c::fault_of(&g::Error::UnknownUnit { position: 3 }, &[]).detail();
            // SAFETY: inputs and separate writable outputs live for each call.
            let code = unsafe {
                if single_precision {
                    c::rm_unitsglue_convert_exact_f32(
                        &raw const input,
                        &raw const unit_f32,
                        &raw const unit_f32,
                        &raw mut out,
                        &raw mut detail,
                    )
                } else {
                    c::rm_unitsglue_convert_exact(
                        &raw const input,
                        &raw const unit,
                        &raw const unit,
                        &raw mut out,
                        &raw mut detail,
                    )
                }
            };
            assert_eq!(code, 0, "n={n}, f32={single_precision}");
            assert_eq!(c::rm_unitsglue_error_kind(code), 0);
            // SAFETY: the exported helper returns a static zero-terminated name.
            let name = unsafe { CStr::from_ptr(c::rm_unitsglue_error_kind_name(code)) };
            assert_eq!(name.to_bytes_with_nul(), b"ok\0");
            assert_eq!(out, expected);
            assert_eq!(
                detail,
                c::RmUnitsglueErrorDetail {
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
            );
        }
    }
}
