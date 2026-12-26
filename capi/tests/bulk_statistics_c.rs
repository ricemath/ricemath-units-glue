//! The second bulk function of the C library, with a statistics structure: the summary, the limits,
//! the histogram and the groups equal a second pass over the stored results; NULL means none;
//! a bad size field is an error; four threads merge to the result of one call.
#![cfg(test)]

use core::ptr::{from_mut, from_ref, null_mut};
use ricemath_units_glue::UNITS;
use ricemath_units_glue::bulk::{LimitCount, RunningSummary, call_batch};
use ricemath_units_glue_capi::{
    RmUnitsglueLimit, RmUnitsglueStats, RmUnitsglueSummary, rm_unitsglue_call_batch,
    rm_unitsglue_call_batch_stats, rm_unitsglue_stats_merge, rm_unitsglue_summary_count,
    rm_unitsglue_summary_failed, rm_unitsglue_summary_init, rm_unitsglue_summary_max,
    rm_unitsglue_summary_mean, rm_unitsglue_summary_merge, rm_unitsglue_summary_min,
    rm_unitsglue_summary_std_dev,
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
        let lim = |limit| RmUnitsglueLimit {
            limit,
            below: 0,
            at_or_above: 0,
        };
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

fn count(s: &RmUnitsglueSummary) -> u64 {
    // SAFETY: a reference is a valid summary made by init.
    unsafe { rm_unitsglue_summary_count(from_ref(s)) }
}

fn failed(s: &RmUnitsglueSummary) -> u64 {
    // SAFETY: a reference is a valid summary made by init.
    unsafe { rm_unitsglue_summary_failed(from_ref(s)) }
}

fn merge(into: &mut RmUnitsglueStats, other: &RmUnitsglueStats) -> i32 {
    // SAFETY: both references are valid structures.
    unsafe { rm_unitsglue_stats_merge(from_mut(into), from_ref(other)) }
}

fn min_code(s: &RmUnitsglueSummary) -> i32 {
    let (mut r, mut v) = (0_u64, 0.0);
    // SAFETY: a valid summary and writable outputs.
    // SAFETY: a valid summary and writable outputs.
    unsafe { rm_unitsglue_summary_min(from_ref(s), &raw mut r, &raw mut v) }
}

/// The present function (`None`) or the second function with a structure (`Some`).
fn run(
    values: &[f64],
    first: usize,
    stats: Option<&mut RmUnitsglueStats>,
    out: Option<&mut [f64]>,
    codes: &mut [i32],
) -> i32 {
    let rows = values.len();
    let (f, t) = ([unit("ft")], [unit("m")]);
    let mut ins = [values.as_ptr(), f.as_ptr(), t.as_ptr()];
    let lens = [rows, 1, 1];
    let mut cols = [out.map_or(null_mut(), <[f64]>::as_mut_ptr)];
    let outputs = if cols[0].is_null() {
        null_mut()
    } else {
        cols.as_mut_ptr()
    };
    let mut list = [stats.map_or(null_mut(), from_mut)];
    let first = u64::try_from(first).unwrap();
    let list_ptr = if list[0].is_null() {
        null_mut()
    } else {
        list.as_mut_ptr()
    };
    // SAFETY: every pointer is valid for the counts that the call states.
    unsafe {
        rm_unitsglue_call_batch_stats(
            0,
            rows,
            first,
            ins.as_mut_ptr(),
            lens.as_ptr(),
            outputs,
            codes.as_mut_ptr(),
            list_ptr,
        )
    }
}

/// One call on `rows` rows that start at row `first` of the file.
fn call(first: usize, rows: usize, stats: &mut RmUnitsglueStats, out: Option<&mut [f64]>) -> i32 {
    let mut st = vec![0_i32; rows];
    run(&values(rows, first), first, Some(stats), out, &mut st)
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
    assert_eq!(
        // SAFETY: a valid summary and writable outputs.
        unsafe { rm_unitsglue_summary_mean(from_ref(s), &raw mut x) },
        0
    );
    x
}

fn extreme(s: &RmUnitsglueSummary, max: bool) -> (u64, f64) {
    let (mut r, mut v) = (0_u64, 0.0);
    // SAFETY: a valid summary and writable outputs.
    let code = if max {
        // SAFETY: a valid summary and writable outputs.
        unsafe { rm_unitsglue_summary_max(from_ref(s), &raw mut r, &raw mut v) }
    } else {
        // SAFETY: a valid summary and writable outputs.
        unsafe { rm_unitsglue_summary_min(from_ref(s), &raw mut r, &raw mut v) }
    };
    assert_eq!(code, 0);
    (r, v)
}

fn same(c: &RmUnitsglueSummary, rust: &RunningSummary) {
    let (n, bad) = (count(c), failed(c));
    assert_eq!((n, bad), (rust.count(), rust.failed()));
    assert_eq!(extreme(c, false), rust.min().unwrap());
    assert_eq!(extreme(c, true), rust.max().unwrap());
    assert_eq!(mean(c).to_bits(), rust.mean().unwrap().to_bits());
    let mut sd = 0.0;
    // SAFETY: valid summary and writable output.
    assert_eq!(
        // SAFETY: a valid summary and writable outputs.
        unsafe { rm_unitsglue_summary_std_dev(from_ref(c), &raw mut sd) },
        0
    );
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
        for v in &out {
            want.push(*v);
        }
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
        } else if let Some(c) = counts.get_mut(bin_of(*v - LOW, width)) {
            *c += 1;
        }
    }
    assert_eq!(p.counts, counts);
    assert_eq!((stats.hist_below, stats.hist_above), (below, above));
    for g in 0..3_usize {
        let rows: Vec<(u64, f64)> = out
            .iter()
            .enumerate()
            .filter(|(i, _)| i % 3 == g)
            .map(|(i, v)| (u64::try_from(i).unwrap(), *v))
            .collect();
        let mut want = RunningSummary::new();
        for (r, v) in &rows {
            want.push(*r, *v);
        }
        same(p.groups.get(g).unwrap(), &want);
    }
}

/// The present function `rm_unitsglue_call_batch`.
fn present(values: &[f64], out: &mut [f64], status: &mut [i32]) -> i32 {
    let rows = values.len();
    let (f, t) = ([unit("ft")], [unit("m")]);
    let mut ins = [values.as_ptr(), f.as_ptr(), t.as_ptr()];
    let lens = [rows, 1, 1];
    let mut cols = [out.as_mut_ptr()];
    // SAFETY: every pointer is valid for the counts that the call states.
    unsafe {
        rm_unitsglue_call_batch(
            0,
            rows,
            ins.as_mut_ptr(),
            lens.as_ptr(),
            cols.as_mut_ptr(),
            status.as_mut_ptr(),
        )
    }
}

#[test]
fn c_null_means_none() {
    // Given a NULL statistics pointer, when the second function runs, then status and result bits
    // equal those of the present function.
    let v = values(ROWS, 0);
    let (mut a, mut b) = (vec![0.0; ROWS], vec![1.0; ROWS]);
    let (mut sa, mut sb) = (vec![0_i32; ROWS], vec![9_i32; ROWS]);
    let ra = present(&v, &mut a, &mut sa);
    let rb = run(&v, 0, None, Some(&mut b), &mut sb);
    assert_eq!((ra, rb, &sa), (0, 0, &sb));
    let bits = |x: &[f64]| x.iter().map(|v| v.to_bits()).collect::<Vec<_>>();
    assert_eq!(bits(&a), bits(&b));
    // The present function gives the bits of the Rust core.
    let mut core = vec![0.0; ROWS];
    let mut cs = vec![0_i32; ROWS];
    call_batch(
        0,
        &[&v, &[unit("ft")], &[unit("m")]],
        &mut [&mut core],
        &mut cs,
    )
    .unwrap();
    assert_eq!(bits(&a), bits(&core));
}

#[test]
fn c_size_field_is_checked() {
    // Given a size field that is not valid, when the call runs, then it returns -6 and writes nothing.
    for bad in [
        0_usize,
        8,
        size_of::<RmUnitsglueStats>() - 8,
        size_of::<RmUnitsglueStats>() + 3,
        1 << 20,
    ] {
        let mut p = Parts::new(ids());
        let mut stats = p.stats();
        stats.size = bad;
        let mut out = vec![7.0; ROWS];
        assert_eq!(call(0, ROWS, &mut stats, Some(&mut out)), -6, "size {bad}");
        assert!(out.iter().all(|v| v.to_bits() == 7.0_f64.to_bits()));
        assert_eq!(count(&p.summary), 0);
        assert_eq!(p.counts, [0; BINS]);
        assert_eq!((stats.hist_below, stats.hist_above), (0, 0));
        assert!(p.limits.iter().all(|l| l.below == 0 && l.at_or_above == 0));
    }
    // A bigger valid size (a later version) is accepted.
    let mut p = Parts::new(ids());
    let mut stats = p.stats();
    stats.size = size_of::<RmUnitsglueStats>() + 8;
    assert_eq!(call(0, ROWS, &mut stats, None), 0);
}

#[test]
fn c_merge_of_four_threads() {
    // Given the rows over four threads with their first rows, when the structures are merged, then
    // the result agrees with one call and the row of the largest value is the row in the file.
    let mut whole = Parts::new(ids());
    let mut ws = whole.stats();
    assert_eq!(call(0, ROWS, &mut ws, None), 0);
    let quarter = ROWS / 4;
    let mut parts: Vec<Parts> = (0..4).map(|_| Parts::new(ids())).collect();
    let mut stats: Vec<RmUnitsglueStats> = parts.iter_mut().map(Parts::stats).collect();
    for (k, st) in stats.iter_mut().enumerate() {
        assert_eq!(call(k * quarter, quarter, st, None), 0);
    }
    let (head, tail) = stats.split_first_mut().unwrap();
    for other in tail.iter() {
        // SAFETY: both structures are valid.
        assert_eq!(merge(head, other), 0);
    }
    let first = parts.first().unwrap();
    assert_eq!(first.counts, whole.counts);
    assert_eq!(
        (head.hist_below, head.hist_above),
        (ws.hist_below, ws.hist_above)
    );
    for (a, b) in first.limits.iter().zip(whole.limits.iter()) {
        assert_eq!((a.below, a.at_or_above), (b.below, b.at_or_above));
    }
    let counts = |p: &Parts| (count(&p.summary), failed(&p.summary));
    assert_eq!(counts(first), counts(&whole));
    assert_eq!(extreme(&first.summary, true), extreme(&whole.summary, true));
    assert_eq!(
        extreme(&first.summary, false),
        extreme(&whole.summary, false)
    );
    assert!((mean(&first.summary) - mean(&whole.summary)).abs() < 1e-9);
    for (a, b) in first.groups.iter().zip(whole.groups.iter()) {
        assert_eq!(extreme(a, true), extreme(b, true));
    }
    // Different edges do not merge.
    let mut other = Parts::new(ids());
    let mut os = other.stats();
    os.hist_high = 41.0;
    // SAFETY: both structures are valid.
    assert_eq!(merge(head, &os), -7);
}

#[test]
fn c_chunks_continue_the_statistics() {
    // Given a file in two chunks and one structure, then the result equals one call.
    let mut whole = Parts::new(ids());
    let mut ws = whole.stats();
    assert_eq!(call(0, ROWS, &mut ws, None), 0);
    let mut p = Parts::new(ids());
    let mut st = p.stats();
    assert_eq!(call(0, 70, &mut st, None), 0);
    assert_eq!(call(70, ROWS - 70, &mut st, None), 0);
    assert_eq!(p.counts, whole.counts);
    assert_eq!(
        (st.hist_below, st.hist_above),
        (ws.hist_below, ws.hist_above)
    );
    assert_eq!(extreme(&p.summary, true), extreme(&whole.summary, true));
}

#[test]
fn c_empty_results_and_absent_column() {
    // Given zero rows, only failed rows, or an absent column, then the counts are correct.
    let mut p = Parts::new(ids());
    let mut st = p.stats();
    assert_eq!(call(0, 0, &mut st, None), 0);
    assert_eq!(count(&p.summary), 0);
    assert_eq!(min_code(&p.summary), -7);
    // Only failed rows: a NaN value column, no result column, no status.
    assert_eq!(run(&[f64::NAN; 5], 0, Some(&mut st), None, &mut [0; 5]), 0);
    assert_eq!((count(&p.summary), failed(&p.summary)), (0, 5));
    // An absent column with real rows: the count is right and no output is needed.
    let mut q = Parts::new(ids());
    let mut qs = q.stats();
    assert_eq!(call(0, ROWS, &mut qs, None), 0);
    let (n, bad) = (count(&q.summary), failed(&q.summary));
    assert_eq!(n + bad, ROWS as u64);
    assert!(bad > 0);
    // A group number that is too large is an error and nothing is recorded.
    let mut g = Parts::new(vec![9; ROWS]);
    let mut gs = g.stats();
    assert_eq!(call(0, ROWS, &mut gs, None), -7);
    assert_eq!(count(&g.summary), 0);
    assert_eq!(g.counts, [0; BINS]);
}

fn bin_of(offset: f64, width: f64) -> usize {
    (0..BINS)
        .rev()
        .find(|k| offset >= f64::from(u32::try_from(*k).unwrap()) * width)
        .unwrap_or(0)
}

#[test]
fn c_summary_merge_joins_two_summaries() {
    // Given two summaries over two halves of the rows, when rm_unitsglue_summary_merge runs, then
    // the counts and the extreme rows are those of one summary over all rows.
    let (mut a, mut b) = (blank_summary(), blank_summary());
    let out: Vec<f64> = values(ROWS, 0).iter().map(|v| v * 2.0).collect();
    let (left, right) = out.split_at(ROWS / 2);
    let rust_a = second_pass(left, 0);
    let rust_b = second_pass(right, u64::try_from(ROWS / 2).unwrap());
    let mut whole = second_pass(&out, 0);
    for (c, rust) in [(&mut a, &rust_a), (&mut b, &rust_b)] {
        // SAFETY: the summary is a valid block made by init; it is overwritten by a Rust copy.
        unsafe { from_mut(c).cast::<RunningSummary>().write(*rust) };
    }
    // SAFETY: both pointers are valid summaries.
    assert_eq!(merge_summary(from_mut(&mut a), &b), 0);
    assert_eq!((count(&a), failed(&a)), (whole.count(), whole.failed()));
    assert_eq!(extreme(&a, true), whole.max().unwrap());
    assert_eq!(extreme(&a, false), whole.min().unwrap());
    whole.reset();
    assert_eq!(whole.count(), 0);
    // SAFETY: a null pointer is refused.
    assert_eq!(merge_summary(null_mut(), &b), -5);
}

fn merge_summary(into: *mut RmUnitsglueSummary, other: &RmUnitsglueSummary) -> i32 {
    // SAFETY: `into` is a valid summary or null (refused); `other` is a valid summary.
    unsafe { rm_unitsglue_summary_merge(into, from_ref(other)) }
}

#[test]
fn c_sources_are_present() {
    // Given the finished change, then docs/pages/functions.md has a Sources line for each new C function.
    let page = std::fs::read_to_string(format!(
        "{}/../docs/pages/functions.md",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    for name in [
        "call_batch_stats",
        "stats_merge",
        "summary_init",
        "summary_merge",
        "summary_count",
        "summary_failed",
        "summary_mean",
        "summary_std_dev",
        "summary_min",
        "summary_max",
    ] {
        let head = format!("\n### `rm_unitsglue_{name}`\n");
        let section = page
            .split(&head)
            .nth(1)
            .unwrap()
            .split("\n#")
            .next()
            .unwrap();
        assert!(
            section.contains("\n- **Sources:**"),
            "no Sources line for {name}"
        );
    }
}
