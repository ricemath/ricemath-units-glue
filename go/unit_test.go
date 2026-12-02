package unitsglue

import (
	"errors"
	"math"
	"testing"
)

// Given exact parts, when units are constructed, then values and errors match Rust new_units.
func TestUnitNewUnits(t *testing.T) {
	one := rationalTest(t, "1", "1")
	length := NewDimension(0, 1, 0, 0, 0, 0, 0)
	inch, err := NewUnit(length, rationalTest(t, "127", "5000"), 0)
	check(t, err == nil && math.Float64bits(inch.Value()) == math.Float64bits(0.0254), err)
	check(t, inch.Dimension() == length && inch.Factor().String() == "127/5000", inch)
	for _, c := range []struct {
		factor Rational
		pi     int32
		want   error
	}{
		{Rational{}, 0, ErrInvalidInput},
		{rationalTest(t, "-1", "1"), 5, ErrInvalidInput},
		{one, 5, ErrNoValue},
		{one, math.MinInt32, ErrNoValue},
		{one, math.MaxInt32, ErrNoValue},
	} {
		_, err = NewUnit(length, c.factor, c.pi)
		check(t, errors.Is(err, c.want), err)
		if errors.Is(c.want, ErrInvalidInput) {
			var input *InvalidInputError
			check(t, errors.As(err, &input) && input.Name == "factor" && input.Reason == "must be greater than 0", err)
		} else {
			check(t, err.Error() == "no value: the power of pi of the unit is larger than 4", err)
		}
	}
	u, err := NewUnit(Dimension{}, one, 0)
	check(t, err == nil && !u.IsAffine() && u.Pi() == 0 && u.Offset().IsZero(), err)
	check(t, u.Factor().String() == "1/1" && u.Dimension().IsDimensionless() && u.Value() == 1, u)
	affine := unitFromParts(length, one, 0, rationalTest(t, "3", "2"), 1)
	check(t, affine.IsAffine() && affine.Offset().String() == "3/2", affine)
	// Returned rational parts cannot mutate the cached unit.
	inch.Factor().Numer().SetInt64(7)
	check(t, inch.Factor().String() == "127/5000" && inch.Value() == 0.0254, inch)
}

func TestConversionParts(t *testing.T) {
	c := newConversion(rationalTest(t, "1", "1"), 1, Rational{})
	check(t, c.Ratio().String() == "1/1" && c.Pi() == 1 && c.Zero().IsZero(), c)
	c = newConversion(rationalTest(t, "5", "7"), -8, rationalTest(t, "-3", "2"))
	check(t, c.Ratio().String() == "5/7" && c.Pi() == -8 && c.Zero().String() == "-3/2", c)
}

// Given rational scales, when evaluated, then both precisions match Rust values_of_factors.
func TestUnitValuesOfFactors(t *testing.T) {
	one := rationalTest(t, "1", "1")
	pi, err := factorValue[float64](one, 1)
	check(t, err == nil && math.Float64bits(pi) == math.Float64bits(math.Pi), err)
	_, err = factorValue[float32](one, -5)
	check(t, errors.Is(err, ErrNoValue), err)
	_, err = scaledValue[float32](one, -8)
	check(t, err == nil, err)
	_, err = scaledValue[float32](one, 9)
	check(t, errors.Is(err, ErrNoValue), err)
	for _, k := range []int32{-4, 0, 4} {
		u, e := NewUnit(Dimension{}, one, k)
		want, ok := piPower[float64](k)
		check(t, e == nil && ok && u.Value() == want, e)
	}
	// Exact 1/2^126 is normal in float32, but scaling by pi^-1 is not.
	tiny := rationalTest(t, "1", "85070591730234615865843651857942052864")
	_, err = scaledValue[float32](tiny, -1)
	check(t, errors.Is(err, ErrNoValue), err)
	huge := rationalTest(t, "170141183460469231731687303715884105727", "1")
	_, err = scaledValue[float32](huge, 1)
	check(t, errors.Is(err, ErrNoValue), err)
	_, err = scaledValue[float32](rationalTest(t, "1", "170141183460469231731687303715884105727"), 0)
	check(t, errors.Is(err, ErrNoValue), err)
	zero, err := scaledValue[float32](Rational{}, 0)
	check(t, err == nil && zero == 0, err)
	_, err = scaledValue[float32](Rational{}, 1)
	check(t, errors.Is(err, ErrNoValue), err)
}
