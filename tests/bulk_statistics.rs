//! Tests of `call_batch_stats`: statistics against a second pass over the stored results, chunks,
//! four threads with merge, groups, absent column, all rows failed, zero rows, plain call bits.
//! Criteria: 'Summary equals a second pass', 'Limits and histogram equal a second pass',
//! 'Each group has its summary', 'Chunks agree with one call', 'Four threads with merge',
//! 'Absent column and empty results', 'Plain call is unchanged'.

use ricemath_units_glue::bulk::{
    BulkError, BulkStatistics, CallError, Groups, Histogram, LimitCount, RunningSummary,
    STATUS_INVALID_INPUT, STATUS_OK, StatsCallError, call_batch, call_batch_stats,
    call_batch_stats_f32, merge_statistics,
};

const ROWS: usize = 1000;
const LIMITS: [f64; 2] = [3.0, 7.0];
const BINS: usize = 20;

/// Integer values (so limits and bin edges hit exactly); every 11th row is NaN (a failed row).
fn column() -> Vec<f64> {
    (0..ROWS)
        .map(|i| {
            if i % 11 == 5 {
                f64::NAN
            } else {
                f64::from(u32::try_from((i * 7) % 23).unwrap()) - 5.0
            }
        })
        .collect()
}

/// The identity conversion of unit 0 (the function `convert`, id 0).
fn inputs(v: &[f64]) -> (Vec<f64>, Vec<f64>) {
    (vec![0.0; v.len().min(1)], vec![0.0; v.len().min(1)])
}

fn stored(v: &[f64]) -> (Vec<f64>, Vec<i32>) {
    let (f, t) = inputs(v);
    let (mut out, mut st) = (vec![0.0; v.len()], vec![0; v.len()]);
    call_batch(0, &[v, &f, &t], &mut [&mut out], &mut st).unwrap();
    (out, st)
}

struct Reference {
    count: u64,
    failed: u64,
    mean: f64,
    std_dev: f64,
    min: (u64, f64),
    max: (u64, f64),
}

/// The second pass: sums over the stored results in two passes.
fn second_pass(out: &[f64], st: &[i32], first_row: u64) -> Reference {
    let good: Vec<(u64, f64)> = out
        .iter()
        .zip(st)
        .enumerate()
        .filter(|(_, (y, s))| **s == STATUS_OK && y.is_finite())
        .map(|(i, (y, _))| (first_row + u64::try_from(i).unwrap(), *y))
        .collect();
    let n = f64::from(u32::try_from(good.len()).unwrap());
    let mean = good.iter().map(|g| g.1).sum::<f64>() / n;
    let ss: f64 = good.iter().map(|g| (g.1 - mean) * (g.1 - mean)).sum();
    let mut min = good[0];
    let mut max = good[0];
    for g in &good {
        if g.1 < min.1 {
            min = *g;
        }
        if g.1 > max.1 {
            max = *g;
        }
    }
    Reference {
        count: good.len() as u64,
        failed: (out.len() - good.len()) as u64,
        mean,
        std_dev: (ss / (n - 1.0)).sqrt(),
        min,
        max,
    }
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-12 * (1.0 + b.abs())
}

fn check_summary(s: &RunningSummary, r: &Reference) {
    assert_eq!((s.count(), s.failed()), (r.count, r.failed));
    assert!(close(s.mean().unwrap(), r.mean));
    assert!(close(s.std_dev().unwrap(), r.std_dev));
    assert_eq!(s.min(), Some(r.min));
    assert_eq!(s.max(), Some(r.max));
}

#[test]
fn summary_equals_a_second_pass() {
    let v = column();
    let (out, st) = stored(&v);
    let (f, t) = inputs(&v);
    let mut s = RunningSummary::new();
    let mut stats = [Some(BulkStatistics {
        summary: Some(&mut s),
        ..Default::default()
    })];
    call_batch_stats(0, &[&v, &f, &t], None, None, ROWS, 0, &mut stats).unwrap();
    drop(stats);
    assert!(s.failed() > 0);
    check_summary(&s, &second_pass(&out, &st, 0));
    assert!(st.contains(&STATUS_INVALID_INPUT));
}

#[test]
fn limits_and_histogram_equal_a_second_pass() {
    let v = column();
    let (out, st) = stored(&v);
    let (f, t) = inputs(&v);
    let mut limits = LIMITS.map(LimitCount::new);
    let mut bins = [0_u64; BINS];
    let mut h = Histogram::new(-5.0, 15.0, &mut bins).unwrap();
    let mut stats = [Some(BulkStatistics {
        limits: &mut limits,
        histogram: Some(&mut h),
        ..Default::default()
    })];
    call_batch_stats(0, &[&v, &f, &t], None, None, ROWS, 0, &mut stats).unwrap();
    drop(stats);
    let good: Vec<f64> = out
        .iter()
        .zip(&st)
        .filter(|(_, s)| **s == STATUS_OK)
        .map(|(y, _)| *y)
        .collect();
    for l in &limits {
        let below = good.iter().filter(|y| **y < l.limit).count() as u64;
        assert_eq!((l.below, l.at_or_above), (below, good.len() as u64 - below));
    }
    assert!(good.iter().any(|y| *y == 3.0 || *y == 7.0));
    assert_eq!(h.below(), good.iter().filter(|y| **y < -5.0).count() as u64);
    assert_eq!(
        h.above(),
        good.iter().filter(|y| **y >= 15.0).count() as u64
    );
    for (i, c) in h.counts().iter().enumerate() {
        let lo = -5.0 + f64::from(u32::try_from(i).unwrap());
        let want = good.iter().filter(|y| **y >= lo && **y < lo + 1.0).count() as u64;
        assert_eq!(*c, want, "bin {i}");
    }
    assert!(h.counts().iter().sum::<u64>() > 0);
}

#[test]
fn each_group_has_its_summary() {
    let v = column();
    let (out, st) = stored(&v);
    let (f, t) = inputs(&v);
    let ids: Vec<u32> = (0..ROWS).map(|i| u32::try_from(i % 3).unwrap()).collect();
    let mut sums = [RunningSummary::new(); 3];
    let mut stats = [Some(BulkStatistics {
        groups: Some(Groups {
            ids: &ids,
            summaries: &mut sums,
        }),
        ..Default::default()
    })];
    call_batch_stats(0, &[&v, &f, &t], None, None, ROWS, 0, &mut stats).unwrap();
    drop(stats);
    for (g, s) in sums.iter().enumerate() {
        let (mut go, mut gs, mut rows) = (vec![], vec![], vec![]);
        for i in (g..ROWS).step_by(3) {
            go.push(out[i]);
            gs.push(st[i]);
            rows.push(i as u64);
        }
        let mut r = second_pass(&go, &gs, 0);
        // The row of an extreme value is its row in the whole column.
        r.min.0 = rows[usize::try_from(r.min.0).unwrap()];
        r.max.0 = rows[usize::try_from(r.max.0).unwrap()];
        check_summary(s, &r);
    }
}

#[test]
fn group_errors_are_found_before_any_write() {
    let v = column();
    let (f, t) = inputs(&v);
    let mut sums = [RunningSummary::new(); 2];
    let ids: Vec<u32> = vec![0, 2];
    let mut stats = [Some(BulkStatistics {
        groups: Some(Groups {
            ids: &ids,
            summaries: &mut sums,
        }),
        ..Default::default()
    })];
    let e = call_batch_stats(0, &[&v, &f, &t], None, None, ROWS, 0, &mut stats).unwrap_err();
    assert_eq!(
        e,
        StatsCallError::Statistics(BulkError::GroupOutOfRange { row: 1 })
    );
    drop(stats);
    assert_eq!(sums[0].count() + sums[0].failed(), 0);
    let e = call_batch_stats(0, &[&v, &f, &t], None, None, ROWS, 0, &mut [None, None]).unwrap_err();
    assert_eq!(e, StatsCallError::Call(CallError::OutputCount));
}

#[test]
fn chunks_agree_with_one_call() {
    let v = column();
    let (f, t) = inputs(&v);
    let mut whole = RunningSummary::new();
    let mut stats = [Some(BulkStatistics {
        summary: Some(&mut whole),
        ..Default::default()
    })];
    call_batch_stats(0, &[&v, &f, &t], None, None, ROWS, 0, &mut stats).unwrap();
    drop(stats);

    let mut parts = RunningSummary::new();
    let mut first = 0_u64;
    for chunk in v.chunks(77) {
        let mut stats = [Some(BulkStatistics {
            summary: Some(&mut parts),
            ..Default::default()
        })];
        call_batch_stats(
            0,
            &[chunk, &f, &t],
            None,
            None,
            chunk.len(),
            first,
            &mut stats,
        )
        .unwrap();
        first += chunk.len() as u64;
    }
    assert_eq!(
        parts, whole,
        "bits are equal when chunks are pushed in order"
    );
    let (row, value) = whole.max().unwrap();
    assert!(v[usize::try_from(row).unwrap()] == value);
}

#[test]
fn four_threads_with_merge() {
    let v = column();
    let (out, st) = stored(&v);
    let (f, t) = inputs(&v);
    let size = ROWS.div_ceil(4);
    let mut sums = [RunningSummary::new(); 4];
    let mut limit_sets = [[LimitCount::new(3.0)]; 4];
    let mut bin_sets = [[0_u64; BINS]; 4];
    let mut hists: Vec<Histogram<'_>> = bin_sets
        .iter_mut()
        .map(|b| Histogram::new(-5.0, 15.0, b).unwrap())
        .collect();
    std::thread::scope(|scope| {
        let work = sums
            .iter_mut()
            .zip(limit_sets.iter_mut())
            .zip(hists.iter_mut())
            .zip(v.chunks(size));
        for (k, (((s, l), h), chunk)) in work.enumerate() {
            let (f, t) = (&f, &t);
            scope.spawn(move || {
                let mut stats = [Some(BulkStatistics {
                    summary: Some(s),
                    limits: l,
                    histogram: Some(h),
                    groups: None,
                })];
                let first = (k * size) as u64;
                call_batch_stats(
                    0,
                    &[chunk, f, t],
                    None,
                    None,
                    chunk.len(),
                    first,
                    &mut stats,
                )
                .unwrap();
            });
        }
    });
    let mut total_sum = RunningSummary::new();
    let mut total_limit = [LimitCount::new(3.0)];
    let mut total_bins = [0_u64; BINS];
    let mut total_hist = Histogram::new(-5.0, 15.0, &mut total_bins).unwrap();
    let mut total = BulkStatistics {
        summary: Some(&mut total_sum),
        limits: &mut total_limit,
        histogram: Some(&mut total_hist),
        groups: None,
    };
    for ((mut part_sum, mut part_limit), part_hist) in
        sums.into_iter().zip(limit_sets).zip(hists.iter_mut())
    {
        let part = BulkStatistics {
            summary: Some(&mut part_sum),
            limits: &mut part_limit,
            histogram: Some(part_hist),
            groups: None,
        };
        merge_statistics(&mut total, &part).unwrap();
    }
    drop(total);
    check_summary(&total_sum, &second_pass(&out, &st, 0));
    let below = out
        .iter()
        .zip(&st)
        .filter(|(y, s)| **s == 0 && **y < 3.0)
        .count() as u64;
    assert_eq!(total_limit[0].below, below);
    let in_bins = total_hist.counts().iter().sum::<u64>();
    assert_eq!(
        in_bins + total_hist.below() + total_hist.above(),
        total_sum.count()
    );
    assert!(total_hist.above() > 0);
}

#[test]
fn merge_refuses_parts_that_do_not_fit() {
    let mut a = [LimitCount::new(1.0)];
    let mut b = [LimitCount::new(2.0)];
    let mut x = BulkStatistics {
        limits: &mut a,
        ..Default::default()
    };
    let y = BulkStatistics {
        limits: &mut b,
        ..Default::default()
    };
    assert_eq!(merge_statistics(&mut x, &y), Err(BulkError::LimitMismatch));
    let z = BulkStatistics::default();
    assert!(merge_statistics(&mut x, &z).is_err());
}

#[test]
fn absent_column_and_empty_results() {
    let (f, t) = (vec![0.0], vec![0.0]);
    // All rows failed.
    let v = vec![f64::NAN; 6];
    let mut s = RunningSummary::new();
    let mut stats = [Some(BulkStatistics {
        summary: Some(&mut s),
        ..Default::default()
    })];
    call_batch_stats(0, &[&v, &f, &t], None, None, 6, 0, &mut stats).unwrap();
    drop(stats);
    assert_eq!((s.count(), s.failed()), (0, 6));
    assert_eq!((s.min(), s.max(), s.mean()), (None, None, None));
    // Zero rows.
    let mut s = RunningSummary::new();
    let mut stats = [Some(BulkStatistics {
        summary: Some(&mut s),
        ..Default::default()
    })];
    call_batch_stats(0, &[&[], &f, &t], None, None, 0, 0, &mut stats).unwrap();
    drop(stats);
    assert_eq!((s.count(), s.failed(), s.min()), (0, 0, None));
    // f32 with an absent column.
    let mut s = RunningSummary::new();
    let mut stats = [Some(BulkStatistics {
        summary: Some(&mut s),
        ..Default::default()
    })];
    call_batch_stats_f32(
        0,
        &[&[1.5_f32, f32::NAN], &[0.0], &[0.0]],
        None,
        None,
        2,
        10,
        &mut stats,
    )
    .unwrap();
    drop(stats);
    assert_eq!((s.count(), s.failed(), s.max()), (1, 1, Some((10, 1.5))));
}

#[test]
fn plain_call_is_unchanged() {
    let v = column();
    let (out, st) = stored(&v);
    let (f, t) = inputs(&v);
    // The same call with no statistics part and with stored columns has the bits of `call_batch`.
    let (mut out2, mut st2) = (vec![0.0; ROWS], vec![0; ROWS]);
    let mut stats = [Some(BulkStatistics::default())];
    call_batch_stats(
        0,
        &[&v, &f, &t],
        Some(&mut [&mut out2]),
        Some(&mut st2),
        ROWS,
        0,
        &mut stats,
    )
    .unwrap();
    assert_eq!(st, st2);
    assert!(
        out.iter()
            .zip(&out2)
            .all(|(a, b)| a.to_bits() == b.to_bits())
    );
}
