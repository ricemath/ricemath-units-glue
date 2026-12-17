package unitsglue

import (
	"errors"
	"fmt"
	"testing"
)

func parseCode(err error) string {
	var syntax *SyntaxError
	var affine *AffineInCompoundError
	switch {
	case errors.As(err, &syntax):
		return fmt.Sprintf("Syntax@%d", syntax.Position)
	case errors.As(err, &affine):
		return fmt.Sprintf("AffineInCompound@%d", affine.Position)
	default:
		return lookupCode(err)
	}
}

func TestParseUnitReplays(t *testing.T) {
	exactReplay(t, "parse_unit", [3]int{112, 41, 70}, func(s string) (string, error) {
		u, err := ParseUnit(s)
		if err != nil {
			err = errors.New(parseCode(err))
		}
		return unitText(&u), err
	})
}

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
	want := map[bool][3]int{false: {28, 10, 17}, true: {28, 11, 16}}[is32[T]()]
	check(t, [3]int{report.Rows, report.ErrorRows, report.XRows} == want, report)
	t.Logf("%s convert_text: %+v", fileOf[T](), report)
}
