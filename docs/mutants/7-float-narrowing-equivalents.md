Audit of 2026-12-24 with `cargo mutants` on `src/rational.rs`, `src/float.rs`, `src/algebra.rs` and `src/generated/signatures.rs`.
Result: 289 mutants in the first three files (250 caught, 17 unviable, 15 missed, 7 timeouts) and 192 of 192 caught in
`src/generated/signatures.rs`. Every missed mutant is an equivalent mutant; none can be killed by a test.

The 11 misses in `src/rational.rs` and `src/algebra.rs` are listed in `1-rational-parse.md` and
`3-rational-algebra.md` (the 12 timeouts of the first audit are loops that the changed line keeps from ending).

## New equivalent mutants in `f32_from_f64` (`src/float.rs`)

| Location | Mutation | Reason |
|---|---|---|
| line 157, `0x7f80_0000 \| payload` | `\|` to `^` | `payload` has at most 23 bits, so it shares no bit with the exponent mask and `\|` and `^` agree. |
| line 165, `(1 << 52) \| fraction` | `\|` to `^` | `fraction` has at most 52 bits, so it shares no bit with the hidden bit. |
| line 166, `exponent < 897` | `<` to `<=` | At `exponent == 897` the subnormal branch gives base 0 and shift 29, the same as the normal branch (`(897 - 897) << 23` and shift 29). |
| line 177, `sign \| magnitude` | `\|` to `^` | `magnitude` uses at most 31 bits, so it shares no bit with the sign. |
