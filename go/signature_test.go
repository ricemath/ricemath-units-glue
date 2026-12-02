package unitsglue

import (
	"fmt"
	"math"
	"os"
	"reflect"
	"regexp"
	"strconv"
	"strings"
	"testing"
)

// Given signature fixtures, when looked up and checked, then exact results and named errors match.
func TestArgumentsReplays(t *testing.T) {
	exactReplay(t, "arguments", [3]int{33, 4, 0}, func(s string) (string, error) {
		p := args(s)
		rows, err := Arguments(p[0], p[1], p[2])
		names := make([]string, 0, len(rows))
		for _, r := range rows {
			names = append(names, r.Name+":"+r.Role.String())
		}
		return fmt.Sprintf("%d|%s", len(rows), strings.Join(names, ",")), err
	})
}

func TestFindArgumentReplays(t *testing.T) {
	exactReplay(t, "find_argument", [3]int{89, 3, 0}, func(s string) (string, error) {
		p := args(s)
		r, err := FindArgument(p[0], p[1], p[2], p[3])
		if err != nil {
			return "", err
		}
		return fmt.Sprintf("%s|%s|%s|%s", r.Role, r.Stated, r.Expression, unitText(r.Unit)), nil
	})
}

func TestCheckArgumentReplays(t *testing.T) {
	exactReplay(t, "check_argument", [3]int{33, 4, 0}, func(s string) (string, error) {
		p := args(s)
		r, err := FindArgument(p[0], p[1], p[2], p[3])
		if err != nil {
			return "", err
		}
		u := unitOf(p[4])
		c, err := CheckArgument(r, &u)
		return conversionText(c), err
	})
}

// Given the whole signature table, when queried, then first names, contiguous runs and identity maps hold.
func TestArgumentsTableProperties(t *testing.T) {
	covered := 0
	for i := range signatureArguments {
		row := &signatureArguments[i]
		found, err := FindArgument(row.Krate, row.Function, row.Variant, row.Name)
		first := i
		for j := 0; j < i; j++ {
			r := &signatureArguments[j]
			if r.Krate == row.Krate && r.Function == row.Function && r.Variant == row.Variant && r.Name == row.Name {
				first = j
				break
			}
		}
		check(t, err == nil && found == &signatureArguments[first], row.Name)
		run, err := Arguments(row.Krate, row.Function, row.Variant)
		check(t, err == nil && len(run) > 0, err)
		if &run[0] == row {
			for j := range run {
				check(t, &run[j] == &signatureArguments[covered+j], run[j].Name)
			}
			covered += len(run)
		}
		c, err := CheckArgument(row, &row.Unit)
		check(t, err == nil && c.Ratio().String() == "1/1" && c.Pi() == 0 && c.Zero().IsZero(), row.Name)
	}
	check(t, covered == 314, covered)
}

func TestFindArgumentLookupErrorsFollowSignatureOrder(t *testing.T) {
	row := signatureArguments[0]
	for _, missing := range []string{"", "not_in_signature_table", " ", "λ"} {
		for _, p := range [][5]string{{missing, missing, missing, missing, "krate"}, {row.Krate, missing, missing, missing, "function"}, {row.Krate, row.Function, missing, missing, "variant"}, {row.Krate, row.Function, row.Variant, missing, "name"}} {
			_, err := FindArgument(p[0], p[1], p[2], p[3])
			check(t, code(err) == "InvalidInput:"+p[4], err)
		}
	}
}

// Given Rust root exports, when compared with Go function values, then every scalar function has a port.
// Generated table exports and batch/SIMD forms are excluded: Go callers loop over scalar functions.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"product": Product, "quotient": Quotient, "power": Power, "root": Root,
		"factor_value": FactorValue[float64], "conversion": NewConversion,
		"convert": Convert[float64], "convert_exact": ConvertExact, "format_base": FormatBase, "symbol_of": SymbolOf,
		"find_unit": FindUnit, "find_prefix": FindPrefix, "parse_unit": ParseUnit, "convert_text": ConvertText[float64],
		"arguments": Arguments, "find_argument": FindArgument, "check_argument": CheckArgument,
	}
	data, err := os.ReadFile("../src/lib.rs")
	if err != nil {
		t.Fatal(err)
	}
	excluded := map[string]bool{}
	for _, name := range strings.Fields("Error Float Argument Conversion Converter Dimension Rational Unit UnitDef Kind Prefix Role BASE_COUNT BASE_UNITS MAX_PI_POWER MAX_UNIT_PI ARGUMENTS PREFIXES UNITS converter convert_slice") {
		excluded[name] = true
	}
	exports := map[string]bool{}
	re := regexp.MustCompile(`(?m)^pub use ([\w:]+)::(?:\{([^}]+)\}|(\w+));`)
	for _, m := range re.FindAllStringSubmatch(string(data), -1) {
		if strings.HasPrefix(m[1], "generated") {
			continue
		}
		for _, name := range strings.FieldsFunc(m[2]+m[3], func(r rune) bool { return r == ',' || r == ' ' || r == '\n' }) {
			if !excluded[name] {
				exports[name] = true
			}
		}
	}
	check(t, len(exports) == 17 && len(exports) == len(ports), exports)
	for name := range exports {
		v, ok := ports[name]
		check(t, ok && reflect.TypeOf(v).Kind() == reflect.Func, name)
	}
	for name := range ports {
		check(t, exports[name], name)
	}
}

// Given generated Rust signatures, when compared in table order, then all 314
// Go entries preserve metadata, exact units and the cached floating-point value.
func TestArgumentsMatchRustTable(t *testing.T) {
	data, err := os.ReadFile("../src/generated/signatures.rs")
	if err != nil {
		t.Fatal(err)
	}
	quoted := regexp.MustCompile(`"([^"]*)"`)
	dimension := regexp.MustCompile(`Dimension::new\(([^)]+)\)`)
	rational := regexp.MustCompile(`Rational::raw\(([^,]+), ([^)]+)\)`)
	bits := regexp.MustCompile(`f64::from_bits\(0x([0-9a-f_]+)\)`)
	index := 0
	for _, line := range strings.Split(string(data), "\n") {
		if !strings.Contains(line, "Argument { krate:") {
			continue
		}
		if index >= len(signatureArguments) {
			t.Fatal("missing Go signature")
		}
		row := signatureArguments[index]
		index++
		q := quoted.FindAllStringSubmatch(line, -1)
		actual := []string{row.Krate, row.Function, row.Variant, row.Name, row.Stated, row.Expression}
		for i, v := range actual {
			check(t, v == q[i][1], row.Name)
		}
		wantRole := RoleInput
		if strings.Contains(line, "Role::Output") {
			wantRole = RoleOutput
		}
		check(t, row.Role == wantRole, row.Name)
		var d Dimension
		for i, v := range strings.Split(dimension.FindStringSubmatch(line)[1], ",") {
			d.Exponents[i] = fixtureInt(strings.TrimSpace(v))
		}
		r := rational.FindAllStringSubmatch(line, -1)
		clean := func(s string) string { return strings.ReplaceAll(s, "_", "") }
		f := fixtureRational(clean(r[0][1]) + "/" + clean(r[0][2]))
		o := fixtureRational(clean(r[1][1]) + "/" + clean(r[1][2]))
		value, err := strconv.ParseUint(clean(bits.FindStringSubmatch(line)[1]), 16, 64)
		check(t, err == nil, err)
		u := unitFromParts(d, f, 0, o, math.Float64frombits(value))
		check(t, equalLookupUnit(row.Unit, u), row.Name)
	}
	check(t, index == 314, index)
}
