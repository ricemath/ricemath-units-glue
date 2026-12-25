//! The C calls of a value with its standard deviation, through the C library.
use ricemath_units_glue_capi::RmUnitsglueErrorDetail;
use ricemath_units_glue_capi::uncertain::{
    RmMeasured, RmMeasuredF32, rm_unitsglue_convert_text_u, rm_unitsglue_convert_text_u_f32,
};

fn call(v: f64, s: f64, from: &str, to: &str, d: &mut RmUnitsglueErrorDetail) -> (i32, RmMeasured) {
    let mut out = RmMeasured {
        value: -1.0,
        std_dev: -1.0,
    };
    // SAFETY: every pointer is valid for its length or type; `d` is writable.
    let code = unsafe {
        rm_unitsglue_convert_text_u(
            v,
            s,
            from.as_ptr(),
            from.len(),
            to.as_ptr(),
            to.len(),
            &raw mut out,
            d,
        )
    };
    (code, out)
}

#[test]
fn degf_to_degc_through_c() {
    // Given 68 degF with std_dev 1.8, when converted to degC, then 20 with std_dev 1.
    let mut d = unsafe_zero();
    let (code, out) = call(68.0, 1.8, "degF", "degC", &mut d);
    assert_eq!(code, 0);
    assert!((out.value - 20.0).abs() < 1e-12 && (out.std_dev - 1.0).abs() < 1e-12);
}

#[test]
fn std_dev_zero_keeps_plain_value() {
    let mut d = unsafe_zero();
    let (code, out) = call(68.0, 0.0, "degF", "degC", &mut d);
    let plain = ricemath_units_glue::convert_text(68.0_f64, "degF", "degC").unwrap();
    assert_eq!(
        (code, out.value.to_bits(), out.std_dev.to_bits()),
        (0, plain.to_bits(), 0)
    );
}

#[test]
fn bad_std_dev_names_std_dev_and_leaves_out() {
    let mut d = unsafe_zero();
    for bad in [-1.0, f64::INFINITY, f64::NAN] {
        let (code, out) = call(1.0, bad, "m", "m", &mut d);
        assert_eq!(code, 1 + 256 * 2);
        assert_eq!((out.value, out.std_dev), (-1.0, -1.0));
        let name: Vec<u8> = d
            .field
            .iter()
            .take_while(|c| **c != 0)
            .map(|c| c.to_ne_bytes()[0])
            .collect();
        assert_eq!(name, b"std_dev");
    }
}

#[test]
fn overflow_and_f32() {
    let mut d = unsafe_zero();
    let (code, _) = call(1.0, f64::MAX / 10.0, "km", "m", &mut d);
    assert_eq!(code, 1 + 256 * 2);
    let mut out = RmMeasuredF32 {
        value: 0.0,
        std_dev: 0.0,
    };
    let (f, t) = ("km", "m");
    // SAFETY: every pointer is valid for its length or type; `detail` is null.
    let code = unsafe {
        rm_unitsglue_convert_text_u_f32(
            2.0,
            0.5,
            f.as_ptr(),
            f.len(),
            t.as_ptr(),
            t.len(),
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!((code, out.value, out.std_dev), (0, 2000.0, 500.0));
}

fn unsafe_zero() -> RmUnitsglueErrorDetail {
    // SAFETY: the detail struct is plain integers and arrays; all zero is valid.
    unsafe { core::mem::zeroed() }
}
