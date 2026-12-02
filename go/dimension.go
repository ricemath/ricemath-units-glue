package unitsglue

import "math"

// Dimension represents kg^e0 m^e1 s^e2 A^e3 K^e4 mol^e5 cd^e6.
// Its zero value is dimensionless; construction cannot fail.
type Dimension struct {
	// Exponents are integer powers of kg, m, s, A, K, mol, cd, in that order.
	// Every int32 exponent is valid; checked operations report overflow.
	Exponents [7]int32
}

// NewDimension constructs kg^m m^l s^t A^i K^theta mol^n cd^j.
// The exponents are dimensionless integers; all int32 inputs are valid.
func NewDimension(m, l, t, i, theta, n, j int32) Dimension {
	return Dimension{Exponents: [7]int32{m, l, t, i, theta, n, j}}
}

// IsDimensionless reports whether all seven SI unit exponents equal zero.
// It returns a dimensionless boolean and cannot fail.
func (d Dimension) IsDimensionless() bool { return d == (Dimension{}) }

// Mul returns the product dimension, adding corresponding SI unit exponents.
// It returns NoValueError if an exponent leaves int32.
func (d Dimension) Mul(other Dimension) (Dimension, error) {
	return d.apply(func(x, y int32) (int32, error) { return checkedExponent(int64(x) + int64(y)) }, other)
}

// Div returns d/other, subtracting corresponding SI unit exponents.
// It returns NoValueError if an exponent leaves int32.
func (d Dimension) Div(other Dimension) (Dimension, error) {
	return d.apply(func(x, y int32) (int32, error) { return checkedExponent(int64(x) - int64(y)) }, other)
}

// Powi returns d^p, multiplying every SI unit exponent by dimensionless p.
// It returns NoValueError if a product leaves int32.
func (d Dimension) Powi(p int32) (Dimension, error) { return d.PowRatio(p, 1) }

// PowRatio returns d^(p/q), multiplying each SI unit exponent by p then dividing by q.
// The integers p and q are dimensionless. InvalidInputError names q when zero,
// or self when a product is not divisible by q. NoValueError reports an int32
// overflow in the product or quotient, even when the final ratio would fit.
func (d Dimension) PowRatio(p, q int32) (Dimension, error) {
	if q == 0 {
		return Dimension{}, &InvalidInputError{Name: "q", Reason: "must not be 0"}
	}
	return d.apply(func(x, _ int32) (int32, error) {
		product, err := checkedExponent(int64(x) * int64(p))
		if err != nil {
			return 0, err
		}
		// Rust checked_rem rejects MIN/-1 before testing divisibility.
		if product == math.MinInt32 && q == -1 {
			return checkedExponent(-int64(product))
		}
		if product%q != 0 {
			return 0, &InvalidInputError{Name: "self", Reason: "the power is not integral for this dimension"}
		}
		return checkedExponent(int64(product) / int64(q))
	}, Dimension{})
}

func (d Dimension) apply(step func(int32, int32) (int32, error), other Dimension) (Dimension, error) {
	var result Dimension
	for i, x := range d.Exponents {
		value, err := step(x, other.Exponents[i])
		if err != nil {
			return Dimension{}, err
		}
		result.Exponents[i] = value
	}
	return result, nil
}

func checkedExponent(value int64) (int32, error) {
	if value < math.MinInt32 || value > math.MaxInt32 {
		return 0, &NoValueError{Reason: "an exact result does not fit in its integer type"}
	}
	return int32(value), nil
}
