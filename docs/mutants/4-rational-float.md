Previously not caught: 15; killed by this row: 0; equivalent: 15.

Audit of `src/rational.rs`, `src/float.rs` and `src/algebra.rs` with cargo-mutants 27.1.0.
Locations use the current source lines. Equivalence assumes valid public `Rational` values
(reduced, denominator above 0, both magnitudes at most `i128::MAX`); `Float` is sealed to
`f32` and `f64`. The tests in `tests/mutants_4_rational_float.rs` and the narrowing tests in
the `#[cfg(test)]` module of `src/float.rs` exercise the boundaries that these arguments use;
passing examples alone are not proofs of equivalence.

## Equivalent mutants

| Location | Mutation | Code fact that makes the mutation equivalent |
|---|---|---|
| `src/algebra.rs:146`, `exact_root` | `BITS - leading_zeros` to `BITS + leading_zeros` | For `n >= 2` the larger bit count only raises the binary-search upper bound (capped at `2^127`, with `checked_pow` overflow sending `hi` down), so the same least integer whose power is at least `x` is found; `n == 1` returns before this line. |
| `src/float.rs:157`, `f32_from_f64` | `0x7f80_0000 \| payload` to `^` | `payload` is at most `0x007f_ffff`, so it has no bit in common with `0x7f80_0000` and OR equals XOR. |
| `src/float.rs:165`, `f32_from_f64` | `(1 << 52) \| fraction` to `^` | `fraction` is masked with `(1 << 52) - 1`, so bit 52 is never set in it and OR equals XOR. |
| `src/float.rs:166`, `f32_from_f64` | `exponent < 897` to `exponent <= 897` | At `exponent == 897` the subnormal branch gives `(0, 926 - 897)` = `(0, 29)` and the normal branch gives `((897 - 897) << 23, 29)` = `(0, 29)`: the same pair. |
| `src/float.rs:177`, `f32_from_f64` | `sign \| magnitude` to `^` | `sign` is only bit 31 and `magnitude` is at most `0x7fff_ffff` (exponent at most 1150 gives at most `253 << 23` plus a rounding carry to `0x7f80_0000`; NaN gives at most `0x7fff_ffff`), so the bits are disjoint and `unwrap_or(0)` is not reached. |
| `src/rational.rs:40`, `from_parts` | `g > 1` to `g >= 1` | The added case `g == 1` divides both parts by one and leaves them unchanged. |
| `src/rational.rs:41`, `from_parts` | `a > LIMIT \|\| b > LIMIT` to `&&` | `LIMIT` is `i128::MAX`, so a part above it still fails the next `i128::try_from` and returns the same `too_large()` error. |
| `src/rational.rs:209`, `checked_mul` | `a == 0 \|\| c == 0` to `&&` | With one zero numerator, `gcd(0, d) = d` cancels the other factor, the product numerator is 0 with no overflow, and `from_parts` reduces `0/den` to `0/1`, which equals `ZERO`. |
| `src/rational.rs:215`, `checked_mul` | first sign test `self.num < 0` to `<=` | The zero return at line 209 makes `self.num` nonzero where its sign is read. |
| `src/rational.rs:215`, `checked_mul` | second sign test `other.num < 0` to `<=` | The zero return at line 209 makes `other.num` nonzero where its sign is read. |
| `src/rational.rs:247`, `recip` | sign test `self.num < 0` to `<=` | `self.num == 0` returns an error before the sign is read. |
| `src/rational.rs:404`, `to_float` | `bits > n` to `bits >= n` | At `bits == n` the changed branch shifts by 0 with no lost bits, which gives the same `q`, `exp = 0` and `sticky = r != 0` as the original branch with zero loop iterations. |
| `src/rational.rs:435`, `to_float` | `m >> p == 1` to `m << p == 1` | `m << p` is never 1, so the carry is not normalized, but `2^p * 2^e` is the same value, `2^p` is exact in both float types, and the overflow test it shifts by one is unreachable (row below). |
| `src/rational.rs:439`, `to_float` | `e + p - 1` to `e - p - 1` | Each magnitude is at most `i128::MAX < 2^127`, so a rounded result is at most `2^127`, which is finite in `f32` and `f64`; the overflow return is unreachable for both the original and the changed test. |
| `src/rational.rs:443`, `to_float` | `self.num < 0` to `<=` | `self.num == 0` returns `T::ZERO` at the start of the function, before the sign is read. |

## Timeout audit

The six mutants below made a test run for more than 120 seconds. None of these loops has an
iteration counter or a hard iteration limit. The original root loop stops because its
integer interval `[lo, hi)` shrinks on each step; the original power loop stops because the
unsigned exponent `n` shifts to 0. No line of `src/` outside a `#[cfg(test)]` module is changed
in this row; the locations are given for owner follow-up.

| Location | Mutation | Does an iteration limit stop the changed loop? |
|---|---|---|
| `src/algebra.rs:148`, `exact_root` | `lo < hi` to `lo <= hi` | No; at `lo == hi` the step `hi = mid` keeps both bounds unchanged, so the loop does not end. |
| `src/algebra.rs:149`, `exact_root` | `lo + (hi - lo) / 2` to `lo * (hi - lo) / 2` | No; with `lo == 1` and `hi == 2` the midpoint is 0, `lo` becomes 1 again, and the state repeats. |
| `src/algebra.rs:149`, `exact_root` | `hi - lo` to `hi + lo` | No; the midpoint can equal `hi`, and then `hi = mid` keeps the interval unchanged. |
| `src/algebra.rs:149`, `exact_root` | `(hi - lo) / 2` to `(hi - lo) % 2` | No; the midpoint is `lo` or `lo + 1`, so the loop still ends, but only after about one step per unit of the interval (up to about `2^64` steps for a square root of a large `x`), which is the timeout. |
| `src/algebra.rs:151`, `exact_root` | `mid + 1` to `mid * 1` | No; at width 1 the midpoint is `lo`, and `lo = mid` keeps `lo` unchanged when `lo^n < x`. |
| `src/rational.rs:352`, `checked_powi` | `n > 0` to `n >= 0` | No; `n` is `u32`, so `n >= 0` is always true and `n >>= 1` keeps 0 forever. |

The sweep at the head of this row (289 mutants: 15 missed, 247 caught, 17 unviable, 10
timeouts) gives the same 15 missed mutants as above and four more timeouts in the bit loop of
`to_float`. That loop has no iteration limit either:

| Location | Mutation | Does an iteration limit stop the changed loop? |
|---|---|---|
| `src/rational.rs:401`, `to_float` | remainder `a % b` to `a / b` | No; a proper fraction gives quotient 0 and remainder 0, so the loop shifts 0 and never gets a significant bit. |
| `src/rational.rs:413`, `to_float` | `r <<= 1` to `r >>= 1` | No; for a proper fraction the remainder falls to 0 before it reaches `b`, so the quotient stays 0. |
| `src/rational.rs:414`, `to_float` | `q <<= 1` to `q >>= 1` | No; the quotient is shifted right on each step and does not collect the `n` bits that end the loop. |
| `src/rational.rs:417`, `to_float` | `q \|= 1` to `q &= 1` | No; a proper fraction starts with quotient 0 and the changed step cannot set its first significant bit. |
