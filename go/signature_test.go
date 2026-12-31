package unitsglue

import (
	"fmt"
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

func TestArgumentsFindArgumentCheckArgumentReplays(t *testing.T) {
	for _, c := range []struct {
		name   string
		counts [3]int
	}{
		{"arguments", [3]int{33, 4, 0}}, {"find_argument", [3]int{89, 3, 0}}, {"check_argument", [3]int{33, 4, 0}},
	} {
		exactReplay(t, c.name, c.counts, func(s string) (string, error) {
			p := args(s)
			if c.name == "arguments" {
				run, err := Arguments(p[0], p[1], p[2])
				names := make([]string, 0, len(run))
				for _, r := range run {
					names = append(names, r.Name+":"+r.Role.String())
				}
				return fmt.Sprintf("%d|%s", len(run), strings.Join(names, ",")), err
			}
			r, err := FindArgument(p[0], p[1], p[2], p[3])
			if err != nil {
				return "", err
			}
			if c.name == "find_argument" {
				return fmt.Sprintf("%s|%s|%s|%s", r.Role, r.Stated, r.Expression, unitText(&r.Unit)), nil
			}
			u := unitOf(p[4])
			conversion, err := CheckArgument(r, &u)
			return conversionText(&conversion), err
		})
	}
}

// Generated tables and batch/SIMD forms are excluded: Go callers loop over scalar functions.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"product": Product, "quotient": Quotient, "power": Power, "root": Root,
		"factor_value": FactorValue[float64], "conversion": NewConversion,
		"convert": Convert[float64], "convert_exact": ConvertExact, "format_base": FormatBase, "symbol_of": SymbolOf,
		"find_unit": FindUnit, "find_prefix": FindPrefix, "parse_unit": ParseUnit, "convert_text": ConvertText[float64],
		"arguments": Arguments, "find_argument": FindArgument, "check_argument": CheckArgument,
	}
	// Generated forms follow their plain functions in each language port.
	generated := map[string]bool{}
	paths, err := filepath.Glob("../src/generated/*.rs")
	check(t, err == nil, err)
	form := regexp.MustCompile(`(?m)^pub fn (\w+(?:_f32|_ratio))\b`)
	for _, path := range paths {
		source, err := fs.ReadFile(os.DirFS(filepath.Dir(path)), filepath.Base(path))
		check(t, err == nil, err)
		for _, match := range form.FindAllStringSubmatch(string(source), -1) {
			generated[match[1]] = true
		}
	}
	data := repoFile(t, "src/lib.rs")
	exports := map[string]bool{}
	re := regexp.MustCompile(`(?m)^pub use ([\w:]+)::(?:\{([^}]+)\}|(\w+));`)
	for _, m := range re.FindAllStringSubmatch(string(data), -1) {
		if strings.HasPrefix(m[1], "generated") || m[1] == "batch" {
			continue
		}
		for _, name := range strings.FieldsFunc(m[2]+m[3], func(r rune) bool { return r == ',' || r == ' ' || r == '\n' }) {
			if name[0] >= 'a' && name[0] <= 'z' && !generated[name] {
				exports[name] = true
			}
		}
	}
	check(t, len(exports) == 17 && len(exports) == len(ports), exports)
	for name := range exports {
		check(t, ports[name] != nil, name)
	}
}
