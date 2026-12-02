package unitsglue

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"sync"

	"github.com/ricemath/ricemath-units-glue-rust/go/internal/fixture"
)

type replayTester interface{ Errorf(string, ...any) }
type replayCapture struct{ messages []string }

func (c *replayCapture) Errorf(f string, a ...any) {
	c.messages = append(c.messages, fmt.Sprintf(f, a...))
}

type replayReport struct {
	Rows, ErrorRows, XRows int
	Worst                  float64
}

func (r replayReport) counts() [3]int { return [3]int{r.Rows, r.ErrorRows, r.XRows} }

// fixtureMust rejects malformed fixture input, never a function result under test.
func fixtureMust[V any](v V, e error) V {
	if e != nil {
		panic(e)
	}
	return v
}
func fixtureNum(s string) float64 { return fixtureMust(strconv.ParseFloat(s, 64)) }
func fixtureInt(s string) int32   { return int32(fixtureMust(strconv.ParseInt(s, 10, 32))) }
func args(s string) []string      { return strings.Split(s, ",") }
func pair(s string) (string, string) {
	a, b, ok := strings.Cut(s, ",")
	if !ok {
		panic("not a pair: " + s)
	}
	return a, b
}
func fixtureRational(s string) Rational {
	n, d, ok := strings.Cut(s, "/")
	if !ok {
		d = "1"
	}
	return fixtureMust(NewRational(rationalInteger(n), rationalInteger(d)))
}
func fileOf[T Float]() string {
	if is32[T]() {
		return "values_f32.tsv"
	}
	return "values.tsv"
}

var exactRows = sync.OnceValue(func() *fixture.Table { return fixtureMust(fixture.Read("../tests/fixtures/exact.tsv")) })

func rows(name, function string) [][]string {
	table := exactRows()
	if name != "exact.tsv" {
		table = fixtureMust(fixture.Read("../tests/fixtures/" + name))
	}
	out := make([][]string, 0)
	for _, r := range table.Rows {
		if r[0] == function {
			out = append(out, r)
		}
	}
	return out
}

// Lookup fixtures supply table inputs until the generated Go tables exist.
func tableUnit(s string) Unit {
	for _, r := range rows("exact.tsv", "find_unit") {
		if r[1] != s || r[2] != "-" {
			continue
		}
		p := strings.Split(r[3], ";")
		var d Dimension
		for i, v := range args(p[0]) {
			d.Exponents[i] = fixtureInt(v)
		}
		f, pi := fixtureRational(p[1]), fixtureInt(p[2])
		return unitFromParts(d, f, pi, fixtureRational(p[3]), fixtureMust(factorValue[float64](f, pi)))
	}
	panic("not a table symbol: " + s)
}
func prefixUnit(s string) Unit {
	for _, r := range rows("exact.tsv", "find_prefix") {
		if r[1] == s && r[2] == "-" {
			f := fixtureMust(fixtureRational("10").CheckedPowi(fixtureInt(strings.Split(r[3], "|")[2])))
			return fixtureMust(NewUnit(Dimension{}, f, 0))
		}
	}
	panic("not a prefix: " + s)
}

// unitOf decodes 1, table symbols, and space-separated [prefix|]symbol[^int].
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
	d := make([]string, 0, 7)
	for _, v := range u.Dimension().Exponents {
		d = append(d, strconv.FormatInt(int64(v), 10))
	}
	return fmt.Sprintf("%s;%s;%d;%s", strings.Join(d, ","), u.Factor(), u.Pi(), u.Offset())
}
func conversionText(c Conversion) string { return fmt.Sprintf("%s;%d;%s", c.Ratio(), c.Pi(), c.Zero()) }
func code(e error) string {
	for e != nil {
		switch v := e.(type) {
		case *InvalidInputError:
			return "InvalidInput:" + v.Name
		case *SyntaxError:
			return fmt.Sprintf("Syntax@%d", v.Position)
		case *UnknownUnitError:
			return fmt.Sprintf("UnknownUnit@%d", v.Position)
		case *PrefixNotAllowedError:
			return fmt.Sprintf("PrefixNotAllowed@%d", v.Position)
		case *AffineInCompoundError:
			return fmt.Sprintf("AffineInCompound@%d", v.Position)
		}
		if errors.Is(e, ErrDimensionMismatch) {
			return "DimensionMismatch"
		}
		if errors.Is(e, ErrNoValue) {
			return "NoValue"
		}
		if errors.Unwrap(e) == nil {
			return e.Error()
		}
		e = errors.Unwrap(e)
	}
	return "-"
}

// replayCall adapts the four algebra argument shapes; later rows can use the raw closure.
func replayCall[T Float](f any, value *T, s string) (any, error) {
	switch f := f.(type) {
	case func(*Unit) (T, error):
		u := unitOf(s)
		return f(&u)
	case func(*Unit, int32) (Unit, error):
		a, b := pair(s)
		u := unitOf(a)
		return f(&u, fixtureInt(b))
	case func(*Unit, *Unit) (Unit, error):
		a, b := pair(s)
		u, v := unitOf(a), unitOf(b)
		return f(&u, &v)
	case func(*Unit, *Unit) (Conversion, error):
		a, b := pair(s)
		u, v := unitOf(a), unitOf(b)
		return f(&u, &v)
	case func(*T, string) (any, error):
		return f(value, s)
	default:
		panic("unsupported replay argument shape")
	}
}

// replay preserves Rust bounds: k*(eps*scale+smallest NORMAL), route X adds
// |x-o|; exact route X uses 8*eps64*|x|. NaN fails each <= comparison.
func replay[T Float](t replayTester, name string, f any) replayReport {
	file := fileOf[T]()
	all := rows(file, name)
	if len(all) == 0 {
		file = "exact.tsv"
		all = rows(file, name)
	}
	report := replayReport{}
	failures := make([]string, 0)
	for _, r := range all {
		report.Rows++
		text, want := r[1], r[2]
		var value *T
		if file != "exact.tsv" {
			text, want = r[2], r[3]
			if r[1] != "-" {
				v := T(fixtureNum(r[1]))
				value = &v
			}
		}
		got, e := replayCall(f, value, text)
		fail := func(detail string) {
			failures = append(failures, fmt.Sprintf("%s %s(%v,%s): %s", file, name, value, text, detail))
		}
		if want != "-" {
			report.ErrorRows++
			if code(e) != want {
				fail("expected " + want + " got " + code(e))
			}
			continue
		}
		if e != nil {
			fail(code(e))
			continue
		}
		if file == "exact.tsv" {
			exactCheck(r, got, &report, fail)
		} else {
			floatCheck[T](r, got, &report, fail)
		}
	}
	if report.Rows == 0 {
		failures = append(failures, file+": no rows of "+name)
	}
	if len(failures) > 0 {
		t.Errorf("failed rows: %d\n%s", len(failures), strings.Join(failures, "\n"))
	}
	return report
}
func floatCheck[T Float](r []string, got any, report *replayReport, fail func(string)) {
	v, ok := got.(T)
	if !ok {
		fail("wrong kind of result")
		return
	}
	tiny := float64(0x1p-1022)
	if is32[T]() {
		tiny = 0x1p-126
	}
	y, o := float64(v), fixtureNum(r[4])
	unit := float64(epsilon[T]())*fixtureNum(r[5]) + tiny
	bound := fixtureNum(r[6]) * unit
	report.Worst = math.Max(report.Worst, math.Abs(y-o)/unit)
	if !(math.Abs(y-o) <= bound) {
		fail(fmt.Sprintf("route O: got %g oracle %g bound %g", y, o, bound))
	}
	if r[7] != "-" {
		report.XRows++
		x := fixtureNum(r[7])
		if !(math.Abs(y-x) <= bound+math.Abs(x-o)) {
			fail(fmt.Sprintf("route X: got %g scipy %g", y, x))
		}
	}
}
func exactCheck(r []string, got any, report *replayReport, fail func(string)) {
	s, ok := got.(string)
	switch v := got.(type) {
	case Unit:
		s, ok = unitText(v), true
	case Conversion:
		s, ok = conversionText(v), true
	}
	if !ok {
		fail("wrong kind of result")
		return
	}
	if s != r[3] {
		fail(fmt.Sprintf("route O: got %q oracle %q", s, r[3]))
	}
	if r[4] != "-" {
		report.XRows++
		f := math.NaN()
		p := strings.Split(s, ";")
		if len(p) == 4 {
			n, d, divided := strings.Cut(p[1], "/")
			if !divided {
				d = "1"
			}
			f = fixtureNum(n) / fixtureNum(d) * math.Pow(math.Pi, float64(fixtureInt(p[2])))
		}
		x := fixtureNum(r[4])
		if !(math.Abs(f-x) <= 8*0x1p-52*math.Abs(x)) {
			fail(fmt.Sprintf("route X: factor %g scipy %g", f, x))
		}
	}
}
