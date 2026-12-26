# Methods: dimension

A `Dimension` is a vector of 7 whole-number exponents, in the order kg, m, s, A, K, mol, cd (`BASE_UNITS`).

## Dimension::new

**Definition.** `Dimension::new(m, l, t, i, theta, n, j)` stores the 7 exponents in the order of `BASE_UNITS`. It does no calculation and cannot fail.

## Dimension::is_dimensionless

**Definition.** True exactly when all 7 exponents are 0.

## Dimension::mul

Equation: `e = e_a + e_b` for each of the 7 exponents.

Steps in the code: a checked add for each exponent; overflow of `i32` gives `NoValue`.

**Derivation.** The dimension of a product is the product of the dimensions, and `x^a x^b = x^(a+b)` for each base unit.

## Dimension::div

Equation: `e = e_a - e_b`. Steps: a checked subtraction for each exponent; overflow gives `NoValue`.

**Derivation.** As for `mul`, with `x^a / x^b = x^(a-b)`.

## Dimension::powi

Equation: `e = p e_a`. Steps: it calls `pow_ratio(p, 1)`.

**Derivation.** `(x^a)^p = x^(a p)`.

## Dimension::pow_ratio

Equation: `e = e_a p / q`; each result must be a whole number.

Steps in the code: `q = 0` gives `InvalidInput`; for each exponent a checked product `e_a p`, then a check that `q` divides it exactly (otherwise `InvalidInput`, "the power is not integral for this dimension"), then the integer division; overflow gives `NoValue`.

**Derivation.** `(x^a)^(p/q) = x^(a p / q)`, and a dimension needs whole exponents.
