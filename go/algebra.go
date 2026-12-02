package unitsglue

import (
	"fmt"
	"math/big"
)

func linear(u *Unit, name string) error {
	if u.IsAffine() {
		return &InvalidInputError{Name: name, Reason: "an affine unit (degC, degF) cannot enter a product, quotient, power or root"}
	}
	return nil
}

// Product returns the unit a*b, adding SI exponents and pi powers and multiplying
// rational scales. InvalidInputError names affine a, then b. NoValueError rejects
// exponent or rational overflow and |pi| > 4. Inputs describe units, not values.
func Product(a *Unit, b *Unit) (Unit, error) {
	if e := linear(a, "a"); e != nil {
		return Unit{}, e
	}
	if e := linear(b, "b"); e != nil {
		return Unit{}, e
	}
	d, e := a.Dimension().Mul(b.Dimension())
	if e != nil {
		return Unit{}, e
	}
	f, e := a.Factor().CheckedMul(b.Factor())
	if e != nil {
		return Unit{}, e
	}
	pi, e := checkedExponent(int64(a.Pi()) + int64(b.Pi()))
	if e != nil {
		return Unit{}, e
	}
	return NewUnit(d, f, pi)
}

// Quotient returns the unit a/b, subtracting SI exponents and pi powers and
// dividing scales. InvalidInputError names affine a, then b. NoValueError rejects
// exponent or rational overflow and |pi| > 4. Inputs describe units, not values.
func Quotient(a *Unit, b *Unit) (Unit, error) {
	if e := linear(a, "a"); e != nil {
		return Unit{}, e
	}
	if e := linear(b, "b"); e != nil {
		return Unit{}, e
	}
	d, e := a.Dimension().Div(b.Dimension())
	if e != nil {
		return Unit{}, e
	}
	f, e := a.Factor().CheckedDiv(b.Factor())
	if e != nil {
		return Unit{}, e
	}
	pi, e := checkedExponent(int64(a.Pi()) - int64(b.Pi()))
	if e != nil {
		return Unit{}, e
	}
	return NewUnit(d, f, pi)
}

// Power returns the unit u^k for dimensionless integer k, including zero and
// negative powers. InvalidInputError names affine u even at k=0. NoValueError
// rejects exponent or rational overflow and |pi| > 4.
func Power(u *Unit, k int32) (Unit, error) {
	if e := linear(u, "u"); e != nil {
		return Unit{}, e
	}
	d, e := u.Dimension().Powi(k)
	if e != nil {
		return Unit{}, e
	}
	f, e := u.Factor().CheckedPowi(k)
	if e != nil {
		return Unit{}, e
	}
	pi, e := checkedExponent(int64(u.Pi()) * int64(k))
	if e != nil {
		return Unit{}, e
	}
	return NewUnit(d, f, pi)
}

// exactRoot uses bounded binary search; oversized powers compare greater than x.
// For n beyond the bit length, only zero and one have an exact root. This also
// avoids allocating a huge integer power for large valid int32 root degrees.
func exactRoot(x *big.Int, n int32) (*big.Int, bool) {
	if n == 1 {
		return new(big.Int).Set(x), true
	}
	if n < 1 {
		return nil, false
	}
	if x.Sign() == 0 || x.Cmp(big.NewInt(1)) == 0 {
		return new(big.Int).Set(x), true
	}
	if int64(n) > int64(x.BitLen()) {
		return nil, false
	}
	lo := new(big.Int)
	hi := new(big.Int).Lsh(big.NewInt(1), uint(x.BitLen()/int(n)+1))
	for lo.Cmp(hi) < 0 {
		mid := new(big.Int).Add(lo, hi)
		mid.Rsh(mid, 1)
		p := new(big.Int).Exp(mid, big.NewInt(int64(n)), nil)
		if p.Cmp(x) < 0 {
			lo.Add(mid, big.NewInt(1))
		} else {
			hi.Set(mid)
		}
	}
	return lo, new(big.Int).Exp(lo, big.NewInt(int64(n)), nil).Cmp(x) == 0
}

// Root returns the exact unit u^(1/n) for dimensionless integer n>=1.
// InvalidInputError names affine u first, then n if less than one, then u when
// SI exponents, pi power, numerator or denominator have no exact root.
func Root(u *Unit, n int32) (Unit, error) {
	if e := linear(u, "u"); e != nil {
		return Unit{}, e
	}
	if n < 1 {
		return Unit{}, &InvalidInputError{Name: "n", Reason: "must be 1 or greater"}
	}
	notExact := &InvalidInputError{Name: "u", Reason: "the root of the unit is not exact"}
	d, e := u.Dimension().PowRatio(1, n)
	if e != nil {
		return Unit{}, notExact
	}
	if u.Pi()%n != 0 {
		return Unit{}, notExact
	}
	f := u.Factor()
	num, ok := exactRoot(new(big.Int).Abs(f.Numer()), n)
	if !ok {
		return Unit{}, notExact
	}
	den, ok := exactRoot(f.Denom(), n)
	if !ok {
		return Unit{}, notExact
	}
	r, e := NewRational(num, den)
	if e != nil {
		return Unit{}, e
	}
	return NewUnit(d, r, u.Pi()/n)
}

// FactorValue returns u's scale to coherent SI in T: round the rational once,
// then multiply by rounded pi^pi and round again when pi!=0. Offsets are unused.
// NoValueError rejects |pi|>4 or a nonfinite or nonnormal intermediate or result.
func FactorValue[T Float](u *Unit) (T, error) { return factorValue[T](u.Factor(), u.Pi()) }

// NewConversion maps source values to target units by (v-zero)*ratio*pi^pi,
// where ratio=from.factor/to.factor and zero=to.offset/ratio-from.offset.
// DimensionMismatchError rejects differing SI dimensions first. NoValueError
// rejects rational overflow or an affine map with different pi powers.
func NewConversion(from *Unit, to *Unit) (Conversion, error) {
	if from.Dimension() != to.Dimension() {
		return Conversion{}, &DimensionMismatchError{From: fmt.Sprint(from.Dimension().Exponents), To: fmt.Sprint(to.Dimension().Exponents)}
	}
	ratio, e := from.Factor().CheckedDiv(to.Factor())
	if e != nil {
		return Conversion{}, e
	}
	pi, e := checkedExponent(int64(from.Pi()) - int64(to.Pi()))
	if e != nil {
		return Conversion{}, e
	}
	if pi != 0 && (from.IsAffine() || to.IsAffine()) {
		return Conversion{}, &NoValueError{Reason: "the zero point of the conversion is not rational"}
	}
	zero, e := to.Offset().CheckedMul(to.Factor())
	if e != nil {
		return Conversion{}, e
	}
	zero, e = zero.CheckedDiv(from.Factor())
	if e != nil {
		return Conversion{}, e
	}
	zero, e = zero.CheckedSub(from.Offset())
	if e != nil {
		return Conversion{}, e
	}
	return newConversion(ratio, pi, zero), nil
}
