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
func rationalTest(t *testing.T, n, d string) Rational {
	t.Helper()
	r, err := NewRational(rationalInteger(n), rationalInteger(d))
	rationalCheck(t, !(err != nil), err)
	return r
}

func rationalCheck(t *testing.T, ok bool, context any) {
	t.Helper()
	rationalCheck(t, !(!ok), context)
}
func rationalWant(t *testing.T, r Rational, err error, want string) {
	t.Helper()
	if err != nil || r.String() != want {
		t.Fatalf("got %v, %v; want %s", r, err, want)
	}
}

// Given integer parts, when constructed, then reduction and symmetric i128 bounds match Rust.
func TestRationalReducedForm(t *testing.T) {
	r := rationalTest(t, "6", "-4")
	rationalCheck(t, !(r.Numer().String() != "-3" || r.Denom().String() != "2"), r)
	rationalCheck(t, !(!rationalTest(t, "0", "-5").IsZero() || rationalTest(t, "1", "1").IsZero() || !rationalTest(t, "1", "3").IsPositive() || r.IsPositive()), "predicates")
	got, err := RationalFromInt(big.NewInt(-7))
	rationalWant(t, got, err, "-7/1")
	min := new(big.Int).Neg(new(big.Int).Lsh(big.NewInt(1), 127))
	_, err = NewRational(min, big.NewInt(0))
	var input *InvalidInputError
	rationalCheck(t, !(!errors.As(err, &input) || input.Name != "den" || input.Reason != "must not be 0"), err)
	_, err = RationalFromInt(min)
	rationalCheck(t, !(!errors.Is(err, ErrNoValue)), err)
	got, err = NewRational(min, min)
	rationalWant(t, got, err, "1/1")
	max := new(big.Int).Sub(new(big.Int).Neg(min), big.NewInt(1))
	got, err = NewRational(max, new(big.Int).Neg(max))
	rationalWant(t, got, err, "-1/1")
	// Inputs and returned integers cannot mutate the stored value; zero value is zero.
	n, d := big.NewInt(3), big.NewInt(7)
	got, err = NewRational(n, d)
	n.SetInt64(8)
	d.SetInt64(9)
	got.Numer().SetInt64(10)
	got.Denom().SetInt64(11)
	rationalWant(t, got, err, "3/7")
	rationalWant(t, Rational{}, nil, "0/1")
}

func TestRationalArithmetic(t *testing.T) {
	a, b := rationalTest(t, "1", "2"), rationalTest(t, "-2", "3")
	r, e := a.CheckedMul(b)
	rationalWant(t, r, e, "-1/3")
	r, e = a.CheckedDiv(b)
	rationalWant(t, r, e, "-3/4")
	r, e = a.CheckedSub(b)
	rationalWant(t, r, e, "7/6")
	r, e = b.Recip()
	rationalWant(t, r, e, "-3/2")
	r, e = a.CheckedMul(Rational{})
	rationalWant(t, r, e, "0/1")
	_, e = a.CheckedDiv(Rational{})
	rationalCheck(t, !(!errors.Is(e, ErrInvalidInput)), e)
	_, e = (Rational{}).Recip()
	rationalCheck(t, !(!errors.Is(e, ErrInvalidInput)), e)
	max := new(big.Int).Sub(new(big.Int).Lsh(big.NewInt(1), 127), big.NewInt(1)).String()
	large := rationalTest(t, max, "1")
	_, e = large.CheckedMul(rationalTest(t, "2", "1"))
	rationalCheck(t, !(!errors.Is(e, ErrNoValue)), e)
	r, e = large.CheckedMul(rationalTest(t, "1", max))
	rationalWant(t, r, e, "1/1")
	_, e = large.CheckedSub(rationalTest(t, "-1", "1"))
	rationalCheck(t, !(!errors.Is(e, ErrNoValue)), e)
	// Cancellation of the final difference must not hide an intermediate overflow.
	_, e = large.CheckedSub(rationalTest(t, max, "2"))
	rationalCheck(t, !(!errors.Is(e, ErrNoValue)), e)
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
		r, e := rationalTest(t, c.n, c.d).CheckedPowi(c.k)
		rationalWant(t, r, e, c.want)
	}
	_, e := rationalTest(t, "2", "1").CheckedPowi(127)
	rationalCheck(t, !(!errors.Is(e, ErrNoValue)), e)
	_, e = (Rational{}).CheckedPowi(-1)
	rationalCheck(t, !(!errors.Is(e, ErrInvalidInput)), e)
}

func TestRationalRoundingToFloat(t *testing.T) {
	for _, c := range []struct {
		n, d string
		want float64
	}{
		{"1", "10", 0.1},
		{"-127", "5000", -0.0254},
		{"0", "1", 0},
		{"9007199254740993", "1", 9007199254740992},
		{"9007199254740995", "1", 9007199254740996},
		{"170141183460469231731687303715884105727", "1", 1.7014118346046923e38},
	} {
		got, ok := RationalToFloat[float64](rationalTest(t, c.n, c.d))
		if !ok || got != c.want {
			t.Fatalf("%+v: %v %v", c, got, ok)
		}
	}
	for _, c := range []struct {
		n, d string
		want float32
		ok   bool
	}{
		{"1", "10", 0.1, true},
		{"0", "1", 0, true},
		{"16777217", "1", 16777216, true},
		{"16777219", "1", 16777220, true},
		{"170141183460469231731687303715884105727", "1", 1.7014118e38, true},
		{"1", "170141183460469231731687303715884105727", 0, false},
	} {
		got, ok := RationalToFloat[float32](rationalTest(t, c.n, c.d))
		if ok != c.ok || got != c.want {
			t.Fatalf("%+v: %v %v", c, got, ok)
		}
	}
	rationalCheck(t, !(_, ok := RationalToFloat[float64](rationalTest(t, "1", "170141183460469231731687303715884105727")); !ok), "normal f64")
}

func TestRationalDisplay(t *testing.T) {
	rationalWant(t, rationalTest(t, "-3", "6"), nil, "-1/2")
	rationalWant(t, rationalTest(t, "8", "2"), nil, "4/1")
}

// Given boundary parts, when constructed, then input bounds precede reduction.
func TestRationalInputBoundaries(t *testing.T) {
	limit := new(big.Int).Lsh(big.NewInt(1), 127)
	min := new(big.Int).Neg(limit)
	for _, c := range []struct {
		n, d *big.Int
		want string
	}{
		{min, big.NewInt(2), "-85070591730234615865843651857942052864/1"},
		{big.NewInt(0), min, "0/1"},
		{limit, limit, ""}, // Outside i128 even though the quotient would be one.
		{big.NewInt(1), min, ""},
		{new(big.Int).Sub(min, big.NewInt(1)), big.NewInt(1), ""},
	} {
		r, err := NewRational(c.n, c.d)
		if c.want == "" {
			if !errors.Is(err, ErrNoValue) {
				t.Fatalf("%v/%v: %v", c.n, c.d, err)
			}
		} else {
			rationalWant(t, r, err, c.want)
		}
	}
}

// Given the normal boundary, when rounded, then a subnormal input is refused
// even if nearest-even rounding would produce the smallest normal float32.
func TestRationalNormalBoundary(t *testing.T) {
	den := new(big.Int).Lsh(big.NewInt(1), 126)
	r, err := NewRational(big.NewInt(1), den)
	if got, ok := RationalToFloat[float32](r); err != nil || !ok || got != 0x1p-126 {
		t.Fatalf("normal boundary: %v %v %v", got, ok, err)
	}
	den.Add(den, big.NewInt(1))
	r, err = NewRational(big.NewInt(1), den)
	if _, ok := RationalToFloat[float32](r); err != nil || ok {
		t.Fatalf("below normal boundary: %v %v", ok, err)
	}
}

// Given generated exact results, when their rational parts are replayed, then
// canonical text and single rounding agree with independent standard-library arithmetic.
func TestRationalFixtureReplay(t *testing.T) {
	table, err := fixture.Read("../tests/fixtures/exact.tsv")
	rationalCheck(t, !(err != nil), err)
	pattern := regexp.MustCompile(`-?[0-9]+/[0-9]+`)
	count := 0
	for _, row := range table.Rows {
		if row[table.Col("error")] != "-" {
			continue
		}
		for _, text := range pattern.FindAllString(row[table.Col("value")], -1) {
			parts := strings.Split(text, "/")
			r := rationalTest(t, parts[0], parts[1])
			rationalWant(t, r, nil, text)
			oracle, _ := new(big.Rat).SetString(text)
			want64, _ := oracle.Float64()
			got64, ok64 := RationalToFloat[float64](r)
			want32, _ := oracle.Float32()
			got32, ok32 := RationalToFloat[float32](r)
			normal32 := want32 == 0 || math.Abs(float64(want32)) >= 0x1p-126
			if !ok64 || got64 != want64 || ok32 != normal32 || (ok32 && got32 != want32) {
				t.Fatalf("%s: f64 %v/%v f32 %v/%v", text, got64, ok64, got32, ok32)
			}
			count++
		}
	}
	rationalCheck(t, !(count == 0), "no rational fixture parts")
	t.Logf("exact.tsv rational replay: %d parts, canonical text and f64/f32 rounding", count)
}
