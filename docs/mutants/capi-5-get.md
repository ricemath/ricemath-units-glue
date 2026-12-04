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

Validation repeated for this review: cargo-mutants 27.1.0 tested 75 mutants with
`CARGO_NET_OFFLINE=true nice -n 10 cargo mutants -p ricemath-units-glue-capi
-f capi/src/lib.rs --no-shuffle -j 2 -o target/mutants-capi-5`.
It reported 62 caught, 11 unviable, one MISSED (the equivalent `get` mutation
above), and one TIMEOUT (`copy_text` above), exiting 3. The scan used `-j 2`
instead of `-j 4` to honor the repository CPU limit. Its automatic test timeout
was 20 seconds. The fresh scan completed in four minutes and reproduced the retained results.

`nice -n 10 cargo test --offline --locked -j 2
-p ricemath-units-glue-capi` passed all 34 tests. The slowest test binary
finished in 0.10 seconds. The gate also passed `cargo test --offline --locked
-j 2 --workspace`. No production code or test files were changed.

The declared gate was repeated with writable cache storage:
`XDG_CACHE_HOME="$PWD/target/task-cache" nice -n 10 tools/gate.sh`.
Workspace tests, host `no_std` tests, documentation, the microcontroller build,
Go checks, Perl tests, C checks, WebAssembly replay, Python binding tests,
MATLAB replay, Excel checks, and XLL cross build and lint passed.
The gate exited 1 at the XLL Wine harness: Wine could not create
its server directory under the read-only `/run/user/1000/wine`.
Retrying the harness with writable `XDG_RUNTIME_DIR` and `TMPDIR` under
`target/` produced the same failure. This prevents reproducing the review's
later `LoadLibrary failed: 126` result here.
Consequently `GATE GREEN` remains unverified and requires an environment
where Wine can start and load the XLL. No gate step was disabled or changed.
