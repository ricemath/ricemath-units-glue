Previously uncaught: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:219`, `RmUnitsglueI128::get` | Replace `\|` with `^` | `(i128::from(self.hi) << 64)` has its lower 64 bits clear and `i128::from(self.lo)` has its upper 64 bits clear because `lo` is `u64`, so the operands have no common set bits and OR equals XOR for every possible input, including negative `hi`. |

No new test can distinguish this equivalent mutant from the original code.
The existing `capi/tests/mutants_6_get.rs` test
`i128_halves_sign_and_extremes_round_trip` already checks independently varied
signed high and unsigned low halves through the exported exact-conversion API,
including signed extremes, against the Rust core. Its assertions cover the
exact output, return code, kind, kind name, and complete error detail.

| Timeout location | Mutation | Loop termination |
|---|---|---|
| `capi/src/lib.rs:109`, `copy_text` | Delete `!` from `while !s.is_char_boundary(cut)` | The original loop decreases `cut` until a UTF-8 boundary (at worst zero), but the mutation has no iteration limit and can remain at zero forever because `s.is_char_boundary(0)` is true and `0.saturating_sub(1)` remains zero. |

The existing unit tests `copied_text_truncates_inside_first_multibyte_character`
and `copied_text_respects_exact_capacity_and_utf8_boundaries` cover zero capacity,
short capacity, exact capacity, a final nul, and cuts inside UTF-8 characters.
The timeout mutation is left unchanged as required; it does not indicate a fault
in the original loop.
