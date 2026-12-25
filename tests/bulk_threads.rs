//! Criterion 'four threads': parts on four threads equal one call, bit for bit.

use ricemath_units_glue::UNITS;
use ricemath_units_glue::bulk::call_batch;

#[test]
fn four_threads_equal_one_call() {
    let n = 4001_u32;
    let count = usize::try_from(n).unwrap();
    let units = u32::try_from(UNITS.len()).unwrap();
    let v: Vec<f64> = (0..n).map(|i| f64::from(i) * 0.37 - 100.0).collect();
    let f: Vec<f64> = (0..n).map(|i| f64::from(i % units)).collect();
    let t: Vec<f64> = (0..n).map(|i| f64::from((i / 3) % units)).collect();
    let (mut whole, mut ws) = (vec![0.0; count], vec![0; count]);
    call_batch(0, &[&v, &f, &t], &mut [&mut whole], &mut ws).unwrap();

    let (mut parts, mut ps) = (vec![0.0; count], vec![0; count]);
    let size = (count).div_ceil(4);
    std::thread::scope(|scope| {
        let chunks = parts.chunks_mut(size).zip(ps.chunks_mut(size));
        for (k, (out, st)) in chunks.enumerate() {
            let (v, f, t) = (&v[k * size..], &f[k * size..], &t[k * size..]);
            scope.spawn(move || {
                let m = out.len();
                call_batch(0, &[&v[..m], &f[..m], &t[..m]], &mut [out], st).unwrap();
            });
        }
    });
    assert_eq!(ws, ps);
    assert!(
        whole
            .iter()
            .zip(&parts)
            .all(|(a, b)| a.to_bits() == b.to_bits())
    );
    assert!(ws.iter().any(|s| *s != 0) && ws.contains(&0));
}
