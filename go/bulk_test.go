package unitsglue

import (
	"errors"
	"math"
	"testing"
)

func bulkIndex(t *testing.T, symbol string) float64 {
	t.Helper()
	for i := range lookupUnits {
		if lookupUnits[i].Symbol == symbol {
			return float64(i)
		}
	}
	t.Fatalf("no unit %s", symbol)
	return 0
}

func TestBulkBadRowIsMarked(t *testing.T) {
	// Given a column with one bad row, then the good rows equal the plain call and the bad row has code 1.
	ft, m := bulkIndex(t, "ft"), bulkIndex(t, "m")
	values := []float64{1, math.NaN(), 2}
	out, status := make([]float64, 3), make([]int32, 3)
	if err := CallBatch(0, [][]float64{values, {ft}, {m}}, [][]float64{out}, status); err != nil {
		t.Fatal(err)
	}
	if status[0] != 0 || status[1] != StatusInvalidInput || status[2] != 0 || !math.IsNaN(out[1]) {
		t.Fatalf("status %v out %v", status, out)
	}
	from, fromStatus := bulkUnit(ft)
	to, toStatus := bulkUnit(m)
	if fromStatus != StatusOK || toStatus != StatusOK {
		t.Fatalf("unit status %d %d", fromStatus, toStatus)
	}
	for _, i := range []int{0, 2} {
		want, err := Convert(values[i], from, to)
		if err != nil {
			t.Fatal(err)
		}
		if math.Float64bits(want) != math.Float64bits(out[i]) {
			t.Fatalf("row %d", i)
		}
	}
}

func TestBulkThousandRowsOneCallAndConstant(t *testing.T) {
	// Given 1000 rows and a constant unit, then one call gives 1000 results equal to the repeated-constant call.
	ft, m := bulkIndex(t, "ft"), bulkIndex(t, "m")
	n := 1000
	values, out, status := make([]float64, n), make([]float64, n), make([]int32, n)
	rep := func(x float64) []float64 {
		c := make([]float64, n)
		for i := range c {
			c[i] = x
		}
		return c
	}
	for i := range values {
		values[i] = float64(i) * 0.25
	}
	if err := CallBatch(0, [][]float64{values, {ft}, {m}}, [][]float64{out}, status); err != nil {
		t.Fatal(err)
	}
	out2, status2 := make([]float64, n), make([]int32, n)
	if err := CallBatch(0, [][]float64{values, rep(ft), rep(m)}, [][]float64{out2}, status2); err != nil {
		t.Fatal(err)
	}
	for i := range out {
		if math.Float64bits(out[i]) != math.Float64bits(out2[i]) || status[i] != 0 || status2[i] != 0 {
			t.Fatalf("row %d", i)
		}
	}
}

func TestBulkEdgeLengthsAgreeWithC(t *testing.T) {
	// Given an empty column or a wrong length, then the outcome is the one of the C call (0 or -4).
	ft, m := bulkIndex(t, "ft"), bulkIndex(t, "m")
	if err := CallBatch(0, [][]float64{{}, {ft}, {m}}, [][]float64{{}}, []int32{}); err != nil {
		t.Fatal(err)
	}
	var bulk *BulkError
	err := CallBatch(0, [][]float64{{1, 2, 3}, {ft}, {m}}, [][]float64{make([]float64, 3)}, make([]int32, 2))
	if !errors.As(err, &bulk) || bulk.Code != -4 {
		t.Fatalf("%v", err)
	}
	err = CallBatch(0, [][]float64{{1, 2}, {ft, ft}, {m}}, [][]float64{make([]float64, 3)}, make([]int32, 3))
	if !errors.As(err, &bulk) || bulk.Code != -4 {
		t.Fatalf("%v", err)
	}
	if err := CallBatch(9, nil, nil, nil); !errors.As(err, &bulk) || bulk.Code != -1 {
		t.Fatalf("%v", err)
	}
}

func TestBulkOtherFunctions(t *testing.T) {
	// Given convert_u and factor_value, then rows equal the plain calls and a bad unit has code 4.
	ft, m := bulkIndex(t, "ft"), bulkIndex(t, "m")
	v, s := make([]float64, 2), make([]float64, 2)
	status := make([]int32, 2)
	if err := CallBatch(1, [][]float64{{1, 1}, {0.5}, {ft}, {m}}, [][]float64{v, s}, status); err != nil {
		t.Fatal(err)
	}
	from, fromStatus := bulkUnit(ft)
	to, toStatus := bulkUnit(m)
	if fromStatus != StatusOK || toStatus != StatusOK {
		t.Fatalf("unit status %d %d", fromStatus, toStatus)
	}
	want, err := ConvertU(Measured[float64]{Value: 1, StdDev: 0.5}, from, to)
	if err != nil {
		t.Fatal(err)
	}
	if v[0] != want.Value || s[0] != want.StdDev || status[0] != 0 {
		t.Fatal("convert_u")
	}
	out, st := make([]float64, 2), make([]int32, 2)
	if err := CallBatch(2, [][]float64{{m, 1e9}}, [][]float64{out}, st); err != nil {
		t.Fatal(err)
	}
	if st[0] != 0 || out[0] != 1 || st[1] != StatusUnknownUnit || !math.IsNaN(out[1]) {
		t.Fatalf("%v %v", st, out)
	}
	if BulkFind("convert_u") != 1 || BulkFind("none") != -1 {
		t.Fatal("find")
	}
}
