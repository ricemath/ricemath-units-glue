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
	check(t, !(err != nil), err)
	check(t, !(!strings.Contains(string(cargo), "version = \""+Version+"\"")), "version differs from Cargo.toml")
	mod, err := os.ReadFile("go.mod")
	check(t, !(err != nil), err)
	check(t, !(string(mod) != "module github.com/ricemath/ricemath-units-glue-rust/go\n\ngo 1.24\n"), fmt.Sprintf("unexpected module: %s", mod))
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
			check(t, !(tc.err.Error() != tc.text), fmt.Sprintf("got %q", tc.err))
			wrapped := fmt.Errorf("context: %w", tc.err)
			for _, other := range cases {
				check(t, !(errors.Is(wrapped, other.sentinel) != errors.Is(tc.sentinel, other.sentinel)), fmt.Sprintf("sentinel match: %v", other.sentinel))
			}
			check(t, !errors.Is(wrapped, errors.New("unrelated")), "matched unrelated error")
			target := reflect.New(reflect.TypeOf(tc.err))
			check(t, !(!errors.As(wrapped, target.Interface()) || !reflect.DeepEqual(target.Elem().Interface(), tc.err)), "errors.As lost type or fields")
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
			check(t, !(err != nil), err)
			check(t, !(len(table.Rows) != tc.rows || strings.Join(table.Columns, ",") != tc.columns), fmt.Sprintf("rows=%d columns=%v", len(table.Rows), table.Columns))
			for i, col := range table.Columns {
				check(t, !(table.Col(col) != i), fmt.Sprintf("column %s", col))
			}
			check(t, !(table.Col("absent") != -1), "absent column found")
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
		check(t, !((err == nil) != tc.valid), fmt.Sprintf("input %q: %v", tc.text, err))
		check(t, !(tc.valid && !reflect.DeepEqual(table.Rows, [][]string{{"x", ""}})), fmt.Sprintf("rows: %v", table.Rows))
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
		check(t, !((err != nil) != tc.bad || ok != tc.ok), fmt.Sprintf("%q: ok=%v err=%v", tc.field, ok, err))
		check(t, !(tc.ok && !(math.IsNaN(value) && math.IsNaN(tc.want)) && math.Float64bits(value) != math.Float64bits(tc.want)), fmt.Sprintf("%q: %v", tc.field, value))
	}
	values, err := fixture.Floats("1;-2;3", ";")
	check(t, !(err != nil || !reflect.DeepEqual(values, []float64{1, -2, 3})), fmt.Sprintf("list: %v %v", values, err))
	if values, err = fixture.Floats("-", ","); err != nil || len(values) != 0 {
		t.Fatalf("absent list: %v %v", values, err)
	}
	for _, field := range []string{"1,bad", "1,-", ""} {
		if _, err := fixture.Floats(field, ","); err == nil {
			t.Fatalf("accepted %q", field)
		}
	}
}

func check(t *testing.T, ok bool, message any) {
	t.Helper()
	if !ok {
		t.Fatal(message)
	}
}
