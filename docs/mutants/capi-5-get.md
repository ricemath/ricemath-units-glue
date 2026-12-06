Previously uncaught: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:219`, `RmUnitsglueI128::get` | Replace `\|` with `^` | `(i128::from(self.hi) << 64)` has its lower 64 bits clear and `i128::from(self.lo)` has its upper 64 bits clear because `lo` is `u64`, so the operands have no common set bits and OR equals XOR for every possible input, including negative `hi`. |

No new test can distinguish this equivalent mutant from the original code.
The existing `capi/tests/mutants_4_get.rs` test
`independent_integer_halves_match_core` already checks independently varied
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

Current review verification:

The retained `RmUnitsglueI128::get` survivor is equivalent for every input,
so no additional test is needed to distinguish it. The `copy_text` timeout
mutation can loop forever at zero; its production loop remains unchanged.

`nice -n 10 cargo test --offline --locked -j 2
-p ricemath-units-glue-capi` passed all 33 tests. The slowest test binary
finished in 0.14 seconds.

Direct XLL clang-tidy passed on the supplied merged head without the retained
`misc-include-cleaner` findings. No XLL include or lint configuration change
was needed for that check.

The initial gate and mutation rerun encountered `No space left on device`
in the shared temporary filesystem. Both checks were restarted with `TMPDIR`
under `target/` on the checkout filesystem. The gate retry also places
`XDG_CACHE_HOME` and `GOCACHE` under `target/`. These are invocation settings;
the gate and its checks are unchanged.

The retry with cargo-mutants 27.1.0 tested all 75 mutants in 11 minutes:
62 caught, 11 unviable, one MISSED (the equivalent `get` mutation above),
and one TIMEOUT (`copy_text` above), exiting 3. The command used
`CARGO_NET_OFFLINE=true`, `nice -n 10`, `-j 2`, and output directory
`target/mutants-capi-5-retry` to respect the repository CPU limit.
