package unitsglue

import (
	"fmt"
	"testing"
)

func parseCode(err error) string {
	switch e := err.(type) {
	case *SyntaxError:
		return fmt.Sprintf("Syntax@%d", e.Position)
	case *AffineInCompoundError:
		return fmt.Sprintf("AffineInCompound@%d", e.Position)
	default:
		return lookupCode(err)
	}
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
