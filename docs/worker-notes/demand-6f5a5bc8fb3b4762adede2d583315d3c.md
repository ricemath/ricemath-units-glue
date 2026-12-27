I will reproduce the retained Python export failure and inspect the existing lint refactor.
I will preserve the public signatures and arithmetic order while correcting the smallest affected surface.
I will run the affected gate steps and Python binding tests; the full gate is excluded by the session budget rule.
The first reproduction needed the absent native library; building the C library and Rust replay outputs now. The export check omits **options from the stub while runtime introspection retains the original named keywords.
Reproduced test_exports failing at call_batch with the native library available. Updated its existing AST comparison to handle collected options and verify all seven preserved keyword names, kinds and defaults; running the complete ctypes package suite and Python lint/format checks.
The ctypes Python gate step now passes: 3178 passed, 1 skipped; Ruff lint and formatting pass. TypeScript checking, fixture MANIFEST verification and workspace all-target Clippy also pass. Finishing focused lint regression tests and diff review; the factory must run the full gate as instructed.
