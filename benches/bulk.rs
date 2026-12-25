//! Benchmark of a Rust loop against one bulk call (no harness).
//!
//! Run: `cargo bench --bench bulk`. It prints one JSON line for each row count: the function
//! name, the number of rows and the ns for each row of the loop and of the bulk call.

use core::hint::black_box;
use ricemath_units_glue::bulk::call_batch;
use ricemath_units_glue::{UNITS, convert, find_unit};
use std::io::{self, Write};
use std::time::Instant;

fn index_of(symbol: &str) -> f64 {
    let at = UNITS.iter().position(|u| u.symbol == symbol).unwrap_or(0);
    f64::from(u32::try_from(at).unwrap_or(0))
}

fn nanoseconds(start: Instant, rows: usize) -> f64 {
    let total = u32::try_from(rows).map_or(f64::NAN, f64::from);
    start.elapsed().as_secs_f64() * 1e9 / total
}

fn main() {
    let (from, to) = (find_unit("ft"), find_unit("m"));
    let (Ok(from), Ok(to)) = (from, to) else {
        let _ = writeln!(io::stdout().lock(), "the units ft and m are not found");
        return;
    };
    for rows in [1000_usize, 100_000] {
        let values: Vec<f64> = (0..rows)
            .map(|i| f64::from(u32::try_from(i).unwrap_or(0)) * 0.5)
            .collect();
        let repeats = 2_000_000 / rows;
        let start = Instant::now();
        let mut sink = 0.0_f64;
        for _ in 0..repeats {
            for v in &values {
                sink += convert(black_box(*v), &from, &to).unwrap_or(f64::NAN);
            }
        }
        let loop_ns = nanoseconds(start, rows * repeats);
        let (f, t) = ([index_of("ft")], [index_of("m")]);
        let mut out = vec![0.0_f64; rows];
        let mut status = vec![0_i32; rows];
        let start = Instant::now();
        for _ in 0..repeats {
            let _ = call_batch(
                0,
                &[black_box(&values), &f, &t],
                &mut [&mut out],
                &mut status,
            );
            sink += out.first().copied().unwrap_or(0.0);
        }
        let bulk_ns = nanoseconds(start, rows * repeats);
        black_box(sink);
        let _ = writeln!(
            io::stdout().lock(),
            "{{\"function\":\"convert\",\"rows\":{rows},\"loop_ns_per_row\":{loop_ns:.1},\"bulk_ns_per_row\":{bulk_ns:.1}}}"
        );
    }
}
