package unitsglue

import "math"

// TableSummary counts the results of a table conversion and records the target dimension.
// FirstFailed is the zero-based first failed row, or -1 when every row succeeded.
type TableSummary struct {
	Converted, Failed int
	FirstFailed       int
	Dimension         Dimension
}

// ConvertTable converts values with individual source unit texts into one target unit.
// All slices must have the length of values. Validation checks fromUnits, toUnit,
// out, then rowErrors; a call error leaves both output slices unchanged.
// A bad row writes NaN and its error, while a good row clears its error.
// Empty input is valid. Consecutive equal source texts reuse their parsed unit.
// Each row calls ParseUnit and Convert; affine temperatures follow those functions.
func ConvertTable[T Float](values []T, fromUnits []string, toUnit string, out []T, rowErrors []error) (TableSummary, error) {
	var result TableSummary
	if len(fromUnits) != len(values) {
		return result, &InvalidInputError{Name: "from_units", Reason: "must have the length of values"}
	}
	target, err := ParseUnit(toUnit)
	if err != nil {
		return result, err
	}
	if len(out) != len(values) {
		return result, &InvalidInputError{Name: "out", Reason: "must have the length of values"}
	}
	if len(rowErrors) != len(values) {
		return result, &InvalidInputError{Name: "errors", Reason: "must have the length of values"}
	}
	result.FirstFailed, result.Dimension = -1, target.Dimension()
	var previous string
	var source Unit
	var parseErr error
	for i, value := range values {
		text := fromUnits[i]
		if i == 0 || text != previous {
			source, parseErr = ParseUnit(text)
			previous = text
		}
		rowErr := parseErr
		var converted T
		if rowErr == nil {
			converted, rowErr = Convert(value, &source, &target)
		}
		rowErrors[i] = rowErr
		if rowErr == nil {
			out[i] = converted
			result.Converted++
		} else {
			out[i] = T(math.NaN())
			result.Failed++
			if result.FirstFailed < 0 {
				result.FirstFailed = i
			}
		}
	}
	return result, nil
}
