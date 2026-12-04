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

The recorded and current cargo-mutants 27.1.0 sweeps each tested 75 mutations: 62 caught,
11 unviable, one equivalent `get` survivor listed above, and one `copy_text`
timeout listed above (exit status 3).
The runs use `-j 2` to honor the repository CPU limit. The current sweep
finished in three minutes with the same classifications and an automatic
20-second test timeout; its only MISSED and TIMEOUT entries are listed above.

The current `cargo test --offline --locked -j 2 -p ricemath-units-glue-capi
--test mutants_4_get` run passed; `independent_integer_halves_match_core`
finished in 0.00 seconds. Workspace tests, host `no_std` tests, documentation,
and all available language-port checks passed in the current gate run.

The current `XDG_CACHE_HOME="$PWD/target/task-cache" nice -n 10 tools/gate.sh`
run exited 0 and ended with `GATE GREEN`. Go lint reported `0 issues`, so the
retained parallel golangci-lint lock failure did not reproduce. The gate
skipped the XLL build, lint and Wine harness because the Rust target
`x86_64-pc-windows-gnu` is not installed. Consequently, this green run does
not recheck the retained Wine `LoadLibrary failed: 126` finding or the earlier
sandbox failure to create Wine runtime storage.

Production code and generated fixtures are unchanged. No test or gate step
was disabled or modified.
