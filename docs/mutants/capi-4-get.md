Before: 1 mutant not caught; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:219`, `RmUnitsglueI128::get` | Replace `\|` with `^` | Shifting the sign-extended high half left by 64 clears its low 64 bits, while widening unsigned `lo` leaves its high 64 bits zero, so no set bits overlap and OR equals XOR for every input. |

No failing test can distinguish this equivalent mutation. The regression test
`capi/tests/mutants_4_get.rs::independent_integer_halves_match_core` checks the
exported exact conversion with independently varied signed high and unsigned
low halves, including both signed extremes and the low-half sign bit.
It uses multiplication and addition to assemble the core input independently
of `get`, and compares the exact result, return code, kind, kind name, output
preservation on failure, and all detail fields with the core result.
Existing `mutants_2_get` and `mutants_3_get` tests cover both precisions.

## Timeout

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:109`, `copy_text` | Delete `!` | The original loop decreases `cut` to a UTF-8 boundary within at most three iterations, but the mutated loop can reach zero and then repeat forever because zero is a character boundary and `saturating_sub(1)` keeps it zero. |

The mutated loop has no iteration limit; empty input also hangs immediately.
Production code is unchanged. Existing private tests cover truncation inside
multibyte text, exact capacity, zero capacity, empty input and final nul bytes.

## Validation

Both cargo-mutants 27.1.0 sweeps each tested 75 mutations: 62 caught,
11 unviable, one equivalent `get` survivor listed above, and one `copy_text`
timeout listed above (exit status 3).
The runs use `-j 2` to honor the repository CPU limit.

`cargo test --offline --locked -j 2 --workspace` passed. The new test
finishes in 0.00 seconds; its focused Clippy check passed without exceptions.
A fresh cargo-mutants 27.1.0 sweep reproduced all 75 classifications:
62 caught, 11 unviable, the equivalent `get` survivor and the `copy_text`
timeout (exit status 3). The focused boundary test passed in 0.00 seconds.

The fresh `tools/gate.sh` run passed workspace tests, host `no_std` tests,
documentation, the microcontroller build, Go, Perl, C API, WebAssembly,
Python, MATLAB, Excel, and the Windows XLL cross-build and lint checks.
It exited 1 at Wine startup, before the harness could load the XLL:
`wineserver: mkdir /run/user/1000/wine/server-802-1520eb0: Read-only file system`.
Setting `XDG_RUNTIME_DIR` to a writable directory under `target/` for a
focused harness retry produced the same error. The retained review's
`LoadLibrary failed: 126` could therefore not be rechecked in this sandbox;
this run did not reach `GATE GREEN`.

The gate ran with `XDG_CACHE_HOME` under `target/` to keep cache writes
inside the checkout. Production code and generated fixtures are unchanged.
