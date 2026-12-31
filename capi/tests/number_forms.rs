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
