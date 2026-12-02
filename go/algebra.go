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

// algebraUnit selects the first error from independent, immutable calculations.
func algebraUnit(d Dimension, f Rational, pi int32, checks ...error) (Unit, error) {
	for _, e := range checks {
		if e != nil {
			return Unit{}, e
		}
	}
	return NewUnit(d, f, pi)
}

// Product returns a*b in SI, adding dimensions and pi powers. InvalidInputError
// names affine a then b; NoValueError rejects exponent, rational or pi overflow.
func Product(a *Unit, b *Unit) (Unit, error) {
	return algebraBinary(a, b, Dimension.Mul, Rational.CheckedMul, 1)
}

// Quotient returns a/b in SI. InvalidInputError names affine a then b;
// NoValueError rejects exponent, rational or pi overflow.
func Quotient(a *Unit, b *Unit) (Unit, error) {
	return algebraBinary(a, b, Dimension.Div, Rational.CheckedDiv, -1)
}

func algebraBinary(a, b *Unit, dimension func(Dimension, Dimension) (Dimension, error), factor func(Rational, Rational) (Rational, error), sign int64) (Unit, error) {
	ae, be := linear(a, "a"), linear(b, "b")
	d, de := dimension(a.Dimension(), b.Dimension())
	f, fe := factor(a.Factor(), b.Factor())
	pi, pe := checkedExponent(int64(a.Pi()) + sign*int64(b.Pi()))
	return algebraUnit(d, f, pi, ae, be, de, fe, pe)
}

// Power returns the SI unit u^k for dimensionless integer k. InvalidInputError
// rejects affine u even at k=0; NoValueError rejects exponent, rational or pi overflow.
func Power(u *Unit, k int32) (Unit, error) {
	ue := linear(u, "u")
	d, de := u.Dimension().Powi(k)
	f, fe := u.Factor().CheckedPowi(k)
	pi, pe := checkedExponent(int64(u.Pi()) * int64(k))
	return algebraUnit(d, f, pi, ue, de, fe, pe)
}

// exactRoot uses bounded binary search on nonnegative x and positive n.
func exactRoot(x *big.Int, n int32) (*big.Int, bool) {
	if x.BitLen() <= 1 {
		return new(big.Int).Set(x), true
	}
	if int64(n) > int64(x.BitLen()) {
		return nil, false
	}
	lo := new(big.Int)
	hi := new(big.Int).Lsh(big.NewInt(1), uint(x.BitLen()/int(n)+1))
	for lo.Cmp(hi) < 0 {
		mid := new(big.Int).Rsh(new(big.Int).Add(lo, hi), 1)
		p := new(big.Int).Exp(mid, big.NewInt(int64(n)), nil)
		if p.Cmp(x) < 0 {
			lo.Add(mid, big.NewInt(1))
		} else {
			hi.Set(mid)
		}
	}
	return lo, new(big.Int).Exp(lo, big.NewInt(int64(n)), nil).Cmp(x) == 0
}

// Root returns the exact SI unit u^(1/n). InvalidInputError names affine u,
// then n<1, then u for inexact dimensions, pi power or rational roots.
func Root(u *Unit, n int32) (Unit, error) {
	if e := linear(u, "u"); e != nil {
		return Unit{}, e
	}
	if n < 1 {
		return Unit{}, &InvalidInputError{Name: "n", Reason: "must be 1 or greater"}
	}
	d, e := u.Dimension().PowRatio(1, n)
	f := u.Factor()
	num, numOK := exactRoot(new(big.Int).Abs(f.Numer()), n)
	den, denOK := exactRoot(f.Denom(), n)
	if e != nil || u.Pi()%n != 0 || !numOK || !denOK {
		return Unit{}, &InvalidInputError{Name: "u", Reason: "the root of the unit is not exact"}
	}
	r, e := NewRational(num, den)
	return algebraUnit(d, r, u.Pi()/n, e)
}

// FactorValue returns the coherent SI scale: rounded rational times rounded pi^pi.
// NoValueError rejects |pi|>4 or nonnormal/nonfinite intermediates or results.
func FactorValue[T Float](u *Unit) (T, error) { return factorValue[T](u.Factor(), u.Pi()) }

// NewConversion maps source to target units: (v-zero)*ratio*pi^pi, ratio=from.factor/to.factor,
// zero=to.offset/ratio-from.offset. DimensionMismatchError rejects unlike SI dimensions;
// NoValueError rejects rational overflow or affine maps with differing pi powers.
func NewConversion(from *Unit, to *Unit) (Conversion, error) {
	if from.Dimension() != to.Dimension() {
		return Conversion{}, &DimensionMismatchError{From: fmt.Sprint(from.Dimension().Exponents), To: fmt.Sprint(to.Dimension().Exponents)}
	}
	ratio, re := from.Factor().CheckedDiv(to.Factor())
	pi, pe := checkedExponent(int64(from.Pi()) - int64(to.Pi()))
	var affine error
	if pi != 0 && (from.IsAffine() || to.IsAffine()) {
		affine = &NoValueError{Reason: "the zero point of the conversion is not rational"}
	}
	zero, me := to.Offset().CheckedMul(to.Factor())
	zero, de := zero.CheckedDiv(from.Factor())
	zero, se := zero.CheckedSub(from.Offset())
	for _, e := range []error{re, pe, affine, me, de, se} {
		if e != nil {
			return Conversion{}, e
		}
	}
	return newConversion(ratio, pi, zero), nil
}
