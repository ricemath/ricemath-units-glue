Plan: add C fn with stats struct in capi/src using Rust call_batch_stats; tests in capi/tests + docs. Starting by reading capi.
t1: read capi/gen; writing C stats fns in capi/src/lib.rs (opaque summary blob, stats struct w/ size first, copy-in/out limits+hist, -6 bad size, -7 bad part)
- 2026-12-26T12:23:09Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-34c4dd9887a74bbe90bcdbaf342fbff1.md.
t2: wrote C fns in capi/src/lib.rs, builds; next clippy, gen_capi, tests, docs
t3: C fns + capi/tests/bulk_statistics_c.rs pass (7). next: clippy tests, docs (functions.md Sources, bulk-data.md, facts json, CHANGELOG, c-api.md), gate pieces
t4: tests clippy-clean. next docs: functions.md, bulk-data.md, facts json, CHANGELOG, c-api.md; run python checks + bulk tests
t5: docs written; running cargo tests for docs/bulk/capi
t6: generators run, tests mostly green; checking failures + fmt
t7: workspace tests+clippy green; remaining: spec citations, header c99 check
t8: all done; final summary
