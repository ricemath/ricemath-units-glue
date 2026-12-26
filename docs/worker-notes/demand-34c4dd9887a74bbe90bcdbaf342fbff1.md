Plan: add C fn with stats struct in capi/src using Rust call_batch_stats; tests in capi/tests + docs. Starting by reading capi.
t1: read capi/gen; writing C stats fns in capi/src/lib.rs (opaque summary blob, stats struct w/ size first, copy-in/out limits+hist, -6 bad size, -7 bad part)
