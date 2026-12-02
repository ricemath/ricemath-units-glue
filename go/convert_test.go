package unitsglue

import (
	"errors"
	"math"
	"math/big"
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

// Given linear pairs, when converted and reversed, then round trips and rounded exact results agree.
func TestConvertLinearRoundTripsAndExact(t *testing.T) {
	for _, p := range [][2]string{{"m", "ft"}, {"psi", "Pa"}, {"BTU_IT", "J"}, {"gal", "L"}} {
		a, b := unitOf(p[0]), unitOf(p[1])
		for _, x := range []float64{0.1, 1, 1234.5678, -2.5} {
			y := fixtureMust(Convert(x, &a, &b))
			z := fixtureMust(Convert(y, &b, &a))
			check(t, math.Abs(z-x) <= 2*0x1p-52*math.Abs(x), p)
			input := new(big.Rat).SetFloat64(x)
			rational := fixtureMust(NewRational(input.Num(), input.Denom()))
			exact, ok := RationalToFloat[float64](fixtureMust(ConvertExact(rational, &a, &b)))
			check(t, ok && math.Abs(y-exact) <= 4*0x1p-52*math.Abs(exact), p)
		}
	}
}

// Given temperature zero points and identity maps, when converted, then zero and input bits survive.
func TestConvertZeroPointsAndIdentity(t *testing.T) {
	convertIdentities[float64](t)
	convertIdentities[float32](t)
}

func convertIdentities[T Float](t *testing.T) {
	c := unitOf("degC")
	for _, p := range []struct {
		x    float64
		from string
	}{{32, "degF"}, {273.15, "K"}} {
		u := unitOf(p.from)
		check(t, fixtureMust(Convert(T(p.x), &u, &c)) == 0, p)
	}
	for _, s := range []string{"m", "psi", "degF", "degC", "deg"} {
		u := unitOf(s)
		for _, x := range []float64{0.1, 1, 1234.5678, -2.5, 0, math.Copysign(0, -1)} {
			v := T(x)
			y := fixtureMust(Convert(v, &u, &u))
			check(t, math.Float64bits(float64(v)) == math.Float64bits(float64(y)), s)
		}
	}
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
