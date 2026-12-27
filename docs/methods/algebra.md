# Methods: algebra

## product

Calculates the unit of a product of two units `a` and `b`.

Equation: dimension exponents add, `e = e_a + e_b` for each of the 7 base units; factors multiply, `f = f_a f_b`; the powers of pi add, `p = p_a + p_b`.

Steps in the code: refuse an affine unit (degC, degF) for `a` and `b` (`InvalidInput`); add the exponents with `Dimension::mul`; multiply the exact fractions with `rational::mul`; add the pi powers with a checked add; build the result with `Unit::new`, which refuses a power of pi outside -4 to 4 and a factor that gives no finite float. Any overflow is `NoValue`.

**Derivation.** A unit is `f * pi^p * prod(base_i^e_i)`. The product of two such units is, by the rules `x^a x^b = x^(a+b)` and commutativity of multiplication, `f_a f_b pi^(p_a+p_b) prod(base_i^(e_a,i + e_b,i))`.

## quotient

Calculates the unit of `a / b`.

Equation: `e = e_a - e_b`, `f = f_a / f_b`, `p = p_a - p_b`.

Steps in the code: refuse affine units; `Dimension::div`; `rational::div` (which refuses a zero divisor); checked subtraction of the pi powers; `Unit::new`.

**Derivation.** As for `product`, with `x^a / x^b = x^(a-b)`.

## power

Calculates `u^k` for a whole number `k` (negative allowed).

Equation: `e = k e_u`, `f = f_u^k`, `p = k p_u`.

Steps in the code: refuse an affine unit; `Dimension::powi`; `rational::powi`; checked multiplication of the pi power; `Unit::new`.

**Derivation.** Repeat `product` `k` times (for `k < 0` repeat the reciprocal), by `(x^a)^k = x^(a k)`.

## root

Calculates the `n`-th root of a unit, only when the root is exact.

Equation: `e = e_u / n`, `f = f_u^(1/n)`, `p = p_u / n`; each must be an exact whole number or an exact fraction root.

Steps in the code: refuse an affine unit; `n` must be 1 or greater; `Dimension::pow_ratio(1, n)` must divide every exponent; `p_u` must be divisible by `n`; the numerator and the denominator of the factor each get an exact integer root by binary search over `0..2^(bits/n+1)` with checked powers; a root that is not exact gives `InvalidInput` ("the root of the unit is not exact"). The result goes through `rational::new` and `Unit::new`.

**Derivation.** `root(u, n)^n = u` is the defining property. It holds when every exponent, the pi power and both parts of the factor are exact `n`-th powers, and then the formulas above give the only positive solution.

## factor_value

Calculates the float value of the factor of a unit, `f pi^p`, as `f32` or `f64`.

Equation: `x = f pi^p`.

Steps in the code: the fraction is rounded to the float type; for `p != 0` it is multiplied by `pi^p` from the `Float` trait; a result that is not finite or is below the smallest normal number gives `NoValue`; `|p| > 4` gives `NoValue`.

Source: the rounding rule is design point G6 of `PLAN.md`. No published source was read; the function is listed as a gap.

## conversion

Calculates the exact map from a value in unit `from` to a value in unit `to`: `y = (x - zero) * ratio * pi^pi`.

Equation: `ratio = f_from / f_to`; `pi = p_from - p_to`; `zero = (o_to f_to) / f_from - o_from`, where `o` is the offset of an affine unit (0 for a linear unit).

Steps in the code: the dimensions must be equal (`DimensionMismatch`); `rational::div` for the ratio; a nonzero `pi` with an affine unit gives `NoValue` (the zero point is not rational); the zero point from `rational::mul`, `rational::div` and `rational::sub`.

Source: NIST SP 811 (2008), Sec. 4.2.1.1 and Appendix B.8 (printed p. 48), read directly: T0 = 273.15 K, t/ºC = (t/ºF − 32)/1.8, T/K = (t/ºF + 459.67)/1.8, T/K = (T/ºR)/1.8. The zero points and the temperature factors of the code agree. The other factors were not compared in this run.
