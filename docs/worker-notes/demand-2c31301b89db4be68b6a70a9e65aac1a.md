# R3-2 binding fresh checks
- Found: the C driver (test r3_2_*) already exists from an earlier attempt; report says Go (D5.8), wasm/Python records (D5.13), and the D5.3 1..10 matrix remain.
- Plan: add Go, wasm and Python fresh drivers in tests/sverif.rs, comparing with the same core lines/oracle digits; update report.md.
