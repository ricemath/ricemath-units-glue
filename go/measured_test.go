package unitsglue

import (
	"errors"
	"io/fs"
	"math"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"testing"
)

func bitsOf(s string) float64 {
	u, err := strconv.ParseUint(s, 16, 64)
	if err != nil {
		panic(err)
	}
	return math.Float64frombits(u)
}

// Given the Rust rows, when Go converts each, then value and std_dev have equal bits.
func TestMeasuredRowsReplay(t *testing.T) {
	name := os.Getenv("RICEMATH_UNITS_GLUE_MEASURED")
	if name == "" {
		missing(t, "RICEMATH_UNITS_GLUE_MEASURED (measured_results.tsv)")
		return
	}
	data, err := fs.ReadFile(os.DirFS(filepath.Dir(name)), filepath.Base(name))
	if err != nil {
		t.Fatal(err)
	}
	lines := strings.Split(strings.TrimRight(string(data), "\n"), "\n")
	if lines[len(lines)-1] != "END "+strconv.Itoa(len(lines)-1) || len(lines) < 1000 {
		t.Fatalf("bad END line or too few rows: %d", len(lines))
	}
	for _, line := range lines[:len(lines)-1] {
		f := strings.Split(line, "\t")
		m := Measured[float64]{Value: bitsOf(f[3]), StdDev: bitsOf(f[4])}
		got, err := ConvertTextU(m, f[1], f[2])
		if f[5] != "ok" {
			var e *InvalidInputError
			if !errors.As(err, &e) || e.Name != "std_dev" || !strings.Contains(err.Error(), "std_dev") {
				t.Fatalf("%s: want std_dev error, got %v", line, err)
			}
			continue
		}
		if err != nil {
			t.Fatalf("%s: %v", line, err)
		}
		if math.Float64bits(got.Value) != math.Float64bits(bitsOf(f[6])) ||
			math.Float64bits(got.StdDev) != math.Float64bits(bitsOf(f[7])) {
			t.Fatalf("%s: got %x %x", line, math.Float64bits(got.Value), math.Float64bits(got.StdDev))
		}
	}
}

// Given a plain call, when the measured call has std_dev 0, then the value has the plain bits.
func TestMeasuredZeroStdDevIsExact(t *testing.T) {
	plain, err := ConvertText(2.5, "km", "m")
	if err != nil {
		t.Fatal(err)
	}
	got, err := ConvertTextU(ExactMeasured(2.5), "km", "m")
	if err != nil || got.StdDev != 0 || math.Float64bits(got.Value) != math.Float64bits(plain) {
		t.Fatalf("got %v %v", got, err)
	}
}

// Given a temperature conversion, when it runs, then std_dev is scaled and no offset is added.
func TestMeasuredTemperatureDifference(t *testing.T) {
	got, err := ConvertTextU(Measured[float64]{Value: 32, StdDev: 1.8}, "degF", "degC")
	if err != nil || math.Abs(got.StdDev-1) > 1e-12 || got.Value != 0 {
		t.Fatalf("got %v %v", got, err)
	}
	neg, err := ConvertTextU(Measured[float64]{Value: 1, StdDev: 1}, "degC", "degF")
	if err != nil || math.Abs(neg.StdDev-1.8) > 1e-12 {
		t.Fatalf("got %v %v", neg, err)
	}
}

// Given a bad std_dev, when ConvertU or NewMeasured runs, then the error names std_dev.
func TestMeasuredBadStdDev(t *testing.T) {
	u, err := ParseUnit("m")
	if err != nil {
		t.Fatal(err)
	}
	for _, s := range []float64{-1, math.Inf(1), math.NaN()} {
		_, e1 := NewMeasured(1.0, s)
		_, e2 := ConvertU(Measured[float64]{Value: 1, StdDev: s}, &u, &u)
		for _, e := range []error{e1, e2} {
			var ie *InvalidInputError
			if !errors.As(e, &ie) || ie.Name != "std_dev" || !strings.Contains(e.Error(), "std_dev") {
				t.Fatalf("std_dev %v: got %v", s, e)
			}
		}
	}
	m, err := NewMeasured(1.0, math.Copysign(0, -1))
	if err != nil || math.Signbit(m.StdDev) {
		t.Fatalf("negative zero: %v %v", m, err)
	}
}
