Previously uncaught: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:219`, `RmUnitsglueI128::get` | `|` to `^` | The signed high half shifted left by 64 has zero low bits, and the zero-extended `u64` low half has zero high bits, so the operands never overlap and OR equals XOR for every input. |

`capi/tests/mutants_2_get.rs::split_integer_boundaries_match_core_exact_conversion`
checks the exported exact-conversion functions for both precisions against the
core result at signed extremes, zero, and both sides of the 64-bit split;
an equivalent mutant must also pass these checks.

| Timeout location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:109`, `copy_text` | Delete `!` in `while !s.is_char_boundary(cut)` | There is no iteration limit: ASCII or empty input reaches `cut == 0`, where saturating subtraction stays at zero and zero is always a character boundary, so the mutated loop never stops. |

The unchanged loop stops after at most its initial `cut` decrements because zero
is a UTF-8 boundary. The new private test
`tests::copied_text_truncates_inside_first_multibyte_character` starts at a
non-boundary, so the timeout mutation exits immediately and fails its byte
comparison rather than hanging. Existing ASCII tests can still time out under
the mutation. Production code is unchanged; the unbounded loop exists only in
the mutated version.

Validation results will be recorded after the mutation runs and project gate.
