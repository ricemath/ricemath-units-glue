package unitsglue

import (
	"math"
	"math/big"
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
		f      func(*Unit, *Unit) (Unit, error)
		counts [3]int
	}{
		{"product", Product, [3]int{24, 6, 18}}, {"quotient", Quotient, [3]int{24, 2, 22}},
	} {
		r := replayUnits[T](t, c.name, c.f)
		check(t, r.counts() == c.counts, r)
		t.Logf("%s %s: %+v", fileOf[T](), c.name, r)
	}
	for _, c := range []struct {
		name   string
		f      func(*Unit, int32) (Unit, error)
		counts [3]int
	}{
		{"power", Power, [3]int{21, 8, 13}}, {"root", Root, [3]int{18, 6, 12}},
	} {
		r := replayInt[T](t, c.name, c.f)
		check(t, r.counts() == c.counts, r)
		t.Logf("%s %s: %+v", fileOf[T](), c.name, r)
	}
	r := replayConversion[T](t, "conversion", NewConversion)
	check(t, r.counts() == [3]int{23, 3, 0}, r)
	t.Logf("%s conversion: %+v", fileOf[T](), r)
	r = replayFactor[T](t, "factor_value", FactorValue[T])
	want := [3]int{98, 0, 97}
	if is32[T]() {
		want = [3]int{98, 1, 96}
	}
	check(t, r.counts() == want, r)
	t.Logf("%s factor_value: %+v", fileOf[T](), r)
}

// Given linear units, when combined, then dimensions add, products commute, and roots undo powers.
func TestProductQuotientPowerRootProperties(t *testing.T) {
	for _, a := range []string{"lbf", "in", "BTU_IT", "h", "k|m", "deg", "gal", "psi", "u|s", "mol"} {
		ua := unitOf(t, a)
		for _, b := range []string{"lbf", "in", "BTU_IT", "h", "k|m", "deg", "gal", "psi", "u|s", "mol"} {
			ub := unitOf(t, b)
			p, e := Product(&ua, &ub)
			check(t, e == nil, e)
			d, e := ua.Dimension().Mul(ub.Dimension())
			check(t, e == nil && p.Dimension() == d, e)
			reverse, e := Product(&ub, &ua)
			check(t, e == nil && unitText(p) == unitText(reverse), e)
			q, e := Quotient(&ua, &ub)
			check(t, e == nil, e)
			inv, e := Power(&ub, -1)
			check(t, e == nil, e)
			got, e := Product(&ua, &inv)
			check(t, e == nil && unitText(q) == unitText(got), e)
		}
		for n := int32(1); n <= 3; n++ {
			if p, e := Power(&ua, n); e == nil {
				r, e := Root(&p, n)
				check(t, e == nil && unitText(r) == unitText(ua), e)
			}
		}
		p, e := Power(&ua, 0)
		check(t, e == nil && unitText(p) == unitText(unitOf(t, "1")), e)
	}
	check(t, unitOf(t, "N m").Dimension() == NewDimension(1, 2, -2, 0, 0, 0, 0), "energy")
}

// Given reversible maps, when composed, then ratios multiply to one and zero points agree.
func TestNewConversionProperties(t *testing.T) {
	for _, s := range []string{"degF,degC", "K,degF", "psi,atm", "deg,rad"} {
		a, b := unitPair(t, s)
		ab, e := NewConversion(&a, &b)
		check(t, e == nil, e)
		ba, e := NewConversion(&b, &a)
		check(t, e == nil, e)
		r, e := ab.Ratio().CheckedMul(ba.Ratio())
		check(t, e == nil && r.String() == "1/1" && ab.Pi() == -ba.Pi(), e)
		z, e := (Rational{}).CheckedSub(ab.Zero())
		check(t, e == nil, e)
		z, e = z.CheckedMul(ab.Ratio())
		check(t, e == nil, e)
		if ab.Pi() == 0 {
			check(t, z.String() == ba.Zero().String(), s)
		}
	}
}

// Given unsigned integer powers, when exact roots are requested, then only exact powers succeed.
func TestRootExactRoots(t *testing.T) {
	for _, c := range []struct {
		x    string
		n    int32
		want string
	}{
		{"0", 2, "0"},
		{"1", 5, "1"},
		{"1000000", 3, "100"},
		{"999999", 3, ""},
		{"100000000000000000000000000000000000000", 2, "10000000000000000000"},
		{"100000000000000000000000000000000000000", 19, "100"},
		{"340282366920938463463374607431768211455", 1, "340282366920938463463374607431768211455"},
		{"340282366920938463463374607431768211455", 2, ""},
		{"1", math.MaxInt32, "1"},
	} {
		x, _ := new(big.Int).SetString(c.x, 10)
		got, ok := exactRoot(x, c.n)
		check(t, ok == (c.want != ""), c)
		if ok {
			check(t, got.String() == c.want, c)
		}
	}
}

// Given perturbed results or missing rows, when replayed, then all failures use the required prefix.
func TestReplayRejectsWrongValues(t *testing.T) {
	for _, delta := range []float64{1e-6, 0x1p-40} {
		sink := &replayCapture{}
		r := replayFactor[float64](sink, "factor_value", func(u *Unit) (float64, error) {
			v, e := FactorValue[float64](u)
			return v * (1 + delta), e
		})
		check(t, r.Rows == 98 && len(sink.messages) == 1 && len(sink.messages[0]) > 11 && sink.messages[0][:11] == "failed rows", sink.messages)
	}
	sink := &replayCapture{}
	replayFactor[float64](sink, "absent", FactorValue[float64])
	check(t, len(sink.messages) == 1, sink.messages)
}

// Given invalid operands, when algebra runs, then checks preserve signature order and error names.
func TestRootProductPowerNewConversionChecks(t *testing.T) {
	c, m, deg := unitOf(t, "degC"), unitOf(t, "m"), unitOf(t, "deg")
	for _, f := range []func(*Unit, *Unit) (Unit, error){Product, Quotient} {
		_, e := f(&c, &c)
		check(t, code(e) == "InvalidInput:a", e)
		_, e = f(&m, &c)
		check(t, code(e) == "InvalidInput:b", e)
	}
	_, e := Power(&c, 0)
	check(t, code(e) == "InvalidInput:u", e)
	_, e = Root(&c, 0)
	check(t, code(e) == "InvalidInput:u", e)
	_, e = Root(&m, 0)
	check(t, code(e) == "InvalidInput:n", e)
	_, e = Root(&deg, 2)
	check(t, code(e) == "InvalidInput:u", e)
	_, e = Power(&m, math.MinInt32)
	check(t, e == nil, e)
	_, e = NewConversion(&c, &m)
	check(t, code(e) == "DimensionMismatch", e)
	// An affine temperature with a pi scale cannot have a rational zero point.
	p := unitFromParts(c.Dimension(), c.Factor(), 1, c.Offset(), c.Value()*math.Pi)
	_, e = NewConversion(&p, &c)
	check(t, code(e) == "NoValue" && e.Error() == "no value: the zero point of the conversion is not rational", e)
}
