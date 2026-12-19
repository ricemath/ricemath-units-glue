package unitsglue

import (
	"errors"
	"math"
	"math/big"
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
	var zeroUnit Unit
	check(t, zeroUnit.Dimension().IsDimensionless() && zeroUnit.Factor().IsZero() && zeroUnit.Pi() == 0, zeroUnit)
	check(t, zeroUnit.Offset().IsZero() && zeroUnit.Value() == 0 && !zeroUnit.IsAffine(), zeroUnit)
	var zeroConv Conversion
	check(t, zeroConv.Ratio().IsZero() && zeroConv.Pi() == 0 && zeroConv.Zero().IsZero(), zeroConv)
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

// Given signed i128 boundary records, when read back, then fields and roles stay exact.
func TestUnitSignedBoundaryRecords(t *testing.T) {
	top := new(big.Int).Sub(new(big.Int).Lsh(big.NewInt(1), 127), big.NewInt(1)).String()
	bottom := "-" + top
	maxR, minR := rationalTest(t, top, "1"), rationalTest(t, bottom, "1")
	inv := rationalTest(t, "1", top)
	length := NewDimension(0, 1, 0, 0, 0, 0, 0)
	u, err := NewUnit(length, maxR, 0)
	check(t, err == nil && u.Factor().String() == top+"/1" && u.Pi() == 0 && u.Offset().IsZero(), err)
	check(t, u.Factor().Numer().String() == top && u.Factor().Denom().String() == "1" && u.Dimension() == length, u)
	small, err := NewUnit(length, inv, 0)
	check(t, err == nil && small.Factor().String() == "1/"+top, err)
	// A negative factor stays invalid at the signed boundary.
	_, err = NewUnit(length, minR, 0)
	var input *InvalidInputError
	check(t, errors.As(err, &input) && input.Name == "factor", err)
	// Conversion fields keep the signed ratio and zero exactly.
	c := newConversion(minR, 8, maxR)
	check(t, c.Ratio().String() == bottom+"/1" && c.Zero().String() == top+"/1" && c.Pi() == 8, c)
	c = newConversion(inv, -8, minR)
	check(t, c.Ratio().String() == "1/"+top && c.Zero().String() == bottom+"/1" && c.Pi() == -8, c)
	// Exact conversion keeps the boundary value and reports overflow past it.
	m, err := FindUnit("m")
	check(t, err == nil, err)
	km, err := FindUnit("km")
	check(t, err == nil, err)
	got, err := ConvertExact(maxR, &m, &m)
	check(t, err == nil && got.String() == top+"/1", err)
	got, err = ConvertExact(minR, &m, &m)
	check(t, err == nil && got.String() == bottom+"/1", err)
	_, err = ConvertExact(maxR, &m, &km)
	check(t, err == nil, err)
	_, err = ConvertExact(maxR, &km, &m)
	check(t, errors.Is(err, ErrNoValue), err)
	_, err = ConvertExact(minR, &km, &m)
	check(t, errors.Is(err, ErrNoValue), err)
}

// Given prefix and argument records, when read, then exponents and role values are exact.
func TestUnitPrefixAndRoleValues(t *testing.T) {
	check(t, RoleInput == 0 && RoleOutput == 1 && Role(2).String() == "Role(2)", RoleOutput)
	for _, c := range []struct {
		symbol string
		want   int32
	}{{"k", 3}, {"m", -3}, {"da", 1}} {
		p, err := FindPrefix(c.symbol)
		check(t, err == nil && p.Symbol == c.symbol && p.Exponent == c.want, err)
	}
	seen := map[Role]bool{}
	for _, a := range signatureArguments {
		check(t, a.Role == RoleInput || a.Role == RoleOutput, a)
		seen[a.Role] = true
	}
	check(t, seen[RoleInput] && seen[RoleOutput], seen)
}
