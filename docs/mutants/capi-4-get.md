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

Validation results will be recorded after the mutation runs and project gate.
