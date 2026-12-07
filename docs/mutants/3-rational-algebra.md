Previously not caught: 11; killed by this row: 0; equivalent: 11.

All locations below use the current source lines; the two multiplication sign mutations
are separate mutants. Equivalence assumes valid public `Rational` and `Unit` values,
including the crate's reduced generated constants. The regression tests in
`tests/mutants_3_rational_algebra.rs` exercise the boundaries used in these arguments;
passing examples alone are not proofs of equivalence.

| Location | Mutation | Code fact that makes the mutation equivalent |
|---|---|---|
| `src/algebra.rs:146`, `exact_root` | `BITS - leading_zeros` to `BITS + leading_zeros` | For `n >= 2` the changed bit count only enlarges the binary-search upper bound (still at most `2^127`), so the same least integer whose power is at least `x` is found, while `n == 1` returns before this line. |
| `src/rational.rs:40`, `from_parts` | `g > 1` to `g >= 1` | The additional case divides both parts by one and leaves them unchanged. |
| `src/rational.rs:41`, `from_parts` | limit check `||` to `&&` | Either excessive unsigned part still fails its following `i128::try_from`, returning the identical `too_large()` error. |
| `src/rational.rs:209`, `checked_mul` | zero check `||` to `&&` | With exactly one zero numerator, cross cancellation makes the numerator zero and the denominator no larger than the other original denominator, after which `from_parts` reduces the result to `0/1`. |
| `src/rational.rs:215`, `checked_mul` | first sign comparison `<` to `<=` | The earlier zero return ensures the first numerator is nonzero wherever its sign is inspected. |
| `src/rational.rs:215`, `checked_mul` | second sign comparison `<` to `<=` | The earlier zero return ensures the second numerator is nonzero wherever its sign is inspected. |
| `src/rational.rs:247`, `recip` | sign comparison `<` to `<=` | Zero returns an error before the sign comparison. |
| `src/rational.rs:404`, `to_float` | `bits > n` to `bits >= n` | At equality the changed branch shifts by zero and has no lost bits, yielding the same quotient, exponent zero and remainder-derived sticky flag as the original branch with zero loop iterations. |
| `src/rational.rs:435`, `to_float` | `m >> p` to `m << p` | Skipping carry normalization leaves the exact value `2^p * 2^e` unchanged and its mantissa still fits `u64` and is exactly representable by both supported float types. |
| `src/rational.rs:439`, `to_float` | `e + p` to `e - p` | Every allowed magnitude is between `1/i128::MAX` and `i128::MAX`, so a returned rounded value is at most `2^127` and this upper-exponent rejection is unreachable for both supported float types. |
| `src/rational.rs:443`, `to_float` | sign comparison `<` to `<=` | Zero returns positive zero before the sign comparison. |

The carry-normalization mutation also lowers the exponent used for its overflow check by
one in carry cases; this cannot affect rejection because `2^127` is finite in both
supported types. `Float` is sealed to `f32` and `f64`. Underflow rejection occurs before
carry normalization and is unchanged. The expanded root bound remains within `u128`;
`checked_pow` handles powers beyond that range without overflow.

## Timeout audit

These loops have no separate iteration counter or hard iteration limit. The original
root loop terminates because its nonnegative integer interval strictly shrinks; the
original power loop terminates because its unsigned exponent shifts toward zero.

| Location | Mutation | Does an iteration limit stop the changed loop? |
|---|---|---|
| `src/algebra.rs:148`, `exact_root` | `lo < hi` to `lo <= hi` | No; at `lo == hi` an upper-bound update can leave both bounds unchanged forever. |
| `src/algebra.rs:149`, `exact_root` | midpoint outer `+` to `*` | No; with `lo == 0` the midpoint stays zero and after `lo` becomes one it can repeatedly compute the same midpoint. |
| `src/algebra.rs:149`, `exact_root` | midpoint `hi - lo` to `hi + lo` | No; the midpoint can equal or exceed `hi`, leaving a bound unchanged or increasing it. |
| `src/algebra.rs:149`, `exact_root` | midpoint `/ 2` to `% 2` | No; when the interval has width one the midpoint equals `hi` and an upper-bound update can repeat unchanged. |
| `src/algebra.rs:151`, `exact_root` | lower-bound `mid + 1` to `mid * 1` | No; at width one a lower-bound update can leave `lo` unchanged. |
| `src/rational.rs:352`, `checked_powi` | `n > 0` to `n >= 0` | No; the unsigned exponent remains zero after right shifts and the outer loop never ends for a base such as one. |

No production change is proposed in this test-only row. The five root mutations and the
outer power-loop mutation can remove termination; their locations require owner follow-up
if protection against mutated loop logic is desired. No defect in the original algorithms
was found.

The full sweep also exposed timeout mutations outside the six supplied cases:

| Location | Mutation | Does an iteration limit stop the changed loop? |
|---|---|---|
| `src/rational.rs:401`, `to_float` | initial quotient `a / b` to `a % b` | No; an integer input can give both quotient and remainder zero, so the bit-extension loop repeatedly shifts zero without gaining a significant bit. |
| `src/rational.rs:401`, `to_float` | initial remainder `a % b` to `a / b` | No; a positive proper fraction gives both quotient and remainder zero, so the bit-extension loop cannot progress. |
| `src/rational.rs:413`, `to_float` | remainder `<<= 1` to `>>= 1` | No; for a proper fraction the remainder shrinks to zero without ever producing a quotient bit, so the quotient stays zero. |
| `src/rational.rs:414`, `to_float` | quotient `<<= 1` to `>>= 1` | No; the quotient cannot accumulate the required significant bits when it shifts right on every iteration. |
| `src/rational.rs:417`, `to_float` | quotient `|= 1` to `&= 1` | No; a proper fraction starts with quotient zero and the changed assignment can never introduce its first significant bit. |

The bit-extension loop has no separate iteration limit either; eventual debug-build
integer overflow of its exponent is not a bounded-loop protection.

## Verification

The first full cargo-mutants 27.1.0 sweep checked 208 mutations: 170 caught,
16 unviable, 11 timeouts, and exactly the 11 equivalent survivors listed above.
The 11 timeout mutations comprise the six supplied cases and the five additional
bit-extension mutations. The four new regression tests pass in under 0.01 seconds
as a group, including with default features disabled.

The repeat run with the new tests reproduced all 11 equivalent survivors; at the
session deadline it had checked 184 of 208 mutations (153 caught, 13 unviable,
7 timeouts). Its remaining cases were still running. The gate passed through the
Excel checks and reached the final XLL lint checks after its writable-cache restart;
a final `GATE GREEN` was not yet available at handoff.
