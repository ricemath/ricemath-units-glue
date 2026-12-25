//! Tests of `call_batch`: bits equal to the plain call, bad rows, call errors, constant input.
//! Criteria: 'bad row', 'bits equal', 'call error before write', 'constant input'.

use ricemath_units_glue::bulk::{
    BULK_FUNCTIONS, CallError, STATUS_DIMENSION_MISMATCH, STATUS_INVALID_INPUT, STATUS_OK,
    STATUS_UNKNOWN_UNIT, call_batch, call_batch_f32, status_code,
};
use ricemath_units_glue::uncertain::{Measured, convert_u};
use ricemath_units_glue::{Float, UNITS, convert, factor_value};

const VALUES: [f64; 8] = [0.0, 1.0, -2.5, 0.1, 1234.5678, 1e-300, 1e300, 32.0];

fn index(i: usize) -> f64 {
    f64::from(u32::try_from(i).unwrap())
}

/// Rows: every value with every pair of units whose index is a multiple of 7 (small, all kinds).
fn rows() -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let (mut v, mut f, mut t) = (vec![], vec![], vec![]);
    for a in (0..UNITS.len()).step_by(7) {
        for b in 0..UNITS.len() {
            for x in VALUES {
                v.push(x);
                f.push(index(a));
                t.push(index(b));
            }
        }
    }
    (v, f, t)
}

fn unit_index(x: f64) -> usize {
    (0..UNITS.len())
        .find(|&i| index(i).to_bits() == x.to_bits())
        .unwrap()
}

fn same<T: Float>(a: T, b: T) -> bool {
    a.to_f64().to_bits() == b.to_f64().to_bits()
}

#[test]
fn bits_equal_convert_f64_and_f32() {
    let (v, f, t) = rows();
    let n = v.len();
    let mut out = vec![0.0_f64; n];
    let mut st = vec![0_i32; n];
    call_batch(0, &[&v, &f, &t], &mut [&mut out], &mut st).unwrap();
    let v32: Vec<f32> = v.iter().map(|x| <f32 as Float>::from_f64(*x)).collect();
    let f32s: Vec<f32> = f.iter().map(|x| <f32 as Float>::from_f64(*x)).collect();
    let t32: Vec<f32> = t.iter().map(|x| <f32 as Float>::from_f64(*x)).collect();
    let mut out32 = vec![0.0_f32; n];
    let mut st32 = vec![0_i32; n];
    call_batch_f32(0, &[&v32, &f32s, &t32], &mut [&mut out32], &mut st32).unwrap();
    let (mut ok, mut bad) = (0, 0);
    for i in 0..n {
        let (a, b) = (&UNITS[unit_index(f[i])].unit, &UNITS[unit_index(t[i])].unit);
        match convert::<f64>(v[i], a, b) {
            Ok(y) => {
                assert!(same(out[i], y), "row {i}");
                assert_eq!(st[i], STATUS_OK);
                ok += 1;
            }
            Err(e) => {
                assert!(out[i].is_nan());
                assert_eq!(st[i], status_code(&e));
                assert_ne!(st[i], 0);
                bad += 1;
            }
        }
        match convert::<f32>(v32[i], a, b) {
            Ok(y) => assert!(same(out32[i], y) && st32[i] == STATUS_OK, "row {i}"),
            Err(e) => assert!(out32[i].is_nan() && st32[i] == status_code(&e)),
        }
    }
    assert!(ok > 100 && bad > 100);
}

#[test]
fn bits_equal_convert_u_and_factor_value() {
    let (v, f, t) = rows();
    let n = v.len();
    let sd: Vec<f64> = (0..n)
        .map(|i| if i % 5 == 0 { 0.0 } else { 0.25 })
        .collect();
    let (mut a, mut b) = (vec![0.0; n], vec![0.0; n]);
    let mut st = vec![0_i32; n];
    call_batch(1, &[&v, &sd, &f, &t], &mut [&mut a, &mut b], &mut st).unwrap();
    for i in 0..n {
        let (x, y) = (&UNITS[unit_index(f[i])].unit, &UNITS[unit_index(t[i])].unit);
        match convert_u(Measured::new(v[i], sd[i]).unwrap(), x, y) {
            Ok(m) => {
                assert!(same(a[i], m.value()) && same(b[i], m.std_dev()), "row {i}");
                assert_eq!(st[i], 0);
            }
            Err(e) => assert!(a[i].is_nan() && b[i].is_nan() && st[i] == status_code(&e)),
        }
    }
    let ids: Vec<f64> = (0..UNITS.len()).map(index).collect();
    let (mut o, mut s) = (vec![0.0; ids.len()], vec![0_i32; ids.len()]);
    call_batch(2, &[&ids], &mut [&mut o], &mut s).unwrap();
    for (i, d) in UNITS.iter().enumerate() {
        match factor_value::<f64>(&d.unit) {
            Ok(y) => assert!(same(o[i], y) && s[i] == 0),
            Err(e) => assert!(o[i].is_nan() && s[i] == status_code(&e)),
        }
    }
}

#[test]
fn bad_row_gives_nan_and_a_code_and_others_are_plain() {
    // Unit 0 to itself is valid; row 1 has a NaN value; row 3 has a unit index outside the table.
    let v = [1.0, f64::NAN, 3.0, 4.0, f64::INFINITY];
    let f = [0.0, 0.0, 0.0, 0.0, 0.0];
    let t = [0.0, 0.0, 0.0, 9999.0, 0.0];
    let (mut o, mut s) = ([7.0; 5], [-1; 5]);
    call_batch(0, &[&v, &f, &t], &mut [&mut o], &mut s).unwrap();
    assert_eq!(
        s,
        [
            0,
            STATUS_INVALID_INPUT,
            0,
            STATUS_UNKNOWN_UNIT,
            STATUS_INVALID_INPUT
        ]
    );
    assert!(o[1].is_nan() && o[3].is_nan() && o[4].is_nan());
    assert_eq!(o[0].to_bits(), 1.0_f64.to_bits());
    assert_eq!(o[2].to_bits(), 3.0_f64.to_bits());
}

#[test]
fn dimension_mismatch_has_its_own_code() {
    let ids: Vec<f64> = (0..UNITS.len()).map(index).collect();
    let mismatch = (0..UNITS.len())
        .find(|&b| convert::<f64>(1.0, &UNITS[0].unit, &UNITS[b].unit).is_err())
        .unwrap();
    let (mut o, mut s) = ([0.0], [0]);
    call_batch(
        0,
        &[&[1.0], &[0.0], &[index(mismatch)]],
        &mut [&mut o],
        &mut s,
    )
    .unwrap();
    assert_eq!(s, [STATUS_DIMENSION_MISMATCH]);
    assert_ne!(ids.len(), 0);
}

#[test]
fn all_rows_bad_and_empty_column() {
    let (mut o, mut s) = ([0.0; 4], [0; 4]);
    call_batch(0, &[&[f64::NAN; 4], &[0.0], &[0.0]], &mut [&mut o], &mut s).unwrap();
    assert!(o.iter().all(|x| x.is_nan()));
    assert_eq!(s, [STATUS_INVALID_INPUT; 4]);
    let (mut o, mut s): ([f64; 0], [i32; 0]) = ([], []);
    assert_eq!(
        call_batch(0, &[&[], &[0.0], &[0.0]], &mut [&mut o], &mut s),
        Ok(())
    );
}

#[test]
fn call_error_writes_nothing() {
    let v = [1.0, 2.0, 3.0];
    let mark = 42.0;
    let try_call = |function: u32, inputs: &[&[f64]], outs: usize, rows: usize| {
        let (mut a, mut b) = ([mark; 3], [mark; 3]);
        let mut s = [-9_i32; 3];
        let r = {
            let mut cols: Vec<&mut [f64]> = vec![&mut a[..rows.min(3)], &mut b[..rows.min(3)]];
            cols.truncate(outs);
            call_batch(function, inputs, &mut cols, &mut s[..rows.min(3)])
        };
        assert!(
            a.iter()
                .chain(b.iter())
                .all(|x| x.to_bits() == mark.to_bits())
        );
        assert_eq!(s, [-9; 3]);
        r
    };
    assert_eq!(
        try_call(77, &[&v, &[0.0], &[0.0]], 1, 3),
        Err(CallError::UnknownFunction)
    );
    assert_eq!(try_call(0, &[&v, &[0.0]], 1, 3), Err(CallError::InputCount));
    assert_eq!(
        try_call(0, &[&v, &[0.0], &[0.0]], 2, 3),
        Err(CallError::OutputCount)
    );
    assert_eq!(
        try_call(0, &[&v, &[0.0, 1.0], &[0.0]], 1, 3),
        Err(CallError::Length)
    );
    assert_eq!(
        try_call(0, &[&v[..2], &[0.0], &[0.0]], 1, 3),
        Err(CallError::Length)
    );
    assert_eq!(
        try_call(0, &[&[], &[0.0], &[0.0]], 1, 3),
        Err(CallError::Length)
    );
}

#[test]
fn length_one_input_is_used_for_every_row() {
    let count = 6_usize;
    let n = u32::try_from(count).unwrap();
    let v: Vec<f64> = (0..n).map(|i| f64::from(i) * 1.5).collect();
    let (f, t) = (0.0, 0.0);
    let (mut a, mut s) = (vec![0.0; count], vec![0; count]);
    call_batch(0, &[&v, &[f], &[t]], &mut [&mut a], &mut s).unwrap();
    let full = vec![f; count];
    let (mut b, mut s2) = (vec![0.0; count], vec![0; count]);
    call_batch(0, &[&v, &full, &full], &mut [&mut b], &mut s2).unwrap();
    assert!(a.iter().zip(&b).all(|(x, y)| same(*x, *y)));
    assert_eq!(s, s2);
    // A length 1 value column too.
    let (mut c, mut s3) = ([0.0; 3], [0; 3]);
    call_batch(0, &[&[2.0], &[0.0], &[0.0]], &mut [&mut c], &mut s3).unwrap();
    assert_eq!(c, [2.0; 3]);
}

#[test]
fn table_has_ids_in_order() {
    for (i, f) in BULK_FUNCTIONS.iter().enumerate() {
        assert_eq!(usize::try_from(f.id).unwrap(), i);
        assert!(!f.inputs.is_empty() && !f.outputs.is_empty());
    }
}
