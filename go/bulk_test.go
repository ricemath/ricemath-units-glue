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

func statsNear(a, b float64) bool { return math.Abs(a-b) <= 1e-9*math.Max(1, math.Abs(b)) }

func statsRun(t *testing.T, values []float64, ft, m float64, st *BulkStats, first uint64) (out []float64, status []int32) {
	t.Helper()
	out, status = make([]float64, len(values)), make([]int32, len(values))
	if err := CallBatchStats(0, [][]float64{values, {ft}, {m}}, [][]float64{out}, status, st, first); err != nil {
		t.Fatal(err)
	}
	return out, status
}

// checkPlainFields compares the named fields with a plain pass over the good results.
func checkPlainFields(t *testing.T, c ColumnStats, out, plain []float64, status []int32) {
	t.Helper()
	var sum, lo, hi float64
	lo, hi = math.Inf(1), math.Inf(-1)
	good := 0
	for i := range out {
		if math.Float64bits(out[i]) != math.Float64bits(plain[i]) && status[i] == 0 {
			t.Fatalf("row %d changed", i)
		}
		if status[i] != 0 {
			continue
		}
		good++
		sum += out[i]
		lo, hi = math.Min(lo, out[i]), math.Max(hi, out[i])
	}
	mean := sum / float64(good)
	var sq float64
	for i := range out {
		if status[i] == 0 {
			sq += (out[i] - mean) * (out[i] - mean)
		}
	}
	if c.Count != uint64(good) || c.Failed != 1 || !statsNear(c.Mean, mean) || !statsNear(c.StdDev, math.Sqrt(sq/float64(good-1))) {
		t.Fatalf("fields %+v", c)
	}
	if c.Min != lo || c.Max != hi || out[c.MinRow] != lo || out[c.MaxRow] != hi {
		t.Fatalf("extremes %+v", c)
	}
}

// Given a column with one bad row, when CallBatchStats runs, then the named fields equal a plain
// sum of the results, the results equal CallBatch, and merge equals the joined input.
func TestBulkStatsNamedFieldsAndMerge(t *testing.T) {
	ft, m := bulkIndex(t, "ft"), bulkIndex(t, "m")
	n := 1000
	values := make([]float64, n)
	for i := range values {
		values[i] = float64(i%37)*0.25 + float64(i)*0.001
	}
	values[7] = math.NaN()
	st := NewBulkStats(1)
	out, status := statsRun(t, values, ft, m, st, 0)
	plain, plainStatus := make([]float64, n), make([]int32, n)
	if err := CallBatch(0, [][]float64{values, {ft}, {m}}, [][]float64{plain}, plainStatus); err != nil {
		t.Fatal(err)
	}
	c := st.Column(0)
	checkPlainFields(t, c, out, plain, status)
	a, b := NewBulkStats(1), NewBulkStats(1)
	statsRun(t, values[:400], ft, m, a, 0)
	statsRun(t, values[400:], ft, m, b, 400)
	g := MergeBulkStats(a, b).Column(0)
	if g.Count != c.Count || g.Failed != c.Failed || !statsNear(g.Mean, c.Mean) || !statsNear(g.StdDev, c.StdDev) || g.MinRow != c.MinRow || g.MaxRow != c.MaxRow {
		t.Fatalf("merge %+v want %+v", g, c)
	}
	chunk := NewBulkStats(1)
	statsRun(t, values[:400], ft, m, chunk, 0)
	statsRun(t, values[400:], ft, m, chunk, 400)
	if h := chunk.Column(0); h.Count != c.Count || !statsNear(h.Mean, c.Mean) {
		t.Fatalf("chunks %+v", h)
	}
}

// Given an empty input or one element, then the fields are the edge case of the Rust result;
// a wrong column count is code -7 and writes nothing.
func TestBulkStatsEdgeCases(t *testing.T) {
	ft, m := bulkIndex(t, "ft"), bulkIndex(t, "m")
	e := NewBulkStats(1)
	statsRun(t, nil, ft, m, e, 0)
	c := e.Column(0)
	if c.Count != 0 || c.Failed != 0 || !math.IsNaN(c.Mean) || !math.IsNaN(c.StdDev) || !math.IsNaN(c.Min) || !math.IsNaN(c.Max) {
		t.Fatalf("empty %+v", c)
	}
	one := NewBulkStats(1)
	out, _ := statsRun(t, []float64{2}, ft, m, one, 0)
	d := one.Column(0)
	if d.Count != 1 || d.Mean != out[0] || !math.IsNaN(d.StdDev) || d.Min != d.Max {
		t.Fatalf("one %+v", d)
	}
	if got := MergeBulkStats(e, one).Column(0); got.Count != 1 || got.Mean != d.Mean {
		t.Fatalf("merge with empty %+v", got)
	}
	out2, status2 := []float64{-1}, []int32{-1}
	err := CallBatchStats(0, [][]float64{{1}, {ft}, {m}}, [][]float64{out2}, status2, NewBulkStats(2), 0)
	var be *BulkError
	if !errors.As(err, &be) || be.Code != -7 || out2[0] != -1 || status2[0] != -1 {
		t.Fatalf("column count: %v", err)
	}
}
