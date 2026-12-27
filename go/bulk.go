package unitsglue

import (
	"errors"
	"fmt"
	"math"
)

// Status codes of one row of a bulk call. They equal the codes of the C bulk call.
const (
	StatusOK                int32 = 0 // The row is valid.
	StatusInvalidInput      int32 = 1 // A value or a standard deviation is not valid.
	StatusDimensionMismatch int32 = 2 // The two units have different dimensions.
	StatusNoValue           int32 = 3 // The arguments are valid but a result does not fit.
	StatusUnknownUnit       int32 = 4 // A unit index is not in the unit table.
	StatusOther             int32 = 5 // Any other error of the plain function.
)

// BulkError is an error in the call itself. Nothing is written when it is returned.
// Code is -1 (unknown function), -2 (input count), -3 (output count) or -4 (a column
// of a wrong length), the same as the return code of the C bulk call.
type BulkError struct {
	Code   int
	Reason string
}

func (e *BulkError) Error() string { return fmt.Sprintf("bulk call code %d: %s", e.Code, e.Reason) }

// BulkFunction is one function of the bulk table.
type BulkFunction struct {
	ID      uint32
	Name    string
	Inputs  []string
	Outputs []string
}

// BulkFunctions returns the table of bulk functions. The table equals the table of the
// Rust crate; the id of a function is its position.
func BulkFunctions() []BulkFunction {
	return []BulkFunction{
		{0, "convert", []string{"value", "from", "to"}, []string{"result"}},
		{1, "convert_u", []string{"value", "std_dev", "from", "to"}, []string{"value", "std_dev"}},
		{2, "factor_value", []string{"unit"}, []string{"value"}},
	}
}

// BulkFind returns the id of a bulk function from its name, or -1.
func BulkFind(name string) int {
	for _, f := range BulkFunctions() {
		if f.Name == name {
			return int(f.ID)
		}
	}
	return -1
}

// BulkStatus maps an error of a plain function to a row status code.
func BulkStatus(err error) int32 {
	var invalid *InvalidInputError
	var mismatch *DimensionMismatchError
	var none *NoValueError
	switch {
	case errors.As(err, &invalid):
		return StatusInvalidInput
	case errors.As(err, &mismatch):
		return StatusDimensionMismatch
	case errors.As(err, &none):
		return StatusNoValue
	default:
		return StatusOther
	}
}

// bulkUnit returns the unit at an index of the unit table, given as a real number.
func bulkUnit(index float64) (unit *Unit, status int32) {
	if index >= 0 && index < float64(len(lookupUnits)) && index == math.Trunc(index) {
		return &lookupUnits[int(index)].Unit, StatusOK
	}
	return nil, StatusUnknownUnit
}

func bulkAt(column []float64, i int) float64 {
	if len(column) == 1 {
		return column[0]
	}
	if i < len(column) {
		return column[i]
	}
	return 0
}

// CallBatch runs a function of the bulk table on many rows with one public call. The
// loop is inside the library. The number of rows is len(status). An input of length 1 is
// used for every row. A bad row has NaN in each result and its code in status; the other
// rows are correct. Each row has the bits of the plain function. A unit is its index in
// the unit table, written as a real number.
func CallBatch(function uint32, inputs, outputs [][]float64, status []int32) error {
	if int(function) >= len(BulkFunctions()) {
		return &BulkError{-1, "unknown function"}
	}
	entry := BulkFunctions()[function]
	if len(inputs) != len(entry.Inputs) {
		return &BulkError{-2, "wrong number of input columns"}
	}
	if len(outputs) != len(entry.Outputs) {
		return &BulkError{-3, "wrong number of output columns"}
	}
	rows := len(status)
	for _, c := range inputs {
		if len(c) != rows && len(c) != 1 {
			return &BulkError{-4, "an input column has a wrong length"}
		}
	}
	for _, c := range outputs {
		if len(c) != rows {
			return &BulkError{-4, "an output column has a wrong length"}
		}
	}
	nan := math.NaN()
	for i := range status {
		var v [4]float64
		for k, c := range inputs {
			v[k] = bulkAt(c, i)
		}
		r, code := bulkRow(entry.ID, v)
		if code != StatusOK {
			r = [2]float64{nan, nan}
		}
		for k := range outputs {
			outputs[k][i] = r[k]
		}
		status[i] = code
	}
	return nil
}

func bulkRow(id uint32, v [4]float64) (out [2]float64, status int32) {
	switch id {
	case 0:
		if !isFinite(v[0]) {
			return [2]float64{}, StatusInvalidInput
		}
		from, c := bulkUnit(v[1])
		if c != StatusOK {
			return [2]float64{}, c
		}
		to, c := bulkUnit(v[2])
		if c != StatusOK {
			return [2]float64{}, c
		}
		y, err := Convert(v[0], from, to)
		if err != nil {
			return [2]float64{}, BulkStatus(err)
		}
		return [2]float64{y, 0}, StatusOK
	case 1:
		m, err := NewMeasured(v[0], v[1])
		if err != nil {
			return [2]float64{}, BulkStatus(err)
		}
		if !isFinite(v[0]) {
			return [2]float64{}, StatusInvalidInput
		}
		from, c := bulkUnit(v[2])
		if c != StatusOK {
			return [2]float64{}, c
		}
		to, c := bulkUnit(v[3])
		if c != StatusOK {
			return [2]float64{}, c
		}
		r, err := ConvertU(m, from, to)
		if err != nil {
			return [2]float64{}, BulkStatus(err)
		}
		return [2]float64{r.Value, r.StdDev}, StatusOK
	default:
		u, c := bulkUnit(v[0])
		if c != StatusOK {
			return [2]float64{}, c
		}
		y, err := FactorValue[float64](u)
		if err != nil {
			return [2]float64{}, BulkStatus(err)
		}
		return [2]float64{y, 0}, StatusOK
	}
}
