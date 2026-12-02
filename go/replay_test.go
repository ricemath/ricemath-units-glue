package unitsglue

import (
	"errors"
	"fmt"
	"math"
	"math/big"
	"strconv"
	"strings"
	"sync"

	"github.com/ricemath/ricemath-units-glue-rust/go/internal/fixture"
)

type replayTester interface {
	Helper()
	Errorf(string, ...any)
}
type replayCapture struct{ messages []string }

func (*replayCapture) Helper() {}
func (c *replayCapture) Errorf(format string, a ...any) {
	c.messages = append(c.messages, fmt.Sprintf(format, a...))
}

type replayRow struct {
	function, text, error, expected string
	value, x                        *float64
	o, scale, k                     float64
}
type replayReport struct {
	Rows, ErrorRows, XRows int
	Worst                  float64
}

func (r replayReport) counts() [3]int { return [3]int{r.Rows, r.ErrorRows, r.XRows} }

type replayOut[T Float] struct {
	value T
	text  string
	exact bool
}

// fileOf chooses the same fixture file as the Rust float trait.
func fileOf[T Float]() string {
	if is32[T]() {
		return "values_f32.tsv"
	}
	return "values.tsv"
}

func fixtureNum(s string) float64 {
	v, e := strconv.ParseFloat(s, 64)
	if e != nil {
		panic(e)
	}
	return v
}

func fixtureOptional(s string) *float64 {
	if s == "-" {
		return nil
	}
	v := fixtureNum(s)
	return &v
}

func fixtureInt(s string) int32 {
	v, e := strconv.ParseInt(s, 10, 32)
	if e != nil {
		panic(e)
	}
	return int32(v)
}

func readRows(name string, exact bool) []replayRow {
	table, e := fixture.Read("../tests/fixtures/" + name)
	if e != nil {
		panic(e)
	}
	columns := "function,value,units,error,o,scale,k,x"
	if exact {
		columns = "function,args,error,value,x"
	}
	if strings.Join(table.Columns, ",") != columns {
		panic("bad fixture columns: " + name)
	}
	out := make([]replayRow, 0, len(table.Rows))
	for _, f := range table.Rows {
		r := replayRow{function: f[0], o: math.NaN(), scale: math.NaN(), k: math.NaN()}
		if exact {
			r.text, r.error, r.x = f[1], f[2], fixtureOptional(f[4])
			if r.error == "-" {
				r.expected = f[3]
			}
		} else {
			r.text, r.error, r.value, r.x = f[2], f[3], fixtureOptional(f[1]), fixtureOptional(f[7])
			if r.error == "-" {
				r.o, r.scale, r.k = fixtureNum(f[4]), fixtureNum(f[5]), fixtureNum(f[6])
			}
		}
		out = append(out, r)
	}
	return out
}

var (
	exactRows = sync.OnceValue(func() []replayRow { return readRows("exact.tsv", true) })
	rows64    = sync.OnceValue(func() []replayRow { return readRows("values.tsv", false) })
	rows32    = sync.OnceValue(func() []replayRow { return readRows("values_f32.tsv", false) })
)

func rows[T Float]() []replayRow {
	if is32[T]() {
		return rows32()
	}
	return rows64()
}
func args(s string) []string { return strings.Split(s, ",") }
func pair(s string) (string, string) {
	a, b, ok := strings.Cut(s, ",")
	if !ok {
		panic("not a pair: " + s)
	}
	return a, b
}

func fixtureRational(s string) Rational {
	a, b, ok := strings.Cut(s, "/")
	if !ok {
		b = "1"
	}
	n, nok := new(big.Int).SetString(a, 10)
	d, dok := new(big.Int).SetString(b, 10)
	if !nok || !dok {
		panic("bad rational: " + s)
	}
	r, e := NewRational(n, d)
	if e != nil {
		panic(e)
	}
	return r
}

// Input definitions come from generated lookup fixtures until Go unit tables exist.
// Only lookup rows supply inputs; algebra expected results never construct inputs.
var fixtureUnits = sync.OnceValue(func() map[string]Unit {
	out := make(map[string]Unit)
	for _, r := range exactRows() {
		if r.function != "find_unit" || r.error != "-" {
			continue
		}
		p := strings.Split(r.expected, ";")
		var d Dimension
		for i, s := range args(p[0]) {
			d.Exponents[i] = fixtureInt(s)
		}
		f, pi, offset := fixtureRational(p[1]), fixtureInt(p[2]), fixtureRational(p[3])
		value, e := factorValue[float64](f, pi)
		if e != nil {
			panic(e)
		}
		out[r.text] = unitFromParts(d, f, pi, offset, value)
	}
	return out
})

func tableUnit(s string) Unit {
	u, ok := fixtureUnits()[s]
	if !ok {
		panic("not a table symbol: " + s)
	}
	return u
}

func prefixUnit(s string) Unit {
	for _, r := range exactRows() {
		if r.function == "find_prefix" && r.text == s && r.error == "-" {
			p := strings.Split(r.expected, "|")
			f, e := fixtureRational("10").CheckedPowi(fixtureInt(p[2]))
			if e != nil {
				panic(e)
			}
			u, e := NewUnit(Dimension{}, f, 0)
			if e != nil {
				panic(e)
			}
			return u
		}
	}
	panic("not a prefix: " + s)
}

// unitOf decodes 1, table symbols (including affine units), and space-separated
// [prefix|]symbol[^int] items through Product and Power, exactly as Rust unit_of.
func unitOf(t replayTester, s string) Unit {
	t.Helper()
	one, e := NewUnit(Dimension{}, fixtureRational("1"), 0)
	if e != nil {
		panic(e)
	}
	if s == "1" {
		return one
	}
	if !strings.ContainsAny(s, " |^") {
		return tableUnit(s)
	}
	out := one
	for _, item := range strings.Split(s, " ") {
		pre, rest, hasPre := strings.Cut(item, "|")
		if !hasPre {
			rest = item
		}
		sym, p, hasPower := strings.Cut(rest, "^")
		k := int32(1)
		if hasPower {
			k = fixtureInt(p)
		}
		base := tableUnit(sym)
		if hasPre {
			prefix := prefixUnit(pre)
			base, e = Product(&prefix, &base)
			if e != nil {
				panic(e)
			}
		}
		part, e := Power(&base, k)
		if e != nil {
			panic(e)
		}
		out, e = Product(&out, &part)
		if e != nil {
			panic(e)
		}
	}
	return out
}

func unitPair(t replayTester, s string) (Unit, Unit) {
	a, b := pair(s)
	return unitOf(t, a), unitOf(t, b)
}

func unitText(u Unit) string {
	d := make([]string, 0, 7)
	for _, v := range u.Dimension().Exponents {
		d = append(d, strconv.FormatInt(int64(v), 10))
	}
	return fmt.Sprintf("%s;%s;%d;%s", strings.Join(d, ","), u.Factor(), u.Pi(), u.Offset())
}

func conversionText(c Conversion) string { return fmt.Sprintf("%s;%d;%s", c.Ratio(), c.Pi(), c.Zero()) }

func code(e error) string {
	var input *InvalidInputError
	var syntax *SyntaxError
	var unknown *UnknownUnitError
	var prefix *PrefixNotAllowedError
	var affine *AffineInCompoundError
	switch {
	case e == nil:
		return "-"
	case errors.As(e, &input):
		return "InvalidInput:" + input.Name
	case errors.As(e, &syntax):
		return fmt.Sprintf("Syntax@%d", syntax.Position)
	case errors.As(e, &unknown):
		return fmt.Sprintf("UnknownUnit@%d", unknown.Position)
	case errors.As(e, &prefix):
		return fmt.Sprintf("PrefixNotAllowed@%d", prefix.Position)
	case errors.As(e, &affine):
		return fmt.Sprintf("AffineInCompound@%d", affine.Position)
	case errors.Is(e, ErrDimensionMismatch):
		return "DimensionMismatch"
	case errors.Is(e, ErrNoValue):
		return "NoValue"
	default:
		return fmt.Sprint(e)
	}
}

// Float bounds are k*(eps*scale+tiny), with tiny the smallest NORMAL T.
// Route X adds |x-o| to that same bound. NaN fails every comparison.
func floatChecks[T Float](r replayRow, y float64, report *replayReport) []string {
	tiny := float64(0x1p-1022)
	if is32[T]() {
		tiny = 0x1p-126
	}
	unit := float64(epsilon[T]())*r.scale + tiny
	bound := r.k * unit
	report.Worst = math.Max(report.Worst, math.Abs(y-r.o)/unit)
	var failures []string
	if !(math.Abs(y-r.o) <= bound) {
		failures = append(failures, fmt.Sprintf("route O: got %g oracle %g bound %g", y, r.o, bound))
	}
	if r.x != nil {
		report.XRows++
		if !(math.Abs(y-*r.x) <= bound+math.Abs(*r.x-r.o)) {
			failures = append(failures, fmt.Sprintf("route X: got %g scipy %g", y, *r.x))
		}
	}
	return failures
}

func exactChecks(r replayRow, s string, report *replayReport) []string {
	var failures []string
	if s != r.expected {
		failures = append(failures, fmt.Sprintf("route O: got %q oracle %q", s, r.expected))
	}
	if r.x != nil {
		report.XRows++
		f := math.NaN()
		p := strings.Split(s, ";")
		if len(p) == 4 {
			n, d, ok := strings.Cut(p[1], "/")
			if !ok {
				d = "1"
			}
			f = fixtureNum(n) / fixtureNum(d) * math.Pow(math.Pi, float64(fixtureInt(p[2])))
		}
		if !(math.Abs(f-*r.x) <= 8*0x1p-52*math.Abs(*r.x)) {
			failures = append(failures, fmt.Sprintf("route X: factor %g scipy %g", f, *r.x))
		}
	}
	return failures
}

func resultChecks[T Float](r replayRow, got replayOut[T], e error, report *replayReport) []string {
	switch {
	case e != nil:
		return []string{code(e)}
	case got.exact && r.expected != "":
		return exactChecks(r, got.text, report)
	case !got.exact && r.expected == "":
		return floatChecks[T](r, float64(got.value), report)
	default:
		return []string{"wrong kind of result"}
	}
}

// replay uses float rows first, then exact rows. It reports all failures once,
// including absent functions. Optional input values retain the fixture's dash.
func replay[T Float](t replayTester, function string, f func(*T, string) (replayOut[T], error)) replayReport {
	t.Helper()
	all := rows[T]()
	file := fileOf[T]()
	found := false
	for _, r := range all {
		if r.function == function {
			found = true
			break
		}
	}
	if !found {
		all = exactRows()
		file = "exact.tsv"
	}
	report := replayReport{}
	failures := make([]string, 0)
	for _, r := range all {
		if r.function != function {
			continue
		}
		report.Rows++
		var v *T
		if r.value != nil {
			x := T(*r.value)
			v = &x
		}
		got, e := f(v, r.text)
		at := fmt.Sprintf("%s %s(%v,%s)", file, function, r.value, r.text)
		if r.error != "-" {
			report.ErrorRows++
			if code(e) != r.error {
				failures = append(failures, fmt.Sprintf("%s: expected %s got %s", at, r.error, code(e)))
			}
			continue
		}
		checks := resultChecks(r, got, e, &report)
		for _, failure := range checks {
			failures = append(failures, at+": "+failure)
		}
	}
	if report.Rows == 0 {
		failures = append(failures, file+": no rows of "+function)
	}
	if len(failures) > 0 {
		t.Errorf("failed rows: %d\n%s", len(failures), strings.Join(failures, "\n"))
	}
	return report
}

func replayUnits[T Float](t replayTester, name string, f func(*Unit, *Unit) (Unit, error)) replayReport {
	return replay[T](t, name, func(_ *T, s string) (replayOut[T], error) {
		a, b := unitPair(t, s)
		u, e := f(&a, &b)
		return replayOut[T]{text: unitText(u), exact: true}, e
	})
}

func replayInt[T Float](t replayTester, name string, f func(*Unit, int32) (Unit, error)) replayReport {
	return replay[T](t, name, func(_ *T, s string) (replayOut[T], error) {
		a, b := pair(s)
		u := unitOf(t, a)
		out, e := f(&u, fixtureInt(b))
		return replayOut[T]{text: unitText(out), exact: true}, e
	})
}

func replayConversion[T Float](t replayTester, name string, f func(*Unit, *Unit) (Conversion, error)) replayReport {
	return replay[T](t, name, func(_ *T, s string) (replayOut[T], error) {
		a, b := unitPair(t, s)
		out, e := f(&a, &b)
		return replayOut[T]{text: conversionText(out), exact: true}, e
	})
}

func replayFactor[T Float](t replayTester, name string, f func(*Unit) (T, error)) replayReport {
	return replay[T](t, name, func(_ *T, s string) (replayOut[T], error) {
		u := unitOf(t, s)
		out, e := f(&u)
		return replayOut[T]{value: out}, e
	})
}
