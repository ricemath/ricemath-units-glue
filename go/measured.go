package unitsglue

// Measured is a value with its standard deviation StdDev, in the unit of Value.
// StdDev 0 means an exact value.
type Measured[T Float] struct{ Value, StdDev T }

func checkStdDev[T Float](s T) error {
	if !isFinite(s) {
		return &InvalidInputError{Name: "std_dev", Reason: "must be finite"}
	}
	if s < 0 {
		return &InvalidInputError{Name: "std_dev", Reason: "must not be negative"}
	}
	return nil
}

// NewMeasured returns a Measured. InvalidInputError names std_dev for a negative,
// infinite or NaN standard deviation. Negative zero is stored as zero.
func NewMeasured[T Float](value, stdDev T) (Measured[T], error) {
	if err := checkStdDev(stdDev); err != nil {
		return Measured[T]{}, err
	}
	return Measured[T]{Value: value, StdDev: abs(stdDev)}, nil
}

// ExactMeasured returns a Measured with StdDev 0.
func ExactMeasured[T Float](value T) Measured[T] { return Measured[T]{Value: value} }

// ConvertU converts a value and its standard deviation. The value has the bits of
// Convert. StdDev is multiplied by the absolute value of the rounded ratio; the offset
// of a temperature unit is never added. InvalidInputError names std_dev for a bad
// standard deviation (checked first) and for a result that is not finite.
func ConvertU[T Float](m Measured[T], from, to *Unit) (Measured[T], error) {
	if err := checkStdDev(m.StdDev); err != nil {
		return Measured[T]{}, err
	}
	y, r, err := convertParts(m.Value, from, to)
	if err != nil {
		return Measured[T]{}, err
	}
	s := T(abs(m.StdDev) * abs(r))
	if !isFinite(s) {
		return Measured[T]{}, &InvalidInputError{Name: "std_dev", Reason: "the converted value is too large"}
	}
	return Measured[T]{Value: y, StdDev: s}, nil
}

// ConvertTextU is ConvertU with unit text, like ConvertText.
func ConvertTextU[T Float](m Measured[T], from, to string) (Measured[T], error) {
	if err := checkStdDev(m.StdDev); err != nil {
		return Measured[T]{}, err
	}
	if !isFinite(m.Value) {
		return Measured[T]{}, &InvalidInputError{Name: "value", Reason: "must be finite"}
	}
	a, err := ParseUnit(from)
	if err != nil {
		return Measured[T]{}, err
	}
	b, err := ParseUnit(to)
	if err != nil {
		return Measured[T]{}, err
	}
	return ConvertU(m, &a, &b)
}
