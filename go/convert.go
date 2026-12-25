package unitsglue

// Convert maps a finite value from source to target units as (value-zero)*ratio*pi^pi,
// rounding the ratio and zero to T first. InvalidInputError names nonfinite value
// before DimensionMismatchError; NoValueError rejects an overflowing exact map,
// a nonnormal ratio or zero (except zero), or a nonfinite result. Subnormal results are valid.
func Convert[T Float](value T, from, to *Unit) (T, error) {
	y, _, err := convertParts(value, from, to)
	return y, err
}

// convertParts returns the converted value and the rounded ratio (with the power of pi).
func convertParts[T Float](value T, from, to *Unit) (y, r T, err error) {
	if !isFinite(value) {
		return 0, 0, &InvalidInputError{Name: "value", Reason: "must be finite"}
	}
	c, err := NewConversion(from, to)
	if err != nil {
		return 0, 0, err
	}
	r, err = scaledValue[T](c.Ratio(), c.Pi())
	if err != nil {
		return 0, 0, err
	}
	z, ok := RationalToFloat[T](c.Zero())
	if !ok {
		return 0, 0, unitNotFinite()
	}
	y = T(value-z) * r
	if !isFinite(y) {
		return 0, 0, unitNotFinite()
	}
	return y, r, nil
}

// ConvertExact maps a rational value from source to target units as (value-zero)*ratio.
// DimensionMismatchError precedes NoValueError for map overflow, nonzero pi power
// (even for a zero result), or checked rational subtraction/multiplication overflow.
func ConvertExact(value Rational, from, to *Unit) (Rational, error) {
	c, err := NewConversion(from, to)
	if err != nil {
		return Rational{}, err
	}
	if c.Pi() != 0 {
		return Rational{}, &NoValueError{Reason: "the conversion contains a nonzero power of pi"}
	}
	difference, err := value.CheckedSub(c.Zero())
	if err != nil {
		return Rational{}, err
	}
	return difference.CheckedMul(c.Ratio())
}
