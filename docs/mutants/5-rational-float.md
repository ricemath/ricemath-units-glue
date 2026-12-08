Previously not caught: 15; killed by this row: 0; equivalent: 15.

Fifth audit of `src/rational.rs`, `src/float.rs` and `src/algebra.rs` (cargo-mutants 27.1.0 list).
Each location was found again by its function and operator in the current source, and each
mutation was checked against the code. Every mutant below is equivalent for valid public
`Rational` values (reduced, denominator above 0, both magnitudes at most `i128::MAX`); `Float`
is sealed to `f32` and `f64`. The boundaries that these arguments use are already pinned by
`tests/mutants_4_rational_float.rs` and the `#[cfg(test)]` module of `src/float.rs`, so this
row adds no test: a test that fails on an equivalent mutant cannot exist.

## Equivalent mutants

| Location | Mutation | Code fact that makes the mutation equivalent |
|---|---|---|
| `src/algebra.rs:146`, `exact_root` | `u128::BITS - x.leading_zeros()` to `+` | A larger bit count only raises the upper bound `hi` (capped at `2^127`, and `checked_pow` overflow moves `hi` down), so the binary search finds the same least integer whose `n`-th power is at least `x`. |
| `src/float.rs:157`, `f32_from_f64` | `0x7f80_0000 \| payload` to `^` | `payload` is `fraction >> 29` (at most 23 bits) or-ed with `0x0040_0000`, so it shares no bit with `0x7f80_0000` and OR equals XOR. |
| `src/float.rs:165`, `f32_from_f64` | `(1 << 52) \| fraction` to `^` | `fraction` is masked with `(1 << 52) - 1` at line 149, so bit 52 is clear in it and OR equals XOR. |
| `src/float.rs:166`, `f32_from_f64` | `exponent < 897` to `<=` | At `exponent == 897` the subnormal arm gives `(0, 926 - 897) = (0, 29)` and the normal arm gives `((897 - 897) << 23, 29) = (0, 29)`, the same pair. |
| `src/float.rs:177`, `f32_from_f64` | `sign \| u32::try_from(magnitude)...` to `^` | `sign` is only bit 31 and every arm keeps `magnitude` at most `0x7fff_ffff` (comment at line 176), so the operands are disjoint and OR equals XOR. |
| `src/rational.rs:40`, `from_parts` | `g > 1` to `>=` | The added case `g == 1` divides both parts by 1 and leaves them unchanged (`g == 0` needs `b == 0`, which callers never pass). |
| `src/rational.rs:41`, `from_parts` | `a > LIMIT \|\| b > LIMIT` to `&&` | `LIMIT` is `i128::MAX`, so a part above it fails the `i128::try_from` at line 44 or 45 and returns the same `too_large()` error. |
| `src/rational.rs:209`, `Rational::checked_mul` | `a == 0 \|\| c == 0` to `&&` | With one zero numerator, `gcd(0, d) = d` (or `gcd(0, b) = b`) cancels the other denominator, the product numerator is 0 with no overflow, and `from_parts` reduces `0/den` to `0/1`, which is `ZERO`. |
| `src/rational.rs:215`, `Rational::checked_mul` | col 30 `self.num < 0` to `<=` | The zero return at line 209 makes `self.num` nonzero where its sign is read. |
| `src/rational.rs:215`, `Rational::checked_mul` | col 49 `other.num < 0` to `<=` | The zero return at line 209 makes `other.num` nonzero where its sign is read. |
| `src/rational.rs:247`, `Rational::recip` | `self.num < 0` to `<=` | `self.num == 0` returns an error at line 243 before the sign is read. |
| `src/rational.rs:404`, `Rational::to_float` | `bits > n` to `>=` | At `bits == n` the changed arm shifts by 0 with no lost bits, which gives the same `q`, `exp = 0` and `sticky = r != 0` as the other arm, whose loop then runs zero times. |
| `src/rational.rs:435`, `Rational::to_float` | `m >> p == 1` to `m << p == 1` | `m << p` is never 1 (`m >= 1`, `p >= 24`), so a carry `m == 2^p` is not normalized, but `2^p * 2^e` is the same exact value and the overflow test it moves by one is unreachable (row for line 439). |
| `src/rational.rs:439`, `Rational::to_float` | `e + p - 1` to `e - p - 1` | Each magnitude is at most `i128::MAX < 2^127`, so the rounded result is at most `2^127`, which is finite in `f32` (`MAX_FINITE_EXP = 127`) and `f64`; the overflow return is never taken by either form. |
| `src/rational.rs:443`, `Rational::to_float` | `self.num < 0` to `<=` | `self.num == 0` returns `T::ZERO` at line 394, before the sign is read. |

## Timeout audit

None of the loops below has an iteration counter or a hard iteration limit. The real root loop
stops because the integer interval `[lo, hi)` shrinks on each step; the real power loop stops
because the unsigned exponent `n` shifts to 0. A changed line can make these loops run with no
limit; this row changes no line of `src/`, and the locations are reported for the owner.

| Location | Mutation | Does an iteration limit stop the changed loop? |
|---|---|---|
| `src/algebra.rs:148`, `exact_root` | `lo < hi` to `<=` | No; at `lo == hi` the midpoint is `lo`, the step `hi = mid` keeps both bounds, and the loop does not end. |
| `src/algebra.rs:149`, `exact_root` | col 22 `lo + (hi - lo) / 2` to `lo * (hi - lo) / 2` | No; with `lo == 1` and `hi == 2` the midpoint is 0, `lo` becomes 1 again and the state repeats. |
| `src/algebra.rs:149`, `exact_root` | col 28 `hi - lo` to `hi + lo` | No; the midpoint can reach `hi` or above, and then `hi = mid` does not shrink the interval. |
| `src/algebra.rs:149`, `exact_root` | col 34 `(hi - lo) / 2` to `% 2` | No; the midpoint is `lo` or `lo + 1`, so the search moves one unit per step (up to about `2^64` steps for a square root of a large `x`). |
| `src/algebra.rs:151`, `exact_root` | `mid + 1` to `mid * 1` | No; at width 1 the midpoint is `lo`, and `lo = mid` keeps `lo` unchanged while `lo^n < x`. |
| `src/rational.rs:352`, `Rational::checked_powi` | `n > 0` to `>=` | No; `n` is `u32`, so `n >= 0` is always true and `n >>= 1` keeps 0 forever. |
