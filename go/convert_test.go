package unitsglue

import (
	"errors"
	"math"
	"testing"
)

// Given all conversion fixtures, when replayed in both types, then O/X bounds and errors match.
func TestConvertReplays(t *testing.T) { convertReplays[float64](t); convertReplays[float32](t) }

func convertReplays[T Float](t *testing.T) {
	report := replayReport{}
	for _, r := range rows(fileOf[T](), "convert") {
		report.Rows++
		a, b := pair(r[2])
		from, to := unitOf(a), unitOf(b)
		y, err := Convert(T(fixtureNum(r[1])), &from, &to)
		check(t, code(err) == r[3], r)
		if r[3] != "-" {
			report.ErrorRows++
			continue
		}
		floatCheck[T](r, float64(y), &report, func(ok bool, detail string) { check(t, ok, detail) })
	}
	want := [3]int{452, 111, 327}
	if is32[T]() {
		want = [3]int{452, 120, 325}
	}
	check(t, [3]int{report.Rows, report.ErrorRows, report.XRows} == want, report)
	t.Logf("%s convert: %+v", fileOf[T](), report)
}

// Given exact fixtures, when converted, then checked rational results and errors match.
func TestConvertExactReplays(t *testing.T) {
	exactReplay(t, "convert_exact", [3]int{16, 3, 0}, func(s string) (string, error) {
		p := args(s)
		a, b := unitOf(p[1]), unitOf(p[2])
		r, e := ConvertExact(fixtureRational(p[0]), &a, &b)
		return r.String(), e
	})
}

// Given invalid inputs and pi maps, when converted, then validation order and typed errors match Rust.
func TestConvertErrorPrecedenceAndExactPi(t *testing.T) {
	m, s := unitOf("m"), unitOf("s")
	for _, v := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
		_, err := Convert(v, &m, &s)
		var input *InvalidInputError
		check(t, errors.As(err, &input) && input.Name == "value" && input.Reason == "must be finite", err)
	}
	_, err := Convert(1.0, &m, &s)
	var mismatch *DimensionMismatchError
	check(t, errors.As(err, &mismatch), err)
	_, err = ConvertExact(fixtureRational("1"), &m, &s)
	check(t, errors.As(err, &mismatch), err)
	deg, rad := unitOf("deg"), unitOf("rad")
	_, err = ConvertExact(Rational{}, &deg, &rad)
	var noValue *NoValueError
	check(t, errors.As(err, &noValue), err)
}
