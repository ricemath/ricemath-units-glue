Continue the retained mutation-test implementation from the supplied merged head.
Read the repository plan, provenance, C API documentation, and current mutation coverage.
Run focused C API tests and the declared gate to identify the retained failure.
Make only the authorized correction supported by the failure, then verify the gate again.
Confirmed retained equivalent-mutant proof and existing integer-half/UTF-8 tests; baseline gate is running before any XLL correction.
Focused C API suite passed all 33 tests; checking XLL clang-tidy directly while the baseline gate progresses through language checks.
Direct XLL clang-tidy passed without the retained size_t errors on this head/toolchain; no include correction is currently justified. Waiting for the full gate, particularly Wine loading.
