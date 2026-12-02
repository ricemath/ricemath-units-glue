package unitsglue

import (
	"testing"
)

// Given all algebra fixtures, when replayed in both precisions, then exact values and error names match.
func TestAlgebraReplay(t *testing.T) {
	algebraReplay[float64](t)
	algebraReplay[float32](t)
}

func algebraReplay[T Float](t *testing.T) {
	for _, c := range []struct {
		name   string
		f      any
		counts [3]int
	}{
		{"product", Product, [3]int{24, 6, 18}},
		{"quotient", Quotient, [3]int{24, 2, 22}},
		{"power", Power, [3]int{21, 8, 13}},
		{"root", Root, [3]int{18, 6, 12}},
		{"conversion", NewConversion, [3]int{23, 3, 0}},
		{"factor_value", FactorValue[T], [3]int{98, 0, 97}},
	} {
		if is32[T]() && c.name == "factor_value" {
			c.counts = [3]int{98, 1, 96}
		}
		r := replay[T](t, c.name, c.f)
		check(t, r.counts() == c.counts, r)
		t.Logf("%s %s: %+v", fileOf[T](), c.name, r)
	}
}

// Given unsigned integer powers, when exact roots are requested, then only exact powers succeed.
func TestRootExactRoots(t *testing.T) {
	for _, c := range [][3]string{
		{"0", "2", "0"},
		{"1", "5", "1"},
		{"1000000", "3", "100"},
		{"999999", "3", ""},
		{"100000000000000000000000000000000000000", "2", "10000000000000000000"},
		{"100000000000000000000000000000000000000", "19", "100"},
		{"340282366920938463463374607431768211455", "1", "340282366920938463463374607431768211455"},
		{"340282366920938463463374607431768211455", "2", ""},
		{"1", "2147483647", "1"},
	} {
		got, ok := exactRoot(rationalInteger(c[0]), fixtureInt(c[1]))
		check(t, ok == (c[2] != "") && (!ok || got.String() == c[2]), c)
	}
}

// Given perturbed results or missing rows, when replayed, then all failures use the required prefix.
func TestReplayRejectsWrongValues(t *testing.T) {
	for _, delta := range []float64{1e-6, 0x1p-40} {
		sink := &replayCapture{}
		r := replay[float64](sink, "factor_value", func(u *Unit) (float64, error) {
			v, e := FactorValue[float64](u)
			return v * (1 + delta), e
		})
		check(t, r.Rows == 98 && len(sink.messages) == 1 && len(sink.messages[0]) > 11 && sink.messages[0][:11] == "failed rows", sink.messages)
	}
	sink := &replayCapture{}
	replay[float64](sink, "absent", FactorValue[float64])
	check(t, len(sink.messages) == 1, sink.messages)
}
