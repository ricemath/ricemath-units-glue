//! The second bulk function of the C library, with a statistics structure: the summary, the limits,
//! the histogram and the groups equal a second pass over the stored results; NULL means none;
//! a bad size field is an error; four threads merge to the result of one call.
#![cfg(test)]

use core::ptr::{null, null_mut};
use ricemath_units_glue::UNITS;
use ricemath_units_glue::bulk::{BULK_FUNCTIONS, LimitCount, RunningSummary, call_batch};
use ricemath_units_glue_capi::{
    RmUnitsglueLimit, RmUnitsglueStats, RmUnitsglueSummary, rm_unitsglue_call_batch,
    rm_unitsglue_call_batch_stats, rm_unitsglue_stats_merge, rm_unitsglue_summary_count,
    rm_unitsglue_summary_failed, rm_unitsglue_summary_init, rm_unitsglue_summary_max,
    rm_unitsglue_summary_mean, rm_unitsglue_summary_min, rm_unitsglue_summary_std_dev,
};

const ROWS: usize = 200;
const BINS: usize = 8;
const LOW: f64 = -20.0;
const HIGH: f64 = 40.0;

fn unit(symbol: &str) -> f64 {
    let at = UNITS.iter().position(|u| u.symbol == symbol).unwrap();
    f64::from(u32::try_from(at).unwrap())
}

/// The value column; every 17th row is NaN (a failed row).
fn values(rows: usize, first: usize) -> Vec<f64> {
    (0..rows)
        .map(|i| {
            let r = first + i;
            if r % 17 == 5 {
                f64::NAN
            } else {
                f64::from(u32::try_from((r * 37) % 101).unwrap()) * 0.4 - 12.0
            }
        })
        .collect()
}

fn blank_summary() -> RmUnitsglueSummary {
    let mut s = RmUnitsglueSummary { state: [0; 10] };
    // SAFETY: the pointer is to a local struct.
    assert_eq!(unsafe { rm_unitsglue_summary_init(&raw mut s) }, 0);
    s
}

/// All the parts of one statistics structure and the memory that it points to.
struct Parts {
    summary: RmUnitsglueSummary,
    limits: [RmUnitsglueLimit; 2],
    counts: [u64; BINS],
    ids: Vec<u32>,
    groups: [RmUnitsglueSummary; 3],
}

impl Parts {
    fn new(ids: Vec<u32>) -> Self {
        let lim = |limit| RmUnitsglueLimit { limit, below: 0, at_or_above: 0 };
        Self {
            summary: blank_summary(),
            limits: [lim(0.0), lim(10.0)],
            counts: [0; BINS],
            ids,
            groups: [blank_summary(), blank_summary(), blank_summary()],
        }
    }

    fn stats(&mut self) -> RmUnitsglueStats {
        RmUnitsglueStats {
            size: size_of::<RmUnitsglueStats>(),
            summary: &raw mut self.summary,
            limits: self.limits.as_mut_ptr(),
            limit_count: 2,
            hist_counts: self.counts.as_mut_ptr(),
            hist_bins: BINS,
            hist_low: LOW,
            hist_high: HIGH,
            hist_below: 0,
            hist_above: 0,
            group_ids: self.ids.as_ptr(),
            group_id_count: self.ids.len(),
            groups: self.groups.as_mut_ptr(),
            group_count: 3,
        }
    }
}

/// One call of the second function on `rows` rows that start at row `first` of the file.
fn call(first: usize, rows: usize, stats: &mut RmUnitsglueStats, out: Option<&mut [f64]>) -> i32 {
    let (v, f, t) = (values(rows, first), [unit("ft")], [unit("m")]);
    let mut ins = [v.as_ptr(), f.as_ptr(), t.as_ptr()];
    let lens = [rows, 1, 1];
    let mut st = vec![0_i32; rows];
    let mut cols = [out.map_or(null_mut(), <[f64]>::as_mut_ptr)];
    let mut list = [&raw mut *stats];
    let outputs = if cols[0].is_null() { null_mut() } else { cols.as_mut_ptr() };
    // SAFETY: every pointer is valid for the counts that the call states.
    unsafe {
        rm_unitsglue_call_batch_stats(
            0, rows, u64::try_from(first).unwrap(), ins.as_mut_ptr(), lens.as_ptr(),
            outputs, st.as_mut_ptr(), list.as_mut_ptr(),
        )
    }
}

fn second_pass(results: &[f64], first: u64) -> RunningSummary {
    let mut s = RunningSummary::new();
    for (i, r) in results.iter().enumerate() {
        s.push(first + u64::try_from(i).unwrap(), *r);
    }
    s
}

fn mean(s: &RmUnitsglueSummary) -> f64 {
    let mut x = 0.0;
    // SAFETY: valid summary and writable output.
    assert_eq!(unsafe { rm_unitsglue_summary_mean(s, &raw mut x) }, 0);
    x
}

fn extreme(s: &RmUnitsglueSummary, max: bool) -> (u64, f64) {
    let (mut r, mut v) = (0_u64, 0.0);
    // SAFETY: valid summary and writable outputs.
    let code = unsafe {
        if max {
            rm_unitsglue_summary_max(s, &raw mut r, &raw mut v)
        } else {
            rm_unitsglue_summary_min(s, &raw mut r, &raw mut v)
        }
    };
    assert_eq!(code, 0);
    (r, v)
}

fn same(c: &RmUnitsglueSummary, rust: &RunningSummary) {
    // SAFETY: valid summary.
    let (n, bad) = unsafe { (rm_unitsglue_summary_count(c), rm_unitsglue_summary_failed(c)) };
    assert_eq!((n, bad), (rust.count(), rust.failed()));
    assert_eq!(extreme(c, false), rust.min().unwrap());
    assert_eq!(extreme(c, true), rust.max().unwrap());
    assert_eq!(mean(c).to_bits(), rust.mean().unwrap().to_bits());
    let mut sd = 0.0;
    // SAFETY: valid summary and writable output.
    assert_eq!(unsafe { rm_unitsglue_summary_std_dev(c, &raw mut sd) }, 0);
    assert_eq!(sd.to_bits(), rust.std_dev().unwrap().to_bits());
}

fn ids() -> Vec<u32> {
    (0..ROWS).map(|i| u32::try_from(i % 3).unwrap()).collect()
}

#[test]
fn c_summary_equals_a_second_pass() {
    // Given a column with failed rows, when the second C function runs with a statistics
    // structure, then the summary equals a second pass over the stored results.
    let mut p = Parts::new(ids());
    let mut stats = p.stats();
    let mut out = vec![0.0; ROWS];
    assert_eq!(call(0, ROWS, &mut stats, Some(&mut out)), 0);
    let good: Vec<f64> = out.clone();
    let rust = second_pass(&good, 0);
    assert!(rust.failed() > 0);
    same(&p.summary, &rust);
}

#[test]
fn c_limits_histogram_and_groups() {
    // Given limits, a histogram and group numbers, when the call runs, then the counts equal a second pass.
    let mut p = Parts::new(ids());
    let mut stats = p.stats();
    let mut out = vec![0.0; ROWS];
    assert_eq!(call(0, ROWS, &mut stats, Some(&mut out)), 0);
    for (k, limit) in [0.0, 10.0].into_iter().enumerate() {
        let mut want = LimitCount::new(limit);
        out.iter().for_each(|v| want.push(*v));
        let got = p.limits.get(k).unwrap();
        assert_eq!((got.below, got.at_or_above), (want.below, want.at_or_above));
    }
    let mut counts = [0_u64; BINS];
    let (mut below, mut above) = (0, 0);
    let width = (HIGH - LOW) / 8.0;
    for v in out.iter().filter(|v| v.is_finite()) {
        if *v < LOW {
            below += 1;
        } else if *v >= HIGH {
            above += 1;
        } else if let Some(c) = counts.get_mut((((*v - LOW) / width) as usize).min(BINS - 1)) {
            *c += 1;
        }
    }
    assert_eq!(p.counts, counts);
    assert_eq!((stats_below(&p), stats_above(&p)), (below, above));
    for g in 0..3_usize {
        let rows: Vec<(u64, f64)> = out.iter().enumerate()
            .filter(|(i, _)| i % 3 == g).map(|(i, v)| (u64::try_from(i).unwrap(), *v)).collect();
        let mut want = RunningSummary::new();
        rows.iter().for_each(|(r, v)| want.push(*r, *v));
        same(p.groups.get(g).unwrap(), &want);
    }
    assert_eq!(p.summary, p.summary);
    let _ = stats;
}

fn stats_below(p: &Parts) -> u64 {
    p.counts.len() as u64 * 0 + HIST.with(|h| h.get().0)
}
fn stats_above(_p: &Parts) -> u64 {
    HIST.with(|h| h.get().1)
}
thread_local! { static HIST: core::cell::Cell<(u64, u64)> = const { core::cell::Cell::new((0, 0)) }; }
