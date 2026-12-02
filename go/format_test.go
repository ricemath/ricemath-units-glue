package unitsglue

import "testing"

// Given formatting fixtures, when formatted, then exact text and buffer errors match.
func TestFormatBaseReplays(t *testing.T) {
	exactReplay(t, "format_base", [3]int{60, 30, 0}, func(s string) (string, error) {
		p := args(s)
		var d Dimension
		for i := range d.Exponents {
			d.Exponents[i] = fixtureInt(p[i])
		}
		return FormatBase(d, make([]byte, int(fixtureInt(p[7]))))
	})
}

func TestSymbolOfReplays(t *testing.T) {
	exactReplay(t, "symbol_of", [3]int{68, 3, 0}, func(s string) (string, error) { u := unitOf(s); return SymbolOf(&u) })
}
