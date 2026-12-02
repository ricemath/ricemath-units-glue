package unitsglue

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-units-glue-rust/go/internal/fixture"
)

func TestModule(t *testing.T) {
	cargo, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(cargo), "version = \""+Version+"\"") {
		t.Fatal("version differs from Cargo.toml")
	}
	mod, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(mod) != "module github.com/ricemath/ricemath-units-glue-rust/go\n\ngo 1.24\n" {
		t.Fatalf("unexpected module: %s", mod)
	}
	if _, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum: %v", err)
	}
}

func TestErrors(t *testing.T) {
	cases := []struct {
		err, sentinel error
		text          string
	}{
		{&InvalidInputError{Name: "value", Reason: "not finite"}, ErrInvalidInput, "invalid input value: not finite"},
		{&SyntaxError{Position: 3, Reason: "expected symbol"}, ErrSyntax, "syntax error at byte 3: expected symbol"},
		{&UnknownUnitError{Position: 4}, ErrUnknownUnit, "unknown unit at byte 4"},
		{&PrefixNotAllowedError{Position: 5}, ErrPrefixNotAllowed, "the unit at byte 5 takes no prefix"},
		{&AffineInCompoundError{Position: 6}, ErrAffineInCompound, "the affine unit at byte 6 is in a compound expression (use delta_degC or delta_degF)"},
		{&DimensionMismatchError{From: "[0 1 0 0 0 0 0]", To: "[0 0 1 0 0 0 0]"}, ErrDimensionMismatch, "dimension mismatch: [0 1 0 0 0 0 0] and [0 0 1 0 0 0 0]"},
		{&NoValueError{Reason: "overflow"}, ErrNoValue, "no value: overflow"},
	}
	for _, tc := range cases {
		t.Run(tc.text, func(t *testing.T) {
			if tc.err.Error() != tc.text {
				t.Fatalf("got %q", tc.err)
			}
			wrapped := fmt.Errorf("context: %w", tc.err)
			for _, other := range cases {
				if errors.Is(wrapped, other.sentinel) != (tc.sentinel == other.sentinel) {
					t.Fatalf("sentinel match: %v", other.sentinel)
				}
			}
			if errors.Is(wrapped, errors.New("unrelated")) {
				t.Fatal("matched unrelated error")
			}
			target := reflect.New(reflect.TypeOf(tc.err))
			if !errors.As(wrapped, target.Interface()) || !reflect.DeepEqual(target.Elem().Interface(), tc.err) {
				t.Fatal("errors.As lost type or fields")
			}
		})
	}
}

func TestFixtures(t *testing.T) {
	for _, tc := range []struct {
		name    string
		rows    int
		columns string
	}{
		{"exact.tsv", 708, "function,args,error,value,x"},
		{"values.tsv", 1478, "function,value,units,error,o,scale,k,x"},
		{"values_f32.tsv", 1476, "function,value,units,error,o,scale,k,x"},
	} {
		t.Run(tc.name, func(t *testing.T) {
			table, err := fixture.Read("../tests/fixtures/" + tc.name)
			if err != nil {
				t.Fatal(err)
			}
			if len(table.Rows) != tc.rows || strings.Join(table.Columns, ",") != tc.columns {
				t.Fatalf("rows=%d columns=%v", len(table.Rows), table.Columns)
			}
			for i, col := range table.Columns {
				if table.Col(col) != i {
					t.Fatalf("column %s", col)
				}
			}
			if table.Col("absent") != -1 {
				t.Fatal("absent column found")
			}
		})
	}
}

func TestReaderEdges(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	for _, tc := range []struct {
		text  string
		valid bool
	}{
		{"# comment\na\tb\nx\t\n# trailing\n", true},
		{"a\tb\nx\n", false},
		{"a\nb\tc\n", false},
		{"# only comments\n", false},
	} {
		if err := os.WriteFile(path, []byte(tc.text), 0o600); err != nil {
			t.Fatal(err)
		}
		table, err := fixture.Read(path)
		if (err == nil) != tc.valid {
			t.Fatalf("input %q: %v", tc.text, err)
		}
		if tc.valid && !reflect.DeepEqual(table.Rows, [][]string{{"x", ""}}) {
			t.Fatalf("rows: %v", table.Rows)
		}
	}
	if _, err := fixture.Read(path + ".missing"); err == nil {
		t.Fatal("missing file accepted")
	}
}

func TestFloatFields(t *testing.T) {
	for _, tc := range []struct {
		field   string
		want    float64
		ok, bad bool
	}{
		{"-", 0, false, false},
		{"1.25", 1.25, true, false},
		{"-0", math.Copysign(0, -1), true, false},
		{"nan", math.NaN(), true, false},
		{"inf", math.Inf(1), true, false},
		{"-inf", math.Inf(-1), true, false},
		{"garbage", 0, false, true},
		{"", 0, false, true},
	} {
		value, ok, err := fixture.Float(tc.field)
		if (err != nil) != tc.bad || ok != tc.ok {
			t.Fatalf("%q: ok=%v err=%v", tc.field, ok, err)
		}
		if tc.ok && !(math.IsNaN(value) && math.IsNaN(tc.want)) && math.Float64bits(value) != math.Float64bits(tc.want) {
			t.Fatalf("%q: %v", tc.field, value)
		}
	}
	values, err := fixture.Floats("1;-2;3", ";")
	if err != nil || !reflect.DeepEqual(values, []float64{1, -2, 3}) {
		t.Fatalf("list: %v %v", values, err)
	}
	if values, err = fixture.Floats("-", ","); err != nil || len(values) != 0 {
		t.Fatalf("absent list: %v %v", values, err)
	}
	for _, field := range []string{"1,bad", "1,-", ""} {
		if _, err := fixture.Floats(field, ","); err == nil {
			t.Fatalf("accepted %q", field)
		}
	}
}
