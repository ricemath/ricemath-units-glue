Before: 1 mutant not caught; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:219`, `RmUnitsglueI128::get` | `|` to `^` | Shifting the sign-extended `hi` left by 64 clears its low 64 bits, while widening unsigned `lo` leaves its high 64 bits zero, so the operands have no common set bits and OR equals XOR for every input. |

No test can kill this equivalent mutant. The C caller regression test
`capi/tests/mutants_3_get.rs::signed_halves_and_denominator_boundaries_match_core`
checks both exported exact-conversion precisions against the core result,
including negative high halves, nonzero low halves, zero denominators, and
reducible and irreducible `i128::MIN` boundaries. It checks output preservation
on errors, exact return codes and kind names, and every detail field.

## Timeout analysis

| Location | Mutation | Loop termination |
|---|---|---|
| `capi/src/lib.rs:109`, `copy_text` | Delete `!` in `while !s.is_char_boundary(cut)` | The original loop decreases `cut` to a UTF-8 boundary in at most three iterations, but the mutation loops forever when it reaches zero because zero is always a character boundary and `saturating_sub(1)` stays zero. |

The mutated loop has no iteration limit; even empty text can hang it.
Production code is unchanged. Existing private tests
`copied_text_truncates_inside_first_multibyte_character` and
`copied_text_respects_exact_capacity_and_utf8_boundaries` already cover empty,
zero-capacity, short, exact-fit and multibyte text copies.

## Validation

Both full cargo-mutants 27.1.0 runs tested 75 mutations: 62 caught,
11 unviable, the one equivalent `get` survivor above, and the one
`copy_text` timeout above. The rerun included the new C ABI test.
The new test passes in 0.00 seconds.

The project gate passed every stage preceding the final XLL Wine harness,
including workspace tests, no_std tests, Clippy and C smoke tests.
It could not complete: wineserver attempted to create its server directory
under read-only `/run/user/1001/wine/`. Redirecting `XDG_RUNTIME_DIR` did not
resolve this environment restriction. A writable `XDG_CACHE_HOME` under
`target/` resolved an earlier staticcheck cache restriction.
The gate did not print `GATE GREEN`; the XLL Wine harness remains unverified.
