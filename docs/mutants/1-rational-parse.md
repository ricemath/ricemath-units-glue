Mutants not caught before this row: 37; killed by this row: 25; listed as equivalent: 12 (the 12 timeout mutants are listed separately below).

The tool `cargo mutants` was not run for this row; each entry comes from reading the code at the place named. Tests are in `tests/mutants_1_rational_parse.rs`.

## Equivalent mutants

| Location | Mutation | Reason |
|---|---|---|
| src/algebra.rs `exact_root`, `let bits` | `-` to `+` | `bits` only sets the upper bound of the binary search, and a larger bound (clamped by `.min(127)`) leaves the found root the same. |
| src/convert.rs `convert`, `!r.is_finite() \|\| r < MIN_POSITIVE` | `\|\|` to `&&` | A ratio that is not finite makes `(value - z) * r` not finite for every finite value, and the check after it returns the same `not_finite` error. (The same mutation in `batch.rs` is killed by `f32_ratio_that_overflows_with_the_power_of_pi_is_refused`.) |
| src/rational.rs `from_parts`, `g > 1` | `>` to `>=` | Dividing both parts by a gcd of 1 changes nothing. |
| src/rational.rs `from_parts`, `a > LIMIT \|\| b > LIMIT` | `\|\|` to `&&` | The next two `i128::try_from` calls refuse exactly the same values (`LIMIT` is `i128::MAX`) with the same error. |
| src/rational.rs `checked_mul`, `a == 0 \|\| c == 0` | `\|\|` to `&&` | With one zero factor the product is built with a zero numerator, and `from_parts` reduces it to 0/1, the same as `ZERO`. |
| src/rational.rs `checked_mul`, `self.num < 0` | `<` to `<=` | A zero `self.num` has returned already on the line above, so the case `== 0` never reaches the comparison. |
| src/rational.rs `checked_mul`, `other.num < 0` | `<` to `<=` | A zero `other.num` has returned already on the line above, so the case `== 0` never reaches the comparison. |
| src/rational.rs `recip`, `self.num < 0` | `<` to `<=` | A zero `self.num` returns an error on the line above. |
| src/rational.rs `to_float`, `bits > n` | `>` to `>=` | With `bits == n` the shift is 0: `lost` is 0, `q` is unchanged, `exp` is 0 and the sticky flag is `r != 0`, as in the other branch. |
| src/rational.rs `to_float`, `m >> p == 1` | `>>` to `<<` | The carry case gives `m == 2^p`, which `from_mantissa` holds exactly, so skipping the shift gives the same value; the only other effect is on the overflow test below. |
| src/rational.rs `to_float`, `e + p - 1 > MAX_FINITE_EXP` | `+` to `-` | A `Rational` has magnitude below `2^127` and `f32` holds up to `2^128`, so the test never fires and a weaker test gives the same result. |
| src/rational.rs `to_float`, `self.num < 0` | `<` to `<=` | A zero `self.num` returns on the first line of the function. |

## Timeout mutants (12)

For each one the loop has no iteration limit that stops it: the real loop ends only because its variable moves to the end, and the changed line stops that move (or moves it back). The tests of today catch them by the run time, not by a result. No test of this row can end a hung loop in 5 seconds, so none is written. The code is not changed in this row.

| Location | Mutation | Iteration limit |
|---|---|---|
| src/algebra.rs `exact_root`, `while lo < hi` | `<` to `<=` | None: with `lo == hi` and `mid.pow(n) >= x`, `hi = mid` repeats without end. |
| src/algebra.rs `exact_root`, `let mid` | `+` to `*`, `-` to `+`, `/` to `%` | None: `mid` leaves the interval or does not narrow it, so `lo` and `hi` stop converging. |
| src/algebra.rs `exact_root`, `lo = mid + 1` | `+` to `*` | None: `lo = mid * 1` does not advance. |
| src/parse.rs `skip_ws` | `==` to `!=` | None: at the end of the text `peek` is `None`, which is not `Some(b' ')`, so `pos` grows without end. |
| src/parse.rs `skip_ws` | `+=` to `*=` | None: `pos` stays the same at a space. |
| src/parse.rs `symbol_end` (two places) | `+=` to `*=` | None: `end` stays 0 or doubles from 0, so the byte under it does not change. |
| src/parse.rs `int` | `+=` to `*=` | None: `pos` stays the same at a digit. |
| src/parse.rs `expr` | `+=` to `-=` | None: `pos` goes back to the operator byte, and the loop reads it again without end. |
| src/rational.rs `checked_powi`, `while n > 0` | `>` to `>=` | None: `n` stays 0 and the loop never leaves. |

Each of these places is a place where the code could run without end after a one-character change; the real code has none.
