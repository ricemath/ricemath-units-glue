package unitsglue

import (
	"bytes"
	"errors"
	"math"
	"strings"
	"testing"
)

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

// Given base, derived and extreme dimensions, when buffers vary, then text fits exactly or stays untouched.
func TestFormatBaseBufferBoundaries(t *testing.T) {
	dims := make([]Dimension, 1, 3+len(lookupUnits)+2)
	dims = append(dims, NewDimension(0, 2, 0, 0, 0, 0, 0), NewDimension(0, 1, -1, 0, 0, 0, 0))
	for _, row := range lookupUnits {
		dims = append(dims, row.Unit.Dimension())
	}
	for _, k := range []int32{math.MinInt32, math.MaxInt32} {
		dims = append(dims, NewDimension(k, k, k, k, k, k, k))
	}
	for _, d := range dims {
		buf := bytes.Repeat([]byte{'?'}, 128)
		text := fixtureMust(FormatBase(d, buf))
		check(t, text != "" && string(buf[:len(text)]) == text, d)
		check(t, bytes.Equal(buf[len(text):], bytes.Repeat([]byte{'?'}, 128-len(text))), d)
		check(t, fixtureMust(FormatBase(d, make([]byte, len(text)))) == text, d)
		short := bytes.Repeat([]byte{'?'}, len(text)-1)
		_, err := FormatBase(d, short)
		var input *InvalidInputError
		check(t, errors.As(err, &input) && input.Name == "buf" && input.Reason == "is too short for the text" && bytes.Equal(short, bytes.Repeat([]byte{'?'}, len(short))), err)
		for _, b := range []byte(text) {
			check(t, strings.ContainsRune("0123456789^-*kgmsAKolcd", rune(b)), text)
		}
	}
}

// Given table aliases and compound pressure, when symbols are requested, then the first equal row wins.
func TestSymbolOfFirstEqualAndCompoundPressure(t *testing.T) {
	for i, row := range lookupUnits {
		symbol := fixtureMust(SymbolOf(&row.Unit))
		first := row.Symbol
		for _, earlier := range lookupUnits[:i] {
			if equalLookupUnit(earlier.Unit, row.Unit) {
				first = earlier.Symbol
				break
			}
		}
		check(t, symbol == first, row.Symbol)
	}
	lbf, inch := unitOf("lbf"), unitOf("in")
	inverse := fixtureMust(Power(&inch, -2))
	pressure := fixtureMust(Product(&lbf, &inverse))
	check(t, fixtureMust(SymbolOf(&pressure)) == "psi", pressure)
}
