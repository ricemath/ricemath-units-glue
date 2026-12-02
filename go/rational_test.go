package unitsglue

import (
	"errors"
	"math"
	"math/big"
	"regexp"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-units-glue-rust/go/internal/fixture"
)

func rationalInteger(s string) *big.Int { n, _ := new(big.Int).SetString(s, 10); return n }
func rationalCheck(t *testing.T, ok bool, context any) {
	t.Helper()
	if !ok {
		t.Fatal(context)
	}
}

func rationalTest(t *testing.T, n, d string) Rational {
	t.Helper()
	r, err := NewRational(rationalInteger(n), rationalInteger(d))
	rationalCheck(t, err == nil, err)
	return r
}

func rationalWant(t *testing.T, r Rational, err error, want string) {
	t.Helper()
	if err != nil || r.String() != want {
		t.Fatalf("got %v, %v; want %s", r, err, want)
	}
}

// Given integer parts, when constructed, then reduction, bounds and error order match Rust.
func TestRationalReducedForm(t *testing.T) {
	boundary := new(big.Int).Lsh(big.NewInt(1), 127)
	minimum := new(big.Int).Neg(boundary)
	for _, c := range []struct{ n, d, want string }{
		{"6", "-4", "-3/2"},
		{"0", "-5", "0/1"},
		{minimum.String(), minimum.String(), "1/1"},
		{minimum.String(), "2", new(big.Int).Rsh(minimum, 1).String() + "/1"},
	} {
		rationalWant(t, rationalTest(t, c.n, c.d), nil, c.want)
	}
	minimum.Neg(boundary)
	for _, c := range [][2]*big.Int{{boundary, boundary}, {minimum, big.NewInt(1)}, {big.NewInt(1), minimum}} {
		_, err := NewRational(c[0], c[1])
		rationalCheck(t, errors.Is(err, ErrNoValue), err)
	}
	_, err := NewRational(minimum, big.NewInt(0))
	var input *InvalidInputError
	rationalCheck(t, errors.As(err, &input) && input.Name == "den" && input.Reason == "must not be 0", err)
	_, err = RationalFromInt(minimum)
	rationalCheck(t, errors.Is(err, ErrNoValue), err)
	r, err := RationalFromInt(big.NewInt(-7))
	rationalWant(t, r, err, "-7/1")
	n, d := big.NewInt(3), big.NewInt(7)
	r, err = NewRational(n, d)
	n.SetInt64(8)
	d.SetInt64(9)
	r.Numer().SetInt64(10)
	r.Denom().SetInt64(11)
	rationalWant(t, r, err, "3/7")
	rationalCheck(t, r.IsPositive() && !r.IsZero() && (Rational{}).IsZero() && !(Rational{}).IsPositive(), r)
	rationalWant(t, Rational{}, nil, "0/1")
}

func TestRationalArithmetic(t *testing.T) {
	a, b := rationalTest(t, "1", "2"), rationalTest(t, "-2", "3")
	r, err := a.CheckedMul(b)
	rationalWant(t, r, err, "-1/3")
	r, err = a.CheckedDiv(b)
	rationalWant(t, r, err, "-3/4")
	r, err = a.CheckedSub(b)
	rationalWant(t, r, err, "7/6")
	r, err = b.Recip()
	rationalWant(t, r, err, "-3/2")
	r, err = a.CheckedMul(Rational{})
	rationalWant(t, r, err, "0/1")
	_, err = a.CheckedDiv(Rational{})
	var input *InvalidInputError
	rationalCheck(t, errors.As(err, &input) && input.Name == "divisor" && input.Reason == "must not be 0", err)
	_, err = (Rational{}).Recip()
	rationalCheck(t, errors.Is(err, ErrInvalidInput), err)
	largest := new(big.Int).Sub(new(big.Int).Lsh(big.NewInt(1), 127), big.NewInt(1)).String()
	large := rationalTest(t, largest, "1")
	r, err = large.CheckedMul(rationalTest(t, "1", largest))
	rationalWant(t, r, err, "1/1")
	_, err = large.CheckedMul(rationalTest(t, "2", "1"))
	rationalCheck(t, errors.Is(err, ErrNoValue), err)
	_, err = large.CheckedSub(rationalTest(t, "-1", "1"))
	rationalCheck(t, errors.Is(err, ErrNoValue), err)
	// Final cancellation must not hide signed intermediate overflow.
	_, err = large.CheckedSub(rationalTest(t, largest, "2"))
	rationalCheck(t, errors.Is(err, ErrNoValue), err)
}

func TestRationalPowers(t *testing.T) {
	for _, c := range []struct {
		n, d string
		k    int32
		want string
	}{
		{"2", "3", 3, "8/27"},
		{"2", "3", -2, "9/4"},
		{"-2", "1", 3, "-8/1"},
		{"5", "7", 0, "1/1"},
		{"0", "1", 0, "1/1"},
		{"1", "1", math.MinInt32, "1/1"},
		{"2", "1", 126, new(big.Int).Lsh(big.NewInt(1), 126).String() + "/1"},
		{"10", "1", 38, new(big.Int).Exp(big.NewInt(10), big.NewInt(38), nil).String() + "/1"},
	} {
		r, err := rationalTest(t, c.n, c.d).CheckedPowi(c.k)
		rationalWant(t, r, err, c.want)
	}
	_, err := rationalTest(t, "2", "1").CheckedPowi(127)
	rationalCheck(t, errors.Is(err, ErrNoValue), err)
	_, err = (Rational{}).CheckedPowi(-1)
	rationalCheck(t, errors.Is(err, ErrInvalidInput), err)
}

// Given exact values, when rounded, then both precisions match a separate big.Rat oracle.
func TestRationalRoundingToFloat(t *testing.T) {
	for _, text := range []string{"1/10", "-127/5000", "0/1", "9007199254740993/1", "9007199254740995/1", "16777217/1", "16777219/1", "170141183460469231731687303715884105727/1", "1/170141183460469231731687303715884105727"} {
		parts := strings.Split(text, "/")
		rationalRounding(t, rationalTest(t, parts[0], parts[1]))
	}
	// Refuse a value just below normal even when rounding would make it normal.
	den := new(big.Int).Lsh(big.NewInt(1), 126)
	r, err := NewRational(big.NewInt(1), den)
	got, ok := RationalToFloat[float32](r)
	rationalCheck(t, err == nil && ok && got == 0x1p-126, got)
	den.Add(den, big.NewInt(1))
	r, err = NewRational(big.NewInt(1), den)
	_, ok = RationalToFloat[float32](r)
	rationalCheck(t, err == nil && !ok, r)
}

func rationalRounding(t *testing.T, r Rational) {
	t.Helper()
	oracle := new(big.Rat).SetFrac(r.Numer(), r.Denom())
	want64, _ := oracle.Float64()
	want32, _ := oracle.Float32()
	got64, ok64 := RationalToFloat[float64](r)
	got32, ok32 := RationalToFloat[float32](r)
	normal32 := r.IsZero() || new(big.Int).Lsh(new(big.Int).Abs(r.Numer()), 126).Cmp(r.Denom()) >= 0
	rationalCheck(t, ok64 && got64 == want64 && ok32 == normal32 && (!ok32 || got32 == want32), r)
}

func TestRationalDisplay(t *testing.T) {
	rationalWant(t, rationalTest(t, "-3", "6"), nil, "-1/2")
	rationalWant(t, rationalTest(t, "8", "2"), nil, "4/1")
}

// Given generated exact results, when replayed, then text and rounding agree.
func TestRationalFixtureReplay(t *testing.T) {
	table, err := fixture.Read("../tests/fixtures/exact.tsv")
	rationalCheck(t, err == nil, err)
	pattern, count := regexp.MustCompile(`-?[0-9]+/[0-9]+`), 0
	for _, row := range table.Rows {
		if row[table.Col("error")] != "-" {
			continue
		}
		for _, text := range pattern.FindAllString(row[table.Col("value")], -1) {
			parts := strings.Split(text, "/")
			r := rationalTest(t, parts[0], parts[1])
			rationalWant(t, r, nil, text)
			rationalRounding(t, r)
			count++
		}
	}
	rationalCheck(t, count > 0, "no rational fixture parts")
	t.Logf("exact.tsv rational replay: %d parts, canonical text and f64/f32 rounding", count)
}
