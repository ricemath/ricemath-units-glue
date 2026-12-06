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

`nice -n 10 cargo test --offline --locked -j 2
-p ricemath-units-glue-capi` passed all 33 tests. The slowest test binary
finished in 0.14 seconds. No additional test can distinguish the equivalent
`get` mutant above.

The rerun with cargo-mutants 27.1.0 tested all 75 mutants in 11 minutes:
62 caught, 11 unviable, one MISSED (the equivalent `get` mutation above),
and one TIMEOUT (`copy_text` above), exiting 3. It used
`CARGO_NET_OFFLINE=true`, `nice -n 10`, `-j 2`, and output directory
`target/mutants-capi-5-retry`. Two workers honor the repository CPU limit.
The timeout was 20 seconds. The first attempt reproduced the same survivor
and timeout before shared temporary storage filled; the complete rerun used
`TMPDIR` under `target/`.

The full declared gate was rerun with writable caches (`XDG_CACHE_HOME` and
`GOCACHE` under `target/`) and task-specific temporary storage outside the
checkout. Temporary storage must be outside the checkout because the Octave
package builder deliberately refuses to stage a package inside the source tree.
The gate passed Rust workspace/no_std tests, documentation, the microcontroller
build, Go checks, 8,305 Perl tests, 943 C smoke checks, 3,662 equal-bit WebAssembly
replay rows, and 3,135 Python tests. It exited 1 during Octave tests, whose
replay reported 3,662 rows with zero differences. Subsequent isolated verbose
and quiet per-file runs passed all nine Octave test blocks; the unchanged
aggregate `run_tests()` also passed with zero failures. The earlier hypothesis
that concurrent note writes explained the gate exit was not confirmed by a
retry without those writes.

The remaining Excel/XLL gate section was also run independently: all 20 Excel
Node tests, Excel lint/build, and XLL cross-build/lint passed. The retained
`misc-include-cleaner` findings did not recur, so no XLL include or lint
configuration change was needed.

Wine could not start the XLL harness in this sandbox: its server could not
create `/run/user/1000/wine/server-fc02-139d13b8` because the filesystem is
read-only. Private runtime environment settings did not change that selection.
No system path or Wine installation was changed. The retained
`LoadLibrary failed: 126` finding therefore remains unverified here.
The full gate did not reach `GATE GREEN`; its nonzero result is not presented
as a pass. Production sources, fixtures, and gate configuration are unchanged.
