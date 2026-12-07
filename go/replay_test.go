package unitsglue

import (
	"errors"
	"fmt"
	"math"
	"math/big"
	"slices"
	"strconv"
	"strings"
	"sync"
	"testing"

	"github.com/ricemath/ricemath-units-glue-rust/go/internal/fixture"
)

type (
	replayTester  interface{ Errorf(string, ...any) }
	replayCapture struct{ messages []string }
)

func (c *replayCapture) Errorf(f string, a ...any) {
	c.messages = append(c.messages, fmt.Sprintf(f, a...))
}

type replayReport struct {
	Rows, ErrorRows, XRows int
	Worst                  float64
}

func fixtureMust[V any](v V, e error) V {
	if e != nil {
		panic(e)
	}
	return v
}
func fixtureNum(s string) float64 { return fixtureMust(strconv.ParseFloat(s, 64)) }
func fixtureInt(s string) int32 {
	v, e := strconv.ParseInt(s, 10, 32)
	if e != nil {
		panic(e)
	}
	return int32(v)
}
func args(s string) []string         { return strings.Split(s, ",") }
func pair(s string) (string, string) { p := strings.SplitN(s, ",", 2); return p[0], p[1] }
func fixtureRational(s string) Rational {
	p := strings.Split(s+"/1", "/")
	return fixtureMust(NewRational(rationalInteger(p[0]), rationalInteger(p[1])))
}

func fileOf[T Float]() string {
	return map[bool]string{false: "values.tsv", true: "values_f32.tsv"}[is32[T]()]
}

var exactRows = sync.OnceValue(func() *fixture.Table { return fixtureMust(fixture.Read("../tests/fixtures/exact.tsv")) })

func rows(name, function string) [][]string {
	table := exactRows()
	if name != "exact.tsv" {
		table = fixtureMust(fixture.Read("../tests/fixtures/" + name))
	}
	return slices.DeleteFunc(slices.Clone(table.Rows), func(r []string) bool { return r[0] != function })
}

func fixtureLookup(function, symbol string) string {
	r := exactRows().Rows
	i := slices.IndexFunc(r, func(r []string) bool { return r[0] == function && r[1] == symbol && r[2] == "-" })
	return r[i][3]
}

func tableUnit(s string) Unit {
	p := strings.Split(fixtureLookup("find_unit", s), ";")
	var d Dimension
	for i, v := range args(p[0]) {
		d.Exponents[i] = fixtureInt(v)
	}
	f, pi := fixtureRational(p[1]), fixtureInt(p[2])
	return unitFromParts(d, f, pi, fixtureRational(p[3]), fixtureMust(factorValue[float64](f, pi)))
}

func prefixUnit(s string) Unit {
	return fixtureMust(NewUnit(Dimension{}, fixtureMust(fixtureRational("10").CheckedPowi(fixtureInt(strings.Split(fixtureLookup("find_prefix", s), "|")[2]))), 0))
}

func unitOf(s string) Unit {
	out := fixtureMust(NewUnit(Dimension{}, fixtureRational("1"), 0))
	if s == "1" {
		return out
	}
	if !strings.ContainsAny(s, " |^") {
		return tableUnit(s)
	}
	for _, item := range strings.Split(s, " ") {
		pre, rest, prefixed := strings.Cut(item, "|")
		if !prefixed {
			rest = item
		}
		sym, exponent, powered := strings.Cut(rest, "^")
		k := int32(1)
		if powered {
			k = fixtureInt(exponent)
		}
		base := tableUnit(sym)
		if prefixed {
			p := prefixUnit(pre)
			base = fixtureMust(Product(&p, &base))
		}
		part := fixtureMust(Power(&base, k))
		out = fixtureMust(Product(&out, &part))
	}
	return out
}

func unitText(u Unit) string {
	return strings.NewReplacer("[", "", "]", "", " ", ",").Replace(fmt.Sprintf("%v;%s;%d;%s", u.Dimension().Exponents, u.Factor(), u.Pi(), u.Offset()))
}

func conversionText(c Conversion) string { return fmt.Sprintf("%s;%d;%s", c.Ratio(), c.Pi(), c.Zero()) }

func code(e error) string {
	if e == nil {
		return "-"
	}
	var input *InvalidInputError
	if errors.As(e, &input) {
		return "InvalidInput:" + input.Name
	}
	for _, kind := range []error{ErrDimensionMismatch, ErrNoValue} {
		if errors.Is(e, kind) {
			return kind.Error()
		}
	}
	return e.Error()
}

func replayCall[T Float](f any, s string) (string, float64, error) {
	switch f := f.(type) {
	case func(*Unit) (T, error):
		u := unitOf(s)
		v, e := f(&u)
		return "", float64(v), e
	case func(*Unit, int32) (Unit, error):
		a, b := pair(s)
		u := unitOf(a)
		v, e := f(&u, fixtureInt(b))
		return unitText(v), 0, e
	case func(*Unit, *Unit) (Unit, error):
		a, b := pair(s)
		u, v := unitOf(a), unitOf(b)
		out, e := f(&u, &v)
		return unitText(out), 0, e
	case func(*Unit, *Unit) (Conversion, error):
		a, b := pair(s)
		u, v := unitOf(a), unitOf(b)
		out, e := f(&u, &v)
		return conversionText(out), 0, e
	default:
		panic("unsupported replay argument shape")
	}
}

// Bounds: k*(eps*scale+smallest NORMAL); X adds |x-o|, exact X uses 8*eps64*|x|.
func replay[T Float](t replayTester, name string, f any) replayReport {
	file := fileOf[T]()
	all := rows(file, name)
	if len(all) == 0 {
		file = "exact.tsv"
		all = rows(file, name)
	}
	report := replayReport{Rows: len(all)}
	failures := make([]string, 0)
	for _, r := range all {
		text, want := r[1], r[2]
		if file != "exact.tsv" {
			text, want = r[2], r[3]
		}
		got, value, e := replayCall[T](f, text)
		fail := func(ok bool, detail string) {
			if !ok {
				failures = append(failures, fmt.Sprintf("%s %s(%s): %s", file, name, text, detail))
			}
		}
		fail(code(e) == want, "expected "+want+" got "+code(e))
		if want != "-" {
			report.ErrorRows++
		}
		if e != nil || want != "-" {
			continue
		}
		if file == "exact.tsv" {
			exactCheck(r, got, &report, fail)
		} else {
			floatCheck[T](r, value, &report, fail)
		}
	}
	if len(failures) > 0 || report.Rows == 0 {
		t.Errorf("failed rows: %s %s rows=%d failures=%d\n%s", file, name, report.Rows, len(failures), strings.Join(failures, "\n"))
	}
	return report
}

func floatCheck[T Float](r []string, y float64, report *replayReport, fail func(bool, string)) {
	tiny := map[bool]float64{false: 0x1p-1022, true: 0x1p-126}[is32[T]()]
	o := fixtureNum(r[4])
	unit := float64(epsilon[T]())*fixtureNum(r[5]) + tiny
	bound := fixtureNum(r[6]) * unit
	report.Worst = math.Max(report.Worst, math.Abs(y-o)/unit)
	fail(math.Abs(y-o) <= bound, fmt.Sprintf("route O: got %g oracle %g bound %g", y, o, bound))
	if r[7] != "-" {
		report.XRows++
		x := fixtureNum(r[7])
		fail(math.Abs(y-x) <= bound+math.Abs(x-o), fmt.Sprintf("route X: got %g scipy %g", y, x))
	}
}

func exactCheck(r []string, s string, report *replayReport, fail func(bool, string)) {
	fail(s == r[3], fmt.Sprintf("route O: got %q oracle %q", s, r[3]))
	if r[4] != "-" {
		report.XRows++
		f := math.NaN()
		p := strings.FieldsFunc(s, func(c rune) bool { return c == ';' || c == '/' })
		if len(p) == 6 {
			f = fixtureNum(p[1]) / fixtureNum(p[2]) * math.Pow(math.Pi, float64(fixtureInt(p[3])))
		}
		x := fixtureNum(r[4])
		fail(math.Abs(f-x) <= 8*0x1p-52*math.Abs(x), fmt.Sprintf("route X: factor %g scipy %g", f, x))
	}
}

// Fresh independent route: exact big.Rat arithmetic from the stated definitions
// (km = 1000 m, ft = 0.3048 m, in = 0.0254 m, min = 60 s), rounded to T once.
// Bound: 4*eps*|want| plus the smallest normal, no fixture row is read.
func freshRound[T Float](r *big.Rat) T {
	if is32[T]() {
		f, _ := r.Float32()
		return T(f)
	}
	f, _ := r.Float64()
	return T(f)
}

func freshWithin[T Float](t *testing.T, label string, got T, exact *big.Rat) {
	t.Helper()
	want := freshRound[T](exact)
	tiny := map[bool]float64{false: 0x1p-1022, true: 0x1p-126}[is32[T]()]
	bound := 4 * (float64(epsilon[T]())*math.Abs(float64(want)) + tiny)
	if math.Abs(float64(got)-float64(want)) > bound {
		t.Errorf("%s: got %g want %g bound %g", label, got, want, bound)
	}
}

func freshMust[V any](t *testing.T, v V, e error) V {
	t.Helper()
	if e != nil {
		t.Fatal(e)
	}
	return v
}

func freshRat(s string) *big.Rat { r, _ := new(big.Rat).SetString(s); return r }

func freshUnits[T Float](t *testing.T) {
	t.Helper()
	ft, km, m := freshMust(t, FindUnit("ft")), freshMust(t, FindUnit("km")), freshMust(t, FindUnit("m"))
	in, s, min := freshMust(t, FindUnit("in")), freshMust(t, FindUnit("s")), freshMust(t, FindUnit("min"))
	// Convert, ConvertText, NewConversion, ConvertExact, FactorValue.
	for _, v := range []string{"2.5", "-7", "0", "123456.75"} {
		x := freshRat(v)
		xf := freshRound[T](x)
		got := freshMust(t, Convert(xf, &ft, &km))
		freshWithin(t, "Convert ft->km "+v, got, new(big.Rat).Mul(new(big.Rat).SetFloat64(float64(xf)), freshRat("3048/10000000")))
		got = freshMust(t, ConvertText(xf, "ft", "km"))
		freshWithin(t, "ConvertText ft->km "+v, got, new(big.Rat).Mul(new(big.Rat).SetFloat64(float64(xf)), freshRat("3048/10000000")))
	}
	c := freshMust(t, NewConversion(&in, &ft))
	if c.Ratio().String() != "1/12" || c.Pi() != 0 || !c.Zero().IsZero() {
		t.Errorf("NewConversion in->ft: %v", c)
	}
	e := freshMust(t, ConvertExact(freshMust(t, NewRational(big.NewInt(36), big.NewInt(1))), &in, &ft))
	if e.String() != "3/1" {
		t.Errorf("ConvertExact 36 in -> ft: %s", e)
	}
	fv := freshMust(t, FactorValue[T](&ft))
	freshWithin(t, "FactorValue ft", fv, freshRat("3048/10000"))
	// Product, Quotient, Power, Root.
	speed := freshMust(t, Quotient(&m, &s))
	p := freshMust(t, Product(&speed, &s))
	if p.Dimension() != m.Dimension() || p.Factor().String() != "1/1" {
		t.Errorf("Product (m/s)*s: %v", p)
	}
	sq := freshMust(t, Power(&km, 2))
	if sq.Factor().String() != "1000000/1" || sq.Dimension() != freshMust(t, Product(&m, &m)).Dimension() {
		t.Errorf("Power km^2: %v", sq)
	}
	r := freshMust(t, Root(&sq, 2))
	if r.Factor().String() != "1000/1" || r.Dimension() != m.Dimension() {
		t.Errorf("Root: %v", r)
	}
	_, err := Root(&km, 2)
	if !errors.Is(err, ErrNoValue) && !errors.Is(err, ErrDimensionMismatch) {
		t.Errorf("Root of non-square: %v", err)
	}
	mp := freshMust(t, ParseUnit("km min^-1"))
	got := freshMust(t, Convert(T(120), &mp, &speed))
	freshWithin(t, "Convert km/min->m/s", got, freshRat("2000"))
	_, err = Convert(T(1), &m, &s)
	if !errors.Is(err, ErrDimensionMismatch) {
		t.Errorf("Convert m->s: %v", err)
	}
	_ = min
}

// Given both Float types, when the fresh checks run, then every function matches the exact route.
func TestFreshChecksBothFloats(t *testing.T) {
	t.Run("float64", freshUnits[float64])
	t.Run("float32", freshUnits[float32])
}

// Given lookup, format and signature functions, when called fresh, then exact fields are as stated.
func TestFreshExactRecords(t *testing.T) {
	k := freshMust(t, FindPrefix("k"))
	if k.Exponent != 3 || k.Symbol != "k" {
		t.Errorf("FindPrefix k: %v", k)
	}
	m := freshMust(t, FindUnit("m"))
	sym := freshMust(t, SymbolOf(&m))
	if sym != "m" {
		t.Errorf("SymbolOf m: %q", sym)
	}
	buf := make([]uint8, 64)
	base := freshMust(t, FormatBase(m.Dimension(), buf))
	if !strings.Contains(base, "m") {
		t.Errorf("FormatBase m: %q", base)
	}
	if _, err := FormatBase(m.Dimension(), buf[:0]); err == nil {
		t.Error("FormatBase accepted an empty buffer")
	}
	args := freshMust(t, Arguments("ricemath-psychro", "humidity_ratio", "si"))
	if len(args) == 0 {
		t.Fatal("no arguments")
	}
	a := freshMust(t, FindArgument(args[0].Krate, args[0].Function, args[0].Variant, args[0].Name))
	if a.Role != args[0].Role || a.Expression != args[0].Expression {
		t.Errorf("FindArgument: %v", a)
	}
	id := freshMust(t, ParseUnit(a.Expression))
	cv := freshMust(t, CheckArgument(a, &id))
	if cv.Ratio().String() != "1/1" || cv.Pi() != 0 || !cv.Zero().IsZero() {
		t.Errorf("CheckArgument identity: %v", cv)
	}
}
