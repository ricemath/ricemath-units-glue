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

With cargo-mutants 27.1.0, `CARGO_NET_OFFLINE=true nice -n 10 cargo mutants
-p ricemath-units-glue-capi -f capi/src/lib.rs --no-shuffle -j 2
-o target/mutants-capi-5` tested 75 mutants in three minutes: 62 caught,
11 unviable, one MISSED (the equivalent `get` mutation above), and one
TIMEOUT (`copy_text` above), exiting 3. Two workers honor the repository CPU
limit. The automatic test timeout was 20 seconds.

`nice -n 10 cargo test --offline --locked -j 2
-p ricemath-units-glue-capi` passed all 33 tests; the slowest test binary
finished in 0.21 seconds. The declared gate passed workspace tests, host
`no_std` tests, rustdoc, and the microcontroller build.

The declared gate was run with writable cache storage:
`XDG_CACHE_HOME=/tmp/unitsglue-task-cache nice -n 10 tools/gate.sh`.
It passed checks through the XLL cross build, including Go checks, 8,305 Perl
tests, C smoke tests (943 checks), WebAssembly replay, binding tests, MATLAB
checks, and all 20 Excel Node tests.

The gate exited 1 at XLL clang-tidy. Both `excel-xll/src/xll.c:21` and
`excel-xll/tests/harness.c:22` report `misc-include-cleaner` errors for `size_t`:
`no header providing "size_t" is directly included`. Both files already directly
include `<stddef.h>` (`xll.c:1` and `harness.c:2`), so the presence of those
includes does not resolve this toolchain's finding. The earlier claim that the
retained include findings were resolved was not supported by this run.

The final Wine harness was not reached; the retained `LoadLibrary failed: 126`
finding remains unverified. No check was disabled, and no production or protected
XLL file was changed. Fixing or diagnosing the XLL lint failure requires an
owner decision because the task permits only mutation tests and this report,
not XLL sources, lint configuration, or the gate. `GATE GREEN` was not obtained.
