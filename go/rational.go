package unitsglue

import "math/big"

// Rational is the reduced, unitless value num/den, with positive denominator
// and magnitudes at most 2^127-1. Its zero value is 0/1; operations are immutable.
type Rational struct{ num, den big.Int }

func rationalNoValue() error {
	return &NoValueError{Reason: "an exact result does not fit in its integer type"}
}

// RationalFromInt returns the unitless integer n/1. NoValueError rejects -2^127
// and values outside the signed i128 input range; nil gives InvalidInputError (n).
func RationalFromInt(n *big.Int) (Rational, error) {
	if n == nil {
		return Rational{}, &InvalidInputError{Name: "n", Reason: "must not be nil"}
	}
	return NewRational(n, big.NewInt(1))
}

// NewRational returns reduced num/den, with no inherent unit. InvalidInputError
// names den for zero (checked first), or a nil part. NoValueError rejects inputs
// outside signed i128 or reduced magnitudes above 2^127-1. Inputs are copied.
func NewRational(num, den *big.Int) (Rational, error) {
	if den == nil {
		return Rational{}, &InvalidInputError{Name: "den", Reason: "must not be nil"}
	}
	if den.Sign() == 0 {
		return Rational{}, &InvalidInputError{Name: "den", Reason: "must not be 0"}
	}
	if num == nil {
		return Rational{}, &InvalidInputError{Name: "num", Reason: "must not be nil"}
	}
	if !rationalSigned(num) || !rationalSigned(den) {
		return Rational{}, rationalNoValue()
	}
	return rationalParts(num, den)
}

func rationalSigned(n *big.Int) bool {
	// The only 128-bit magnitude in signed i128 is -2^127.
	return n.BitLen() <= 127 || (n.Sign() < 0 && n.BitLen() == 128 && n.TrailingZeroBits() == 127)
}

func rationalParts(num, den *big.Int) (Rational, error) {
	a, b := new(big.Int).Abs(num), new(big.Int).Abs(den)
	g := new(big.Int).GCD(nil, nil, a, b)
	a.Quo(a, g)
	b.Quo(b, g)
	if a.BitLen() > 127 || b.BitLen() > 127 {
		return Rational{}, rationalNoValue()
	}
	if num.Sign()*den.Sign() < 0 {
		a.Neg(a)
	}
	return Rational{num: *a, den: *b}, nil
}

// Numer returns a copy of the signed numerator of the unitless fraction; no errors.
func (r Rational) Numer() *big.Int { return new(big.Int).Set(&r.num) }

// Denom returns a copy of the positive denominator of the unitless fraction; no errors.
func (r Rational) Denom() *big.Int {
	if r.den.Sign() == 0 {
		return big.NewInt(1)
	}
	return new(big.Int).Set(&r.den)
}

// IsZero reports num == 0 for the unitless value; it cannot fail.
func (r Rational) IsZero() bool { return r.num.Sign() == 0 }

// IsPositive reports num > 0 for the unitless value; it cannot fail.
func (r Rational) IsPositive() bool { return r.num.Sign() > 0 }

// CheckedMul returns r*other without unit metadata, cancelling crosswise before
// multiplication. NoValueError reports reduced magnitudes above 2^127-1.
func (r Rational) CheckedMul(other Rational) (Rational, error) {
	if r.IsZero() || other.IsZero() {
		return Rational{}, nil
	}
	a, b, c, d := r.Numer(), r.Denom(), other.Numer(), other.Denom()
	g1 := new(big.Int).GCD(nil, nil, a, d)
	g2 := new(big.Int).GCD(nil, nil, c, b)
	a.Quo(a, g1)
	d.Quo(d, g1)
	c.Quo(c, g2)
	b.Quo(b, g2)
	return rationalParts(a.Mul(a, c), b.Mul(b, d))
}

// Recip returns the unitless value 1/r. InvalidInputError names divisor for zero.
func (r Rational) Recip() (Rational, error) {
	if r.IsZero() {
		return Rational{}, &InvalidInputError{Name: "divisor", Reason: "must not be 0"}
	}
	return rationalParts(r.Denom(), r.Numer())
}

// CheckedDiv returns the unitless value r/other, inverting other first.
// InvalidInputError names divisor for zero; NoValueError reports a quotient overflow.
func (r Rational) CheckedDiv(other Rational) (Rational, error) {
	inverse, err := other.Recip()
	if err != nil {
		return Rational{}, err
	}
	return r.CheckedMul(inverse)
}

// CheckedSub returns r-other over the least common denominator; callers ensure
// compatible units. NoValueError reports any signed i128 intermediate overflow
// or a reduced magnitude above 2^127-1, even when the final difference would fit.
func (r Rational) CheckedSub(other Rational) (Rational, error) {
	b, d := r.Denom(), other.Denom()
	g := new(big.Int).GCD(nil, nil, b, d)
	bg, dg := new(big.Int).Quo(b, g), new(big.Int).Quo(d, g)
	left := new(big.Int).Mul(r.Numer(), dg)
	if !rationalSigned(left) {
		return Rational{}, rationalNoValue()
	}
	right := new(big.Int).Mul(other.Numer(), bg)
	if !rationalSigned(right) {
		return Rational{}, rationalNoValue()
	}
	num := new(big.Int).Sub(left, right)
	if !rationalSigned(num) {
		return Rational{}, rationalNoValue()
	}
	den := bg.Mul(bg, d)
	if !rationalSigned(den) {
		return Rational{}, rationalNoValue()
	}
	return NewRational(num, den)
}

// CheckedPowi returns the unitless r^k by square and multiply, with r^0 = 1.
// Negative k inverts first: zero gives InvalidInputError (divisor).
// NoValueError reports a reduced power outside the symmetric i128 bounds.
func (r Rational) CheckedPowi(k int32) (Rational, error) {
	base := r
	var err error
	if k < 0 {
		base, err = r.Recip()
		if err != nil {
			return Rational{}, err
		}
	}
	magnitude := int64(k)
	if magnitude < 0 {
		magnitude = -magnitude
	}
	n := uint64(magnitude)
	out, _ := RationalFromInt(big.NewInt(1))
	for n > 0 {
		if n&1 != 0 {
			out, err = out.CheckedMul(base)
			if err != nil {
				return Rational{}, err
			}
		}
		n >>= 1
		if n > 0 {
			base, err = base.CheckedMul(base)
			if err != nil {
				return Rational{}, err
			}
		}
	}
	return out, nil
}

// RationalToFloat rounds the unitless r to T once, nearest with ties to even,
// using exact integer division. The boolean is false for a nonzero magnitude
// below T's smallest normal value or a nonfinite rounded result; zero returns 0.
func RationalToFloat[T Float](r Rational) (T, bool) {
	if r.IsZero() {
		return 0, true
	}
	p, minExp, maxExp := 53, int32(-1022), int32(1023)
	if is32[T]() {
		p, minExp, maxExp = 24, -126, 127
	}
	n := p + 2
	a, b := new(big.Int).Abs(r.Numer()), r.Denom()
	q, rem := new(big.Int), new(big.Int)
	q.QuoRem(a, b, rem)
	exp := int32(0)
	sticky := false
	if q.BitLen() > n {
		shift := q.BitLen() - n
		if shift < 0 || shift > 127 {
			return 0, false
		}
		lost := new(big.Int).Sub(new(big.Int).Lsh(big.NewInt(1), uint(shift)), big.NewInt(1))
		lost.And(lost, q)
		q.Rsh(q, uint(shift))
		exp = int32(shift)
		sticky = lost.Sign() != 0 || rem.Sign() != 0
	} else {
		for q.BitLen() < n {
			rem.Lsh(rem, 1)
			q.Lsh(q, 1)
			if rem.Cmp(b) >= 0 {
				rem.Sub(rem, b)
				q.SetBit(q, 0, 1)
			}
			exp--
		}
		sticky = rem.Sign() != 0
	}
	if exp+int32(n)-1 < minExp {
		return 0, false
	}
	bits := q.Uint64()
	m := bits >> 2
	if bits&2 != 0 && (bits&1 != 0 || sticky || m&1 != 0) {
		m++
	}
	e := exp + 2
	if m>>uint(p) == 1 {
		m >>= 1
		e++
	}
	if e+int32(p)-1 > maxExp {
		return 0, false
	}
	v := ldexp(fromMantissa[T](m), e)
	if r.num.Sign() < 0 {
		v = -v
	}
	return v, true
}

// String returns num/den, including /1 for integers, with no unit and no errors.
func (r Rational) String() string { return r.num.String() + "/" + r.Denom().String() }
