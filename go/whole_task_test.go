package unitsglue

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"
)

// Given the shared table replay, when ConvertTable runs, then results and summary match Rust.
func TestConvertTableReplay(t *testing.T) {
	data := string(repoFile(t, "tests/data/plain_api.tsv"))
	var expected string
	for _, line := range strings.Split(data, "\n") {
		if value, ok := strings.CutPrefix(line, "table_run()\t"); ok {
			expected = value
		}
	}
	if expected == "" {
		t.Fatal("table_run replay absent")
	}
	out, rowErrors := make([]float64, 3), make([]error, 3)
	s, err := ConvertTable([]float64{310.7, -45.3, 0.77}, []string{"ft", "nope", "in"}, "m", out, rowErrors)
	if err != nil {
		t.Fatal(err)
	}
	dimension := strings.ReplaceAll(fmt.Sprint(s.Dimension.Exponents), " ", ", ")
	results := strings.ReplaceAll(fmt.Sprint(out), " ", ", ")
	got := fmt.Sprintf("(Ok(TableSummary { converted: %d, failed: %d, first_failed: Some(%d), dimension: Dimension { exponents: %s } }), %s)", s.Converted, s.Failed, s.FirstFailed, dimension, results)
	if got != expected {
		t.Fatalf("got %s want %s", got, expected)
	}
	if rowErrors[0] != nil || !errors.Is(rowErrors[1], ErrUnknownUnit) || rowErrors[2] != nil {
		t.Fatal(rowErrors)
	}
}

// Given invalid call shapes or target text, when conversion starts, then output buffers stay unchanged.
func TestConvertTableValidation(t *testing.T) {
	for _, tc := range []struct {
		name, target      string
		from              []string
		outLen, errorsLen int
		field             string
	}{
		{"from", "bad", nil, 1, 1, "from_units"},
		{"target", "bad", []string{"m"}, 0, 0, ""},
		{"out", "m", []string{"m"}, 0, 0, "out"},
		{"errors", "m", []string{"m"}, 1, 0, "errors"},
	} {
		t.Run(tc.name, func(t *testing.T) {
			out, rowErrors := []float64{42}, []error{ErrNoValue}
			_, err := ConvertTable([]float64{1}, tc.from, tc.target, out[:tc.outLen], rowErrors[:tc.errorsLen])
			if tc.field == "" {
				if !errors.Is(err, ErrUnknownUnit) {
					t.Fatal(err)
				}
			} else {
				var invalid *InvalidInputError
				if !errors.As(err, &invalid) || invalid.Name != tc.field || invalid.Reason != "must have the length of values" {
					t.Fatal(err)
				}
			}
			if out[0] != 42 || !errors.Is(rowErrors[0], ErrNoValue) {
				t.Fatal("buffers changed")
			}
		})
	}
}

// Given empty, affine, repeated invalid and nonfinite rows, when converted, then errors stay local.
func TestConvertTableEdges(t *testing.T) {
	s, err := ConvertTable[float64](nil, nil, "m", nil, nil)
	if err != nil || s.Converted != 0 || s.Failed != 0 || s.FirstFailed != -1 {
		t.Fatalf("%+v %v", s, err)
	}
	values := []float64{32, 212, 1, 2, math.NaN(), 1.7e308}
	from := []string{"degF", "degF", "bad", "bad", "K", "K"}
	out, rowErrors := make([]float64, len(values)), make([]error, len(values))
	s, err = ConvertTable(values, from, "degC", out, rowErrors)
	if err != nil || s.Converted != 3 || s.Failed != 3 || s.FirstFailed != 2 {
		t.Fatalf("%+v %v", s, err)
	}
	for i, value := range values {
		unit, parseErr := ParseUnit(from[i])
		target, targetErr := ParseUnit("degC")
		if targetErr != nil {
			t.Fatal(targetErr)
		}
		want, wantErr := Convert(value, &unit, &target)
		if parseErr != nil {
			wantErr = parseErr
		}
		if wantErr != nil {
			if rowErrors[i] == nil || rowErrors[i].Error() != wantErr.Error() || !math.IsNaN(out[i]) {
				t.Fatalf("row %d: %v", i, rowErrors[i])
			}
		} else if rowErrors[i] != nil || math.Float64bits(out[i]) != math.Float64bits(want) {
			t.Fatalf("row %d", i)
		}
	}
}

// Given invalid source units, dimensions and an overflowing result, when a table runs, then later good rows still succeed.
func TestConvertTableFailuresAndErrorReset(t *testing.T) {
	values := []float64{1, 1.7e308, 1, 2}
	from := []string{"kg", "km", "m", "m"}
	out := make([]float64, len(values))
	rowErrors := []error{ErrNoValue, ErrNoValue, ErrNoValue, ErrNoValue}
	s, err := ConvertTable(values, from, "m", out, rowErrors)
	if err != nil || s.Converted != 2 || s.Failed != 2 || s.FirstFailed != 0 {
		t.Fatalf("%+v %v", s, err)
	}
	if !errors.Is(rowErrors[0], ErrDimensionMismatch) || !errors.Is(rowErrors[1], ErrNoValue) {
		t.Fatal(rowErrors)
	}
	if !math.IsNaN(out[0]) || !math.IsNaN(out[1]) || out[2] != 1 || out[3] != 2 || rowErrors[2] != nil || rowErrors[3] != nil {
		t.Fatalf("%v %v", out, rowErrors)
	}
}
