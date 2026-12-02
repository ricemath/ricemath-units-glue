package unitsglue

import (
	"errors"
	"fmt"
	"math"
	"testing"
)

func parseCode(err error) string {
	var syntax *SyntaxError
	if errors.As(err, &syntax) {
		return fmt.Sprintf("Syntax@%d", syntax.Position)
	}
	var affine *AffineInCompoundError
	if errors.As(err, &affine) {
		return fmt.Sprintf("AffineInCompound@%d", affine.Position)
	}
	return lookupCode(err)
}

// Given exact parser fixtures, when parsed, then units and typed byte positions match.
func TestParseUnitReplays(t *testing.T) {
	report := replayReport{}
	for _, r := range rows("exact.tsv", "parse_unit") {
		report.Rows++
		u, err := ParseUnit(r[1])
		check(t, parseCode(err) == r[2], r)
		if r[2] != "-" {
			report.ErrorRows++
			continue
		}
		exactCheck(r, unitText(u), &report, func(ok bool, detail string) { check(t, ok, detail) })
	}
	check(t, [3]int{report.Rows, report.ErrorRows, report.XRows} == [3]int{112, 41, 70}, report)
	t.Logf("parse_unit: %+v", report)
}

// Given float fixtures, when text conversions run in both types, then O/X bounds and errors match.
func TestConvertTextReplays(t *testing.T) {
	convertTextReplays[float64](t)
	convertTextReplays[float32](t)
}

func convertTextReplays[T Float](t *testing.T) {
	report := replayReport{}
	for _, r := range rows(fileOf[T](), "convert_text") {
		report.Rows++
		a, b := pair(r[2])
		y, err := ConvertText(T(fixtureNum(r[1])), a, b)
		check(t, parseCode(err) == r[3], r)
		if r[3] != "-" {
			report.ErrorRows++
			continue
		}
		floatCheck[T](r, float64(y), &report, func(ok bool, detail string) { check(t, ok, detail) })
	}
	want := [3]int{28, 10, 17}
	if is32[T]() {
		want = [3]int{28, 11, 16}
	}
	check(t, [3]int{report.Rows, report.ErrorRows, report.XRows} == want, report)
	t.Logf("%s convert_text: %+v", fileOf[T](), report)
}

// Given base forms and table symbols, when parsed, then exact SI mappings survive.
func TestParseUnitBaseFormParsesBackAndEveryTableSymbol(t *testing.T) {
	for _, d := range []Dimension{NewDimension(1, -1, -2, 0, 0, 0, 0), NewDimension(1, 2, -3, 0, 0, 0, 0), NewDimension(2, -3, 1, 0, -1, 4, -2)} {
		text, err := FormatBase(d, make([]byte, 64))
		check(t, err == nil, err)
		u, err := ParseUnit(text)
		check(t, err == nil && u.Dimension() == d && u.Factor().String() == "1/1" && u.Pi() == 0, text)
	}
	for _, row := range lookupUnits {
		u, err := ParseUnit(row.Symbol)
		check(t, err == nil && equalLookupUnit(u, row.Unit), row.Symbol)
	}
}

func TestParseUnitSpacesAndOperatorsGoLeftToRight(t *testing.T) {
	for _, p := range [][2]string{{" kg * m / s ^ 2 ", "kg*m/s^2"}, {"m/s*s", "(m/s)*s"}} {
		a, ea := ParseUnit(p[0])
		b, eb := ParseUnit(p[1])
		check(t, ea == nil && eb == nil && equalLookupUnit(a, b), p)
	}
	_, err := ParseUnit("BTU_IT/(h*ft^2*degF)")
	var affine *AffineInCompoundError
	check(t, errors.As(err, &affine) && affine.Position == 15, err)
}

// Given competing failures, when converted, then finite value, from and to are checked in order.
func TestConvertTextErrorOrder(t *testing.T) {
	for _, v := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
		_, err := ConvertText(v, "?", "?")
		var input *InvalidInputError
		check(t, errors.As(err, &input) && input.Name == "value" && input.Reason == "must be finite", err)
	}
	for _, c := range []struct{ from, to, want string }{{"m*xyz", "?", "UnknownUnit@2"}, {"m", "s*xyz", "UnknownUnit@2"}, {"m", "s", "DimensionMismatch"}} {
		_, err := ConvertText(1.0, c.from, c.to)
		check(t, parseCode(err) == c.want, err)
	}
	for _, c := range []struct{ text, want string }{{"µm*xyz", "UnknownUnit@4"}, {"m*\xc2", "Syntax@2"}, {"m\t", "Syntax@1"}, {"m^999999999999999999999999999999", "Syntax@2"}, {"m^000000000000000000000000000002", "-"}} {
		_, err := ParseUnit(c.text)
		check(t, parseCode(err) == c.want, c)
	}
}
