//! C number forms follow the shared index and preserve caller output on failure.
use core::ptr::null_mut;
use ricemath_units_glue_capi::*;

#[test]
fn rounded_integer_forms_refuse_loss() {
    // Given 2^53 + 1, when rounded integer forms run, then they report an error.
    let mut out = 19.0;
    // SAFETY: the texts and output are valid; detail is optional.
    unsafe {
        let code = rm_unitsglue_convert_text_i64(
            9_007_199_254_740_993,
            b"m".as_ptr(),
            1,
            b"m".as_ptr(),
            1,
            &raw mut out,
            null_mut(),
        );
        assert_eq!(code & 255, RM_UNITSGLUE_INVALID_INPUT);
    }
    assert_eq!(out, 19.0);
}

type Unit = RmUnitsglueUnitOf<f64>;
fn unit(text: &str) -> Unit {
    let mut out = core::mem::MaybeUninit::uninit();
    // SAFETY: text is readable and out is writable; success initializes it.

    assert_eq!(
        // SAFETY: each non-null pointer refers to valid input or writable output.
        unsafe { rm_unitsglue_parse_unit(text.as_ptr(), text.len(), out.as_mut_ptr(), null_mut()) },
        0
    );
    // SAFETY: the successful parse initialized out.
    unsafe { out.assume_init() }
}

#[test]
fn every_index_form_has_a_binding_or_a_page_reason() {
    // Given the index, when coverage runs, then each form has a C declaration or a named reason.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let index = std::fs::read_to_string(root.join("docs/number-forms.tsv")).unwrap();
    let header = std::fs::read_to_string(root.join("capi/include/ricemath_unitsglue.h")).unwrap();
    let page = std::fs::read_to_string(root.join("docs/c-api.md")).unwrap();
    for line in index.lines().skip(1) {
        let cells: Vec<_> = line.split('\t').collect();
        for (column, suffix) in [(3, "f32"), (5, "ratio"), (6, "i64")] {
            if cells[column] == "-" {
                continue;
            }
            let name = format!("rm_unitsglue_{}_{suffix}", cells[1]);
            assert!(
                header.contains(&format!("{name}("))
                    || page.contains(&format!("Unavailable: `{name}` — ")),
                "{name}"
            );
        }
    }
}

#[test]
fn index_examples_match_plain_results_for_every_new_form() {
    // Given the index examples, when all scalar forms run, then they equal the plain result.
    let from = unit("degF");
    let to = unit("degC");
    let mut plain = -1.0;
    let mut got = -1.0;
    // SAFETY: all pointers refer to valid inputs and writable outputs.

    assert_eq!(
        // SAFETY: each non-null pointer refers to valid input or writable output.
        unsafe {
            rm_unitsglue_convert(
                32.0,
                &raw const from,
                &raw const to,
                &raw mut plain,
                null_mut(),
            )
        },
        RM_UNITSGLUE_INVALID_INPUT + 512
    );
    assert_eq!(
        // SAFETY: each non-null pointer refers to valid input or writable output.
        unsafe {
            rm_unitsglue_convert_ratio(
                RmRatio { num: 32, den: 1 },
                &raw const from,
                &raw const to,
                &raw mut got,
                null_mut(),
            )
        },
        RM_UNITSGLUE_INVALID_INPUT + 512
    );
    assert_eq!(got.to_bits(), plain.to_bits());
    assert_eq!(
        // SAFETY: each non-null pointer refers to valid input or writable output.
        unsafe {
            rm_unitsglue_convert_i64(32, &raw const from, &raw const to, &raw mut got, null_mut())
        },
        RM_UNITSGLUE_INVALID_INPUT + 512
    );
    assert_eq!(got.to_bits(), plain.to_bits());
    assert_eq!(
        // SAFETY: each non-null pointer refers to valid input or writable output.
        unsafe {
            rm_unitsglue_convert_text(
                1000.0,
                b"m".as_ptr(),
                1,
                b"km".as_ptr(),
                2,
                &raw mut plain,
                null_mut(),
            )
        },
        0
    );
    assert_eq!(
        // SAFETY: each non-null pointer refers to valid input or writable output.
        unsafe {
            rm_unitsglue_convert_text_ratio(
                RmRatio { num: 1000, den: 1 },
                b"m".as_ptr(),
                1,
                b"km".as_ptr(),
                2,
                &raw mut got,
                null_mut(),
            )
        },
        0
    );
    assert_eq!(got.to_bits(), plain.to_bits());
    assert_eq!(
        // SAFETY: each non-null pointer refers to valid input or writable output.
        unsafe {
            rm_unitsglue_convert_text_i64(
                1000,
                b"m".as_ptr(),
                1,
                b"km".as_ptr(),
                2,
                &raw mut got,
                null_mut(),
            )
        },
        0
    );
    assert_eq!(got.to_bits(), plain.to_bits());
}

#[test]
fn ratios_are_checked_and_errors_preserve_outputs_and_detail() {
    // Given invalid ratios and pointers, when called, then the output stays unchanged and detail names the failure.
    let m = unit("m");
    let mut out = 19.0;
    // SAFETY: the detail has integer and byte fields only; zero is valid.
    let mut detail: RmUnitsglueErrorDetail = unsafe { core::mem::zeroed() };
    // SAFETY: each non-null pointer is valid for its type and length.

    for value in [
        RmRatio { num: 1, den: 0 },
        RmRatio {
            num: 9_007_199_254_740_993,
            den: 1,
        },
        RmRatio {
            num: -9_007_199_254_740_993,
            den: -1,
        },
    ] {
        for code in [
            // SAFETY: each non-null pointer refers to valid input or writable output.
            unsafe {
                rm_unitsglue_convert_ratio(
                    value,
                    &raw const m,
                    &raw const m,
                    &raw mut out,
                    &raw mut detail,
                )
            },
            // SAFETY: each non-null pointer refers to valid input or writable output.
            unsafe {
                rm_unitsglue_convert_text_ratio(
                    value,
                    b"m".as_ptr(),
                    1,
                    b"m".as_ptr(),
                    1,
                    &raw mut out,
                    &raw mut detail,
                )
            },
        ] {
            assert_eq!(code, RM_UNITSGLUE_INVALID_INPUT + 256);
            assert_eq!(out, 19.0);
            assert_eq!(detail.code, code);
            assert_eq!(detail.field[0], core::ffi::c_char::from_ne_bytes(*b"v"));
        }
    }
}

#[test]
fn negative_denominators_int32_and_null_pointers() {
    // Given valid ratios, int32 values and null pointers, when called, then results and errors keep the C rules.
    let m = unit("m");
    let mut out = 19.0;
    // SAFETY: the detail has integer and byte fields only; zero is valid.
    let mut detail: RmUnitsglueErrorDetail = unsafe { core::mem::zeroed() };
    assert_eq!(
        // SAFETY: each non-null pointer refers to valid input or writable output.
        unsafe {
            rm_unitsglue_convert_i64(
                9_007_199_254_740_993,
                &raw const m,
                &raw const m,
                &raw mut out,
                null_mut(),
            )
        } & 255,
        RM_UNITSGLUE_INVALID_INPUT
    );
    assert_eq!(out, 19.0);
    assert_eq!(
        // SAFETY: each non-null pointer refers to valid input or writable output.
        unsafe {
            rm_unitsglue_convert_ratio(
                RmRatio { num: 1, den: -3 },
                &raw const m,
                &raw const m,
                &raw mut out,
                &raw mut detail,
            )
        },
        0
    );
    assert_eq!(out.to_bits(), (-1.0_f64 / 3.0).to_bits());
    assert_eq!(detail.code, 0);
    assert_eq!(detail.field, [0; 32]);
    assert_eq!(
        // SAFETY: each non-null pointer refers to valid input or writable output.
        unsafe {
            rm_unitsglue_convert_i64(
                i32::MAX.into(),
                &raw const m,
                &raw const m,
                &raw mut out,
                null_mut(),
            )
        },
        0
    );
    assert_eq!(out, f64::from(i32::MAX));
    assert_eq!(
        // SAFETY: each non-null pointer refers to valid input or writable output.
        unsafe {
            rm_unitsglue_convert_text_i64(
                1,
                core::ptr::null(),
                1,
                b"m".as_ptr(),
                1,
                &raw mut out,
                &raw mut detail,
            )
        } & 255,
        RM_UNITSGLUE_NULL_POINTER
    );
    assert_eq!(
        // SAFETY: each non-null pointer refers to valid input or writable output.
        unsafe {
            rm_unitsglue_convert_i64(1, &raw const m, &raw const m, null_mut(), &raw mut detail)
        } & 255,
        RM_UNITSGLUE_NULL_POINTER
    );
}

#[test]
fn native_f32_overflow_is_an_error_and_keeps_the_output() {
    // Given a result above the f32 range, when native f32 runs, then it fails and leaves output unchanged.
    let mut out = 19.0_f32;
    // SAFETY: the texts and output are valid; detail is optional.
    let code = unsafe {
        rm_unitsglue_convert_text_f32(
            f32::MAX,
            b"km".as_ptr(),
            2,
            b"m".as_ptr(),
            1,
            &raw mut out,
            null_mut(),
        )
    };
    assert_eq!(code & 255, RM_UNITSGLUE_NO_VALUE);
    assert_eq!(out, 19.0);
}
