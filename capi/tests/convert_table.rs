//! `rm_unitsglue_convert_table` in C form: the worked examples, the bits of the Rust result,
//! a null pointer, a bad target unit and the empty table. Both float types.
#![cfg(test)]

use core::ptr::{null, null_mut};
use ricemath_units_glue::whole_task::convert_table;
use ricemath_units_glue_capi::{
    RM_UNITSGLUE_DIMENSION_MISMATCH, RM_UNITSGLUE_NULL_POINTER, RM_UNITSGLUE_UNKNOWN_UNIT,
    RmUnitsglueErrorDetail, RmUnitsglueTableSummary, rm_unitsglue_convert_table,
    rm_unitsglue_convert_table_f32,
};

fn zero_detail() -> RmUnitsglueErrorDetail {
    // SAFETY: the detail struct has only integer, float and byte fields; all zero is valid.
    unsafe { core::mem::zeroed() }
}

struct Run {
    code: i32,
    out: Vec<f64>,
    status: Vec<i32>,
    summary: RmUnitsglueTableSummary,
    detail: RmUnitsglueErrorDetail,
}

fn call(values: &[f64], from: &[&str], to: &str) -> Run {
    let ptrs: Vec<*const u8> = from.iter().map(|t| t.as_ptr()).collect();
    let lens: Vec<usize> = from.iter().map(|t| t.len()).collect();
    let mut out = vec![0.0_f64; values.len()];
    let mut status = vec![-1_i32; values.len()];
    let mut summary = RmUnitsglueTableSummary {
        converted: 99,
        failed: 99,
        first_failed: 99,
        has_first_failed: 99,
        dimension: [99; 7],
    };
    let mut detail = zero_detail();
    // SAFETY: every pointer is valid for the stated length; `detail` is writable.
    let code = unsafe {
        rm_unitsglue_convert_table(
            values.as_ptr(),
            values.len(),
            ptrs.as_ptr(),
            lens.as_ptr(),
            to.as_ptr(),
            to.len(),
            out.as_mut_ptr(),
            status.as_mut_ptr(),
            &raw mut summary,
            &raw mut detail,
        )
    };
    Run {
        code,
        out,
        status,
        summary,
        detail,
    }
}

fn rust(values: &[f64], from: &[&str], to: &str) -> (Vec<f64>, usize, usize, Option<usize>) {
    let mut out = vec![0.0; values.len()];
    let mut errors = vec![None; values.len()];
    let s = convert_table(values, from, to, &mut out, &mut errors).unwrap();
    (out, s.converted, s.failed, s.first_failed)
}

fn same_bits(a: &[f64], b: &[f64]) {
    let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    assert_eq!(bits(a), bits(b));
}

#[test]
fn first_example_converts_three_rows() {
    // Given 12 in, 3 ft and 250 cm, when the table goes to m, then 3 rows are converted.
    let r = call(&[12.0, 3.0, 250.0], &["in", "ft", "cm"], "m");
    assert_eq!(r.code, 0);
    for (got, want) in r.out.iter().zip([0.3048, 0.9144, 2.5]) {
        assert!((got - want).abs() <= 1e-9 * want);
    }
    assert_eq!((r.summary.converted, r.summary.failed), (3, 0));
    assert_eq!((r.summary.has_first_failed, r.summary.first_failed), (0, 0));
    assert_eq!(r.summary.dimension, [0, 1, 0, 0, 0, 0, 0]);
    assert_eq!(r.status, [0, 0, 0]);
    assert_eq!(r.detail, zero_detail());
}

#[test]
fn second_example_has_two_failed_rows() {
    // Given a table with a bad row, then NaN and the error kind stand in the bad rows.
    let r = call(&[68.0, 1.0, 2.0, 300.0], &["degF", "kg", "xyz", "K"], "K");
    assert_eq!(r.code, 0);
    assert!((r.out[0] - 293.15).abs() <= 1e-9 * 293.15);
    assert!(r.out[1].is_nan() && r.out[2].is_nan());
    assert!((r.out[3] - 300.0).abs() <= 1e-9 * 300.0);
    assert_eq!(
        r.status,
        [
            0,
            RM_UNITSGLUE_DIMENSION_MISMATCH,
            RM_UNITSGLUE_UNKNOWN_UNIT,
            0
        ]
    );
    assert_eq!((r.summary.converted, r.summary.failed), (2, 2));
    assert_eq!((r.summary.has_first_failed, r.summary.first_failed), (1, 1));
}

#[test]
fn bits_equal_the_rust_result() {
    // Given each worked example, then C and Rust give the same bits.
    let cases: [(&[f64], &[&str], &str); 2] = [
        (&[12.0, 3.0, 250.0], &["in", "ft", "cm"], "m"),
        (&[68.0, 1.0, 2.0, 300.0], &["degF", "kg", "xyz", "K"], "K"),
    ];
    for (v, f, t) in cases {
        let r = call(v, f, t);
        let (out, converted, failed, first) = rust(v, f, t);
        same_bits(&r.out, &out);
        assert_eq!((r.summary.converted, r.summary.failed), (converted, failed));
        assert_eq!(
            (r.summary.has_first_failed == 1).then_some(r.summary.first_failed),
            first
        );
    }
}

#[test]
fn f32_twin_agrees_with_the_f64_call() {
    let values = [12.0_f32];
    let ptrs = ["in".as_ptr()];
    let lens = [2_usize];
    let (mut out, mut status) = ([0.0_f32], [-1_i32]);
    let mut summary = RmUnitsglueTableSummary {
        converted: 0,
        failed: 0,
        first_failed: 0,
        has_first_failed: 0,
        dimension: [0; 7],
    };
    // SAFETY: every pointer is valid for one row.
    let code = unsafe {
        rm_unitsglue_convert_table_f32(
            values.as_ptr(),
            1,
            ptrs.as_ptr(),
            lens.as_ptr(),
            "m".as_ptr(),
            1,
            out.as_mut_ptr(),
            status.as_mut_ptr(),
            &raw mut summary,
            null_mut(),
        )
    };
    assert_eq!((code, status[0], summary.converted), (0, 0, 1));
    assert!((f64::from(out[0]) - 0.3048).abs() < 1e-6);
}

#[test]
fn not_finite_value_is_a_row_error() {
    // Given NaN and infinity, then each row fails with InvalidInput and nothing panics.
    let r = call(&[f64::NAN, f64::INFINITY], &["m", "m"], "ft");
    assert_eq!(r.code, 0);
    assert_eq!(r.status, [1, 1]);
    assert_eq!((r.summary.failed, r.summary.first_failed), (2, 0));
}

#[test]
fn bad_target_unit_names_nothing_and_leaves_outputs() {
    let r = call(&[1.0], &["m"], "xyz");
    assert_eq!(r.code & 255, RM_UNITSGLUE_UNKNOWN_UNIT);
    assert_eq!((r.out[0], r.status[0], r.summary.converted), (0.0, -1, 99));
    assert_ne!(r.detail.code, 0);
}

#[test]
fn empty_table_is_correct() {
    let r = call(&[], &[], "m");
    assert_eq!(r.code, 0);
    assert_eq!((r.summary.converted, r.summary.failed), (0, 0));
}

#[test]
fn a_null_pointer_is_refused_with_its_position() {
    // Given a null `values`, then the code is NULL_POINTER at position 0 and the field is named.
    let (ptrs, lens) = ([b"m".as_ptr()], [1_usize]);
    let (mut out, mut status) = ([0.0_f64], [0_i32]);
    let mut summary = RmUnitsglueTableSummary {
        converted: 0,
        failed: 0,
        first_failed: 0,
        has_first_failed: 0,
        dimension: [0; 7],
    };
    let mut detail = zero_detail();
    // SAFETY: the null pointer is the point of the test; the others are valid.
    let code = unsafe {
        rm_unitsglue_convert_table(
            null(),
            1,
            ptrs.as_ptr(),
            lens.as_ptr(),
            b"m".as_ptr(),
            1,
            out.as_mut_ptr(),
            status.as_mut_ptr(),
            &raw mut summary,
            &raw mut detail,
        )
    };
    assert_eq!(code, 256 + RM_UNITSGLUE_NULL_POINTER);
    let field: Vec<u8> = detail
        .field
        .iter()
        .take_while(|c| **c != 0)
        .map(|c| c.to_ne_bytes()[0])
        .collect();
    assert_eq!(field, b"values");
    // A null row text is also refused.
    let nulls: [*const u8; 1] = [null()];
    // SAFETY: the row text is null on purpose; the others are valid.
    let code = unsafe {
        rm_unitsglue_convert_table(
            [1.0].as_ptr(),
            1,
            nulls.as_ptr(),
            lens.as_ptr(),
            b"m".as_ptr(),
            1,
            out.as_mut_ptr(),
            status.as_mut_ptr(),
            &raw mut summary,
            null_mut(),
        )
    };
    assert_eq!(code & 255, 1);
    assert_eq!(code >> 8, 3);
}
