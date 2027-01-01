I will reproduce the number-forms wasm failure with focused tests.
I will inspect the repository rules and wasm paths before changing code.
I will fix the cause within the task scope and rerun the relevant tests.
The full gate is reserved for merge tests by the task instructions.
The mw-test wrapper failed before execution because it passes --collect-only to Cargo; focused Cargo tests will reproduce the failure instead.
Reproduced language_parity: 6 passed, 1 failed; 45 unrelated documentation exceptions were removed. Restored those base rows and retained removal of the four implemented wasm exceptions.
The first restoration read was truncated by the command wrapper; restored through direct shell redirection and verified the file has no truncation marker. Language checker now reports 58 functions, 13 languages good; wasm release build and generator check pass.
