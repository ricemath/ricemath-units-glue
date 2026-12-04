//! C caller coverage for signed, split 128-bit rational inputs.

use core::ffi::CStr;
use ricemath_units_glue as g;
use ricemath_units_glue_capi as c;

fn unit<V: Default>() -> c::RmUnitsglueUnitOf<V> {
    let one = c::RmUnitsglueI128 { lo: 1, hi: 0 };
    c::RmUnitsglueUnitOf {
        exponents: [0; 7],
        pi: 0,
        factor_num: one,
        factor_den: one,
        offset_num: c::RmUnitsglueI128 { lo: 0, hi: 0 },
        offset_den: one,
        value: V::default(),
    }
}

#[test]
fn split_integer_boundaries_match_core_exact_conversion() {
    // Given both signed extremes and values crossing the 64-bit split, when
    // either precision converts an exact scalar, then its bits match the core.
    let core_unit = g::parse_unit("1").unwrap();
    let one = c::RmUnitsglueI128 { lo: 1, hi: 0 };
    let zero = c::RmUnitsglueI128 { lo: 0, hi: 0 };
    let unit = unit::<f64>();
    let unit_f32 = self::unit::<f32>();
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
        let expected = g::Rational::new(n, 1)
            .and_then(|scalar| g::convert_exact(scalar, &core_unit, &core_unit));
        let input = c::RmUnitsglueRational {
            num: c::RmUnitsglueI128 {
                lo: u64::try_from(n & i128::from(u64::MAX)).unwrap(),
                hi: i64::try_from(n >> 64).unwrap(),
            },
            den: one,
        };
        for single_precision in [false, true] {
            let mut out = c::RmUnitsglueRational {
                num: zero,
                den: one,
            };
            let mut detail = c::fault_of(&g::Error::UnknownUnit { position: 3 }, &[]).detail();
            let code = if single_precision {
                // SAFETY: inputs and separate writable outputs live for the call.
                unsafe {
                    c::rm_unitsglue_convert_exact_f32(
                        &raw const input,
                        &raw const unit_f32,
                        &raw const unit_f32,
                        &raw mut out,
                        &raw mut detail,
                    )
                }
            } else {
                // SAFETY: inputs and separate writable outputs live for the call.
                unsafe {
                    c::rm_unitsglue_convert_exact(
                        &raw const input,
                        &raw const unit,
                        &raw const unit,
                        &raw mut out,
                        &raw mut detail,
                    )
                }
            };
            let (expected_code, expected_name) = if expected.is_ok() {
                (0, b"ok\0".as_slice())
            } else {
                (7, b"no_value\0".as_slice())
            };
            assert_eq!(code, expected_code, "n={n}, f32={single_precision}");
            assert_eq!(c::rm_unitsglue_error_kind(code), expected_code);
            // SAFETY: the exported helper returns a static zero-terminated name.
            let name = unsafe { CStr::from_ptr(c::rm_unitsglue_error_kind_name(code)) };
            assert_eq!(name.to_bytes_with_nul(), expected_name);
            if let Err(error) = expected {
                assert_eq!(
                    out,
                    c::RmUnitsglueRational {
                        num: zero,
                        den: one
                    }
                );
                assert_eq!(detail, c::fault_of(&error, &[]).detail());
                continue;
            }
            assert_eq!(out, c::RmUnitsglueRational::from(expected.unwrap()));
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
