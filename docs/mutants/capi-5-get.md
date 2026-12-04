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

Validation repeated for this review with cargo-mutants 27.1.0:
`CARGO_NET_OFFLINE=true nice -n 10 cargo mutants
-p ricemath-units-glue-capi -f capi/src/lib.rs --no-shuffle -j 2
-o target/mutants-capi-5` tested 75 mutants in four minutes and reported
62 caught, 11 unviable, one MISSED (the equivalent `get` mutation above),
and one TIMEOUT (`copy_text` above), exiting 3. The scan used `-j 2`
to honor the repository CPU limit. The automatic test timeout was 20 seconds.

`nice -n 10 cargo test --offline --locked -j 2
-p ricemath-units-glue-capi` passed all 34 tests; the slowest test binary
finished in 0.18 seconds. The gate also passed workspace tests, host `no_std`
tests, rustdoc and the microcontroller build. No production code or test
files were changed.

The retained `size_t` findings are already resolved in this head:
`excel-xll/src/xll.c` and `excel-xll/tests/harness.c` both directly include
`<stddef.h>`.

The full declared gate was repeated with writable cache storage:
`XDG_CACHE_HOME="$PWD/target/task-cache" nice -n 10 tools/gate.sh`.
It passed all checks through XLL cross build and lint, including Go checks,
8,305 Perl tests, C smoke/example checks, WebAssembly replay, 3,135 Python
binding tests, MATLAB replay and 20 Excel Node tests. In particular, the retained
`size_t` include errors did not recur.

The gate exited 1 at the final XLL Wine harness:
`wineserver: mkdir /run/user/1000/wine/server-…: Read-only file system`.
Wine could not start its server, so XLL loading was not tested and the retained
`LoadLibrary failed: 126` remains unverified. Earlier attempts also reported
unsuccessful retries with writable `XDG_RUNTIME_DIR` and `TMPDIR` under `target/`.
`GATE GREEN` still requires an environment where Wine can start and load the XLL.
No check was disabled, no protected XLL file was changed, and no production
fault was demonstrated. The only unbounded loop identified is the deliberately
mutated `copy_text` loop at `capi/src/lib.rs:109`, described above.
