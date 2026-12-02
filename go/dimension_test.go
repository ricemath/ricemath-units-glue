package unitsglue

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-units-glue-rust/go/internal/fixture"
)

func TestDimensionDerivedDimensions(t *testing.T) {
	length := NewDimension(0, 1, 0, 0, 0, 0, 0)
	time := NewDimension(0, 0, 1, 0, 0, 0, 0)
	cases := []struct {
		got  Dimension
		err  error
		want Dimension
	}{}
	add := func(got Dimension, err error, want Dimension) {
		cases = append(cases, struct {
			got  Dimension
			err  error
			want Dimension
		}{got, err, want})
	}
	got, err := NewDimension(1, 1, -2, 0, 0, 0, 0).Div(NewDimension(0, 2, 0, 0, 0, 0, 0))
	add(got, err, NewDimension(1, -1, -2, 0, 0, 0, 0))
	got, err = length.Powi(3)
	add(got, err, NewDimension(0, 3, 0, 0, 0, 0, 0))
	got, err = NewDimension(1, 2, -2, 0, 0, 0, 0).Div(time)
	add(got, err, NewDimension(1, 2, -3, 0, 0, 0, 0))
	got, err = NewDimension(0, 1, -1, 0, 0, 0, 0).Mul(time)
	add(got, err, length)
	got, err = length.Powi(2)
	add(got, err, NewDimension(0, 2, 0, 0, 0, 0, 0))
	for _, tc := range cases {
		if tc.err != nil || tc.got != tc.want {
			t.Fatalf("got %v, %v; want %v", tc.got, tc.err, tc.want)
		}
	}
	if !(Dimension{}).IsDimensionless() || length.IsDimensionless() {
		t.Fatal("dimensionless predicate")
	}
	if NewDimension(1, 2, 3, 4, 5, 6, 7).Exponents != [7]int32{1, 2, 3, 4, 5, 6, 7} {
		t.Fatal("exponent order")
	}
}

func TestDimensionRationalPowers(t *testing.T) {
	for _, tc := range []struct {
		e, p, q, want int32
		sentinel      error
		name          string
	}{
		{2, 1, 2, 1, nil, ""},
		{3, 2, 3, 2, nil, ""},
		{2, -3, -2, 3, nil, ""},
		{1, 1, 2, 0, ErrInvalidInput, "self"},
		{1, 1, 0, 0, ErrInvalidInput, "q"},
		{1, math.MinInt32, -1, 0, ErrNoValue, ""},
		{1, math.MinInt32, 1, math.MinInt32, nil, ""},
		{1, math.MaxInt32, 1, math.MaxInt32, nil, ""},
		{2, math.MaxInt32, 2, 0, ErrNoValue, ""},
		{math.MinInt32, 1, -1, 0, ErrNoValue, ""},
		{7, 0, -2, 0, nil, ""},
	} {
		got, err := NewDimension(0, tc.e, 0, 0, 0, 0, 0).PowRatio(tc.p, tc.q)
		if !errors.Is(err, tc.sentinel) {
			t.Fatalf("%+v: %v", tc, err)
		}
		if tc.sentinel == nil && got.Exponents[1] != tc.want {
			t.Fatalf("%+v: %v", tc, got)
		}
		if tc.name != "" {
			var input *InvalidInputError
			if !errors.As(err, &input) || input.Name != tc.name {
				t.Fatalf("argument: %v", err)
			}
		}
	}
}

func TestDimensionCheckedExponents(t *testing.T) {
	for i := range 7 {
		var high, low, one Dimension
		high.Exponents[i], low.Exponents[i], one.Exponents[i] = math.MaxInt32, math.MinInt32, 1
		_, a := high.Mul(one)
		_, b := low.Div(one)
		_, c := high.Powi(2)
		for _, err := range []error{a, b, c} {
			var noValue *NoValueError
			if !errors.Is(err, ErrNoValue) || !errors.As(err, &noValue) {
				t.Fatalf("axis %d: %v", i, err)
			}
		}
		got, err := low.Powi(1)
		if err != nil || got != low {
			t.Fatalf("axis %d: %v %v", i, got, err)
		}
	}
	// Earlier exponents must fail before later ones; q is checked before any exponent.
	d := NewDimension(1, math.MaxInt32, 0, 0, 0, 0, 0)
	_, err := d.PowRatio(1, 2)
	var input *InvalidInputError
	if !errors.As(err, &input) || input.Name != "self" {
		t.Fatalf("order: %v", err)
	}
	_, err = d.PowRatio(math.MaxInt32, 0)
	if !errors.As(err, &input) || input.Name != "q" {
		t.Fatalf("q order: %v", err)
	}
}

func TestDimensionFloatHelpers(t *testing.T) {
	type named32 float32
	if !is32[named32]() || is32[float64]() || epsilon[float32]() != 0x1p-23 || epsilon[float64]() != 0x1p-52 {
		t.Fatal("type or epsilon")
	}
	if math.Signbit(abs(math.Copysign(0, -1))) || abs(float32(-2.5)) != 2.5 {
		t.Fatal("abs")
	}
	if ldexp(0.75, 4) != 12 || !math.IsInf(float64(ldexp(float32(0.5), 129)), 1) {
		t.Fatal("ldexp")
	}
	if ldexp(float32(1), -149) != math.SmallestNonzeroFloat32 || ldexp(1.0, -1074) != math.SmallestNonzeroFloat64 {
		t.Fatal("subnormals")
	}
	if isFinite(math.NaN()) || isFinite(float32(math.Inf(1))) || !isFinite(float32(0)) {
		t.Fatal("finite")
	}
	if fromMantissa[float64]((1<<53)-1) != 9007199254740991 || fromMantissa[float32]((1<<24)-1) != 16777215 {
		t.Fatal("mantissa")
	}
	v := 0.1
	if fromF64[float32](v) != float32(v) || fromF64[float64](v) != v {
		t.Fatal("conversion")
	}
}

func TestDimensionFloatFixtureInputs(t *testing.T) {
	replayFloatInputs[float64](t, "values.tsv")
	replayFloatInputs[float32](t, "values_f32.tsv")
}

func replayFloatInputs[T Float](t *testing.T, name string) {
	t.Helper()
	table, err := fixture.Read("../tests/fixtures/" + name)
	if err != nil {
		t.Fatal(err)
	}
	count := 0
	for _, row := range table.Rows {
		value, ok, parseErr := fixture.Float(row[table.Col("value")])
		if parseErr != nil {
			t.Fatal(parseErr)
		}
		if !ok {
			continue
		}
		got := fromF64[T](value)
		if isFinite(got) != (!math.IsNaN(value) && !math.IsInf(value, 0)) {
			t.Fatalf("%s finite %v", name, value)
		}
		if isFinite(got) && float64(got) != value {
			t.Fatalf("%s input not exact: %v", name, value)
		}
		if isFinite(got) && abs(got) < 0 {
			t.Fatalf("%s abs: %v", name, got)
		}
		count++
	}
	t.Logf("%s helper input replay: %d rows", name, count)
}
