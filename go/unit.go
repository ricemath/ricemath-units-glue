package unitsglue

// Unit represents SI = (v + offset) * factor * pi^pi in its SI dimension.
// Its parts are immutable; NewUnit validates custom linear units.
type Unit struct {
	dimension Dimension
	pi        int32
	value     float64
	factor    *Rational
	offset    *Rational
}

// NewUnit defines a linear scale factor*pi^pi relative to coherent SI.
// InvalidInputError names factor when nonpositive (checked first); NoValueError
// rejects |pi| > 4 or a scale that is not finite and normal in float64.
func NewUnit(dimension Dimension, factor Rational, pi int32) (Unit, error) {
	if !factor.IsPositive() {
		return Unit{}, &InvalidInputError{Name: "factor", Reason: "must be greater than 0"}
	}
	value, err := factorValue[float64](factor, pi)
	if err != nil {
		return Unit{}, err
	}
	return unitFromParts(dimension, factor, pi, Rational{}, value), nil
}

func unitFromParts(dimension Dimension, factor Rational, pi int32, offset Rational, value float64) Unit {
	var off *Rational
	if !offset.IsZero() {
		off = &offset
	}
	return Unit{dimension: dimension, pi: pi, value: value, factor: &factor, offset: off}
}

// Dimension returns the seven SI exponents of the unit; it cannot fail.
func (u Unit) Dimension() Dimension { return u.dimension }

// Factor returns the positive, unitless rational part of the SI scale; no errors.
func (u Unit) Factor() Rational {
	if u.factor == nil {
		return Rational{}
	}
	return *u.factor
}

// Pi returns the dimensionless integer power of pi in the SI scale; no errors.
func (u Unit) Pi() int32 { return u.pi }

// Offset returns the exact additive offset in this unit, zero for linear units; no errors.
func (u Unit) Offset() Rational {
	if u.offset == nil {
		return Rational{}
	}
	return *u.offset
}

// Value returns the cached SI scale: rounded factor times rounded pi^pi, rounded
// to float64. With pi = 0 it has one rounding. It cannot fail.
func (u Unit) Value() float64 { return u.value }

// IsAffine reports offset != 0, identifying absolute temperature scales; no errors.
func (u Unit) IsAffine() bool { return u.offset != nil && !u.offset.IsZero() }

func factorValue[T Float](r Rational, pi int32) (T, error) {
	if pi < -4 || pi > 4 {
		return 0, &NoValueError{Reason: "the power of pi of the unit is larger than 4"}
	}
	return scaledValue[T](r, pi)
}

func scaledValue[T Float](r Rational, pi int32) (T, error) {
	x, ok := RationalToFloat[T](r)
	if !ok {
		return 0, unitNotFinite()
	}
	if pi == 0 {
		return x, nil
	}
	power, ok := piPower[T](pi)
	if !ok {
		return 0, unitNotFinite()
	}
	y := T(x * power)
	minimum := fromF64[T](0x1p-1022)
	if is32[T]() {
		minimum = fromF64[T](0x1p-126)
	}
	if !isFinite(y) || abs(y) < minimum {
		return 0, unitNotFinite()
	}
	return y, nil
}

func unitNotFinite() error {
	return &NoValueError{Reason: "the result is not a finite normal value of the type"}
}

// Conversion represents v -> (v - zero) * ratio * pi^pi between two units.
// Its parts are exact and immutable; unit algebra constructs valid maps.
type Conversion struct {
	ratio *Rational
	zero  *Rational
	pi    int32
}

func newConversion(ratio Rational, pi int32, zero Rational) Conversion {
	var z *Rational
	if !zero.IsZero() {
		z = &zero
	}
	return Conversion{ratio: &ratio, zero: z, pi: pi}
}

// Ratio returns the positive, unitless rational ratio of SI factors; no errors.
func (c Conversion) Ratio() Rational {
	if c.ratio == nil {
		return Rational{}
	}
	return *c.ratio
}

// Pi returns the dimensionless power of pi in the factor ratio; no errors.
func (c Conversion) Pi() int32 { return c.pi }

// Zero returns the value in the source unit that maps to zero in the target; no errors.
func (c Conversion) Zero() Rational {
	if c.zero == nil {
		return Rational{}
	}
	return *c.zero
}
