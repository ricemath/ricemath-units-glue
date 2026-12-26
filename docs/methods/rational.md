# Methods: rational

The functions wrap the shared `Fraction` of the number crate. They keep the rule that the numerator `i128::MIN` is refused (`NoValue`) and give `Result`.

## rationalnew

**Definition.** `new(num, den)` is the reduced fraction `num / den` with a positive denominator. `den = 0` gives `InvalidInput`; a reduced numerator `i128::MIN` gives `NoValue`.

## rationalfrom_int

**Definition.** `from_int(n)` is `new(n, 1)`.

## rationalmul

**Definition.** The product `(a/b)(c/d) = (ac)/(bd)`, reduced, by the checked product of `Fraction`; overflow gives `NoValue`.

## rationalrecip

**Definition.** The reciprocal `1/(a/b) = b/a`. A zero input gives `InvalidInput` (`divisor`).

## rationaldiv

Equation: `a / b = a * (1/b)`.

Steps: `mul(a, recip(b)?)`; a zero divisor gives `InvalidInput`.

**Derivation.** Division by a nonzero number is multiplication by its reciprocal.

## rationalsub

Equation: `a/b - c/d = (a (d/g) - c (b/g)) / (b (d/g))` with `g = gcd(b, d)`.

Steps in the code: the gcd of the denominators by the Euclid algorithm (remainder until 0); the two scaled numerators and the denominator by checked products; the difference by a checked subtraction; `new` reduces the result. Any overflow gives `NoValue`.

**Derivation.** Bring both fractions to the common denominator `b d / g` (`b/g` and `d/g` are whole numbers) and subtract the numerators.

## rationalpowi

Equation: `(a/b)^k`; for `k < 0` it is `(b/a)^|k|`.

Steps: a negative power of zero gives `InvalidInput`; the checked power of `Fraction`; overflow gives `NoValue`.

**Derivation.** `x^k` is `k` repeated products; `x^(-k) = 1/x^k`.
