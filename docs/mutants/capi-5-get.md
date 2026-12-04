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

Validation: cargo-mutants 27.1.0 tested 75 mutants in the initial scan:
62 caught, 11 unviable, one MISSED (the equivalent `get` mutation above),
and one TIMEOUT (`copy_text` above), exiting 3. The scan used `-j 2`
instead of `-j 4` to honor the repository CPU limit.
The focused C API suite passed all 34 tests; each test finished within five
seconds. No production code or test files were changed.
The required repeat scan also tested 75 mutants in three minutes with the same
counts and the same MISSED and TIMEOUT locations (exit 3).

The declared gate was run with writable cache storage:
`XDG_CACHE_HOME="$PWD/target/task-cache" nice -n 10 tools/gate.sh`.
Workspace tests, host `no_std` tests, documentation, the microcontroller build,
Go checks, Perl tests, C checks, WebAssembly replay, Python binding tests,
MATLAB replay, Excel checks, and XLL cross build and lint passed.
The gate exited 1 at the XLL Wine harness: Wine attempted to create
`/run/user/1000/wine/server-fc02-13250f22` on a read-only filesystem.
Retrying the harness with writable `XDG_RUNTIME_DIR` and `TMPDIR` under
`target/` produced the same failure. Consequently this run did not reach
`GATE GREEN`; the XLL Wine harness still needs an environment with writable
Wine runtime storage. No gate step was disabled or changed.

Review follow-up: cargo-mutants 27.1.0 repeated the 75-mutant scan with
`CARGO_NET_OFFLINE=true nice -n 10 cargo mutants -p ricemath-units-glue-capi
-f capi/src/lib.rs --no-shuffle -j 2 -o target/mutants-capi-5`.
It again reported 62 caught, 11 unviable, the equivalent `get` MISSED and
the `copy_text` TIMEOUT (exit 3), with a 20-second automatic test timeout.
The focused C API suite again passed all 34 tests.
