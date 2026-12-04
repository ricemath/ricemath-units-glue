Previously not caught: 3; killed by this row: 2; equivalent: 1.

The locations below refer to `capi/src/lib.rs`; production line numbers remain
unchanged. The tests compare exported C calls with core results, preserve output
sentinel bits on errors, and check the complete numeric detail state.

| Location | Mutation | Classification and checkable reason |
|---|---|---|
| `fault_of`, line 135 | Delete `Error::NoValue { reason }` arm | Killed: `no_value_preserves_core_reason_and_output_bits` requires the nonempty core reason for `Qm` to `qm`, whereas the fallback arm drops it. |
| `Fault::detail`, line 149 | Replace `*` with `+` in the `set` expression | Killed: `syntax_index_bit_is_exact_even_at_byte_zero` requires exactly bit 4 for a present index, whereas addition produces 5; the no-value test also requires zero for an absent index, whereas addition produces 4. |
| `RmUnitsglueI128::get`, line 219 | Replace `\|` with `^` | Equivalent: shifting the sign-extended high half left 64 clears its low 64 bits, while converting the unsigned low half to `i128` clears its high 64 bits, so their disjoint bits give identical OR and XOR results for every input. |

The integration tests are in `capi/tests/mutants_1_detail_fault.rs`. They also
check exact numeric kind codes and C kind-name strings for every documented kind,
unknown kinds, packed parameter positions and negative codes. Null source text
returns code 520 without changing output; a successful call clears a previously
populated detail, and a null detail pointer is accepted.

## Timeout analysis

| Location | Mutation | Loop bound |
|---|---|---|
| `copy_text`, line 109 | Delete `!` from `while !s.is_char_boundary(cut)` | The original loop stops at the next preceding UTF-8 boundary, at latest zero; the mutant can reach zero and repeat forever because zero is a character boundary and `saturating_sub(1)` leaves zero unchanged. |

The mutated loop has no limit that stops it for ASCII text or an empty string.
The production loop is unchanged. The private test
`tests::copied_text_respects_exact_capacity_and_utf8_boundaries` checks capacities
zero and one, exact ASCII capacity, truncation inside a multibyte character, a
complete multibyte prefix and the final zero byte. This mutation remains a timeout,
rather than an assertion failure.

## Validation

Cargo-mutants 27.1.0 is available. The initial full-file run reproduced the three
listed survivors and the `copy_text` timeout. Mutation runs use two jobserver tasks
to keep CPU use within the project limit. The new tests take under 5 seconds each.

The final full-file run reports 75 mutants: 62 caught, 11 unviable, one missed
(the equivalent `RmUnitsglueI128::get` OR-to-XOR mutation), and one timeout
(`copy_text`, delete `!`). Both newly covered survivors are caught. The command
uses `-j 4 --jobserver-tasks 2` with the package, file, order and output directory
specified by the task. Cargo-mutants exits 3 because the equivalent survivor
and the documented timeout remain.

The retained review findings are corrected: Perl facade functions unpack their
arguments before forwarding them, and the format buffer uses four-argument
`substr`. Lookup regexes are split into identical interpolated fragments, its
character helper unpacks its argument, and the conversion test follows the
existing terminal-`1;` convention and formatter output. These are Perl lint
corrections only. All 7,784 Perl tests pass, as do
the focused Perlcritic and perltidy checks. The four C mutation integration tests
pass in 0.00 seconds; workspace Rust tests, Clippy, formatting, no_std tests and
documentation checks also pass.

The full gate exits 0 and its last line is `GATE GREEN`. The final run passes
all 7,784 Perl tests, 943 C smoke checks and 3,135 Python tests. The optional
microcontroller and WebAssembly target checks are skipped because those Rust
targets are not installed.

The Python gate lint command still reports six existing errors
in `python/tests/test_replay.py`: `INP001` at line 1 and `COM812` at lines 50, 85,
91, 201 and 216. Python edits are explicitly forbidden by this row, and the
owner's retained scope exception covers Perl lint fixes only. The current gate continues after these Python lint diagnostics and returns
success; its control flow is unchanged. No Python source, production C wrapper
code, fixture or generated table was changed.
