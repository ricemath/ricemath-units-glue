# Benchmarks of the bulk call

A bulk call converts a whole column with one call. A loop calls the plain function once for each
row. The table gives the time for each row, in ns, of the function `convert` (`ft` to `m`).

| Rows | Python loop | Bulk call (Rust) | Rust loop |
|---|---|---|---|
| 1000 | not measured (see below) | 17.6 ns | 892.8 ns |
| 100000 | not measured (see below) | 13.1 ns | 923.7 ns |

Command: `cargo bench --offline --bench bulk` (the file is `benches/bulk.rs`). It prints one JSON
line for each row count. The numbers above are from one run on one computer; they change with the
computer. The same numbers are in [bulk-facts.json](bulk-facts.json).

The Rust loop calls `convert` for each row, so it finds the exact conversion rule again for each
row. The bulk call finds it one time for the whole column.

The Python loop needs the built Python package. That package was not built for this run, which is
offline, so the Python loop has no number. No number is written for it.

## The C statistics call

`rm_unitsglue_call_batch` (the present C call) is not changed by the C statistics call
`rm_unitsglue_call_batch_stats`: its code is the same and it does not call the new function, so it is
not slower (the limit is 3 %). The new function has no timing here; no number is written for it.
