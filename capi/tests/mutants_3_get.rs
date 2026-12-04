//! C ABI coverage for disjoint halves of signed 128-bit integers.

use core::ffi::CStr;
use ricemath_units_glue as g;
use ricemath_units_glue_capi as c;

fn split(value: i128) -> c::RmUnitsglueI128 {
    let [
        l0,
        l1,
        l2,
        l3,
        l4,
        l5,
        l6,
        l7,
        h0,
        h1,
        h2,
        h3,
        h4,
        h5,
        h6,
        h7,
    ] = value.to_le_bytes();
    c::RmUnitsglueI128 {
        lo: u64::from_le_bytes([l0, l1, l2, l3, l4, l5, l6, l7]),
        hi: i64::from_le_bytes([h0, h1, h2, h3, h4, h5, h6, h7]),
    }
}

fn unit<V: Default>() -> c::RmUnitsglueUnitOf<V> {
    c::RmUnitsglueUnitOf {
        exponents: [0; 7],
        pi: 0,
        factor_num: split(1),
        factor_den: split(1),
        offset_num: split(0),
        offset_den: split(1),
        value: V::default(),
    }
}

#[test]
fn signed_halves_and_denominator_boundaries_match_core() {
    // Given signed halves and denominator boundaries, when either C export
    // converts an exact scalar, then status, detail and output match the core.
    let core_unit = g::parse_unit("1").unwrap();
    let unit = unit::<f64>();
    let unit_f32 = self::unit::<f32>();
    let cases = [
        (i128::MIN, i128::MIN),
        (i128::MIN, 2),
        (i128::MIN, -2),
        (0, i128::MIN),
        (1, i128::MIN),
        (-1, i128::MIN),
        (1, 0),
        (i128::MAX, -i128::MAX),
        ((1_i128 << 64) + 1, -(1_i128 << 64)),
        (-(1_i128 << 64) - 1, (1_i128 << 64) + 1),
        (i128::from(u64::MAX), -(1_i128 << 64) - 1),
    ];
    let clean = c::fault_of(
        &g::Error::DimensionMismatch {
            from: g::Dimension::new(0, 0, 0, 0, 0, 0, 0),
            to: g::Dimension::new(0, 0, 0, 0, 0, 0, 0),
        },
        &[],
    )
    .detail();
    assert_eq!(clean.code, 6);
    for (num, den) in cases {
        let expected = g::Rational::new(num, den)
            .and_then(|value| g::convert_exact(value, &core_unit, &core_unit));
        let input = c::RmUnitsglueRational {
            num: split(num),
            den: split(den),
        };
        let sentinel = c::RmUnitsglueRational {
            num: split(42),
            den: split(1),
        };
        for single_precision in [false, true] {
            let mut out = sentinel;
            let mut detail = clean;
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
            check_result(expected, sentinel, out, code, detail);
        }
    }
}

fn check_result(
    expected: Result<g::Rational, g::Error>,
    sentinel: c::RmUnitsglueRational,
    out: c::RmUnitsglueRational,
    code: i32,
    detail: c::RmUnitsglueErrorDetail,
) {
    let (expected_code, name) = match expected {
        Ok(value) => {
            assert_eq!(out, c::RmUnitsglueRational::from(value));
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
            (0, b"ok\0".as_slice())
        }
        Err(error) => {
            assert_eq!(out, sentinel);
            assert_eq!(detail, c::fault_of(&error, &[]).detail());
            assert!(matches!(
                error,
                g::Error::InvalidInput { .. } | g::Error::NoValue { .. }
            ));
            if matches!(error, g::Error::InvalidInput { .. }) {
                (1, b"invalid_input\0".as_slice())
            } else {
                (7, b"no_value\0".as_slice())
            }
        }
    };
    assert_eq!(code, expected_code);
    assert_eq!(c::rm_unitsglue_error_kind(code), expected_code);
    // SAFETY: the helper returns a static zero-terminated string.
    let actual_name = unsafe { CStr::from_ptr(c::rm_unitsglue_error_kind_name(code)) };
    assert_eq!(actual_name.to_bytes_with_nul(), name);
}
