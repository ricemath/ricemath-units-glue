package unitsglue

import (
	"errors"
	"fmt"
	"testing"
)

func exactReplay(t *testing.T, name string, want [3]int, call func(string) (string, error)) {
	report := replayReport{}
	for _, r := range rows("exact.tsv", name) {
		report.Rows++
		got, err := call(r[1])
		check(t, lookupCode(err) == r[2], r)
		if r[2] != "-" {
			report.ErrorRows++
			continue
		}
		exactCheck(r, got, &report, func(ok bool, detail string) { check(t, ok, detail) })
	}
	check(t, [3]int{report.Rows, report.ErrorRows, report.XRows} == want, report)
	t.Logf("%s: %+v", name, report)
}

func lookupCode(err error) string {
	var unknown *UnknownUnitError
	if errors.As(err, &unknown) {
		return fmt.Sprintf("UnknownUnit@%d", unknown.Position)
	}
	var forbidden *PrefixNotAllowedError
	if errors.As(err, &forbidden) {
		return fmt.Sprintf("PrefixNotAllowed@%d", forbidden.Position)
	}
	return code(err)
}

// Given lookup fixtures, when symbols are resolved, then O/X values and positioned errors match.
func TestFindUnitReplays(t *testing.T) {
	exactReplay(t, "find_unit", [3]int{156, 33, 122}, func(s string) (string, error) { u, e := FindUnit(s); return unitText(&u), e })
}

func TestFindPrefixReplays(t *testing.T) {
	exactReplay(t, "find_prefix", [3]int{31, 6, 0}, func(s string) (string, error) {
		p, e := FindPrefix(s)
		if e != nil {
			return "", e
		}
		return fmt.Sprintf("%s|%s|%d", p.Symbol, p.Name, p.Exponent), nil
	})
}
