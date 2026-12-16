package unitsglue

import "strconv"

// FormatBase writes kg*m*s*A*K*mol*cd in SI exponent order, omitting zero powers
// and the ^1 suffix; a dimensionless input gives 1. InvalidInputError names buf
// when too short, leaving it untouched. Excess bytes are preserved.
func FormatBase(d Dimension, buf []uint8) (string, error) {
	symbols := [...]string{"kg", "m", "s", "A", "K", "mol", "cd"}
	var text [128]byte
	out := text[:0]
	for i, exponent := range d.Exponents {
		if exponent == 0 {
			continue
		}
		if len(out) != 0 {
			out = append(out, '*')
		}
		out = append(out, symbols[i]...)
		if exponent != 1 {
			out = append(out, '^')
			out = strconv.AppendInt(out, int64(exponent), 10)
		}
	}
	if len(out) == 0 {
		out = append(out, '1')
	}
	if len(buf) < len(out) {
		return "", &InvalidInputError{Name: "buf", Reason: "is too short for the text"}
	}
	copy(buf, out)
	return string(buf[:len(out)]), nil
}

// SymbolOf returns the first table symbol whose whole SI mapping equals u,
// including dimension, factor, pi power, offset and stored value. InvalidInputError
// names u when no row is equal. Table order resolves aliases.
func SymbolOf(u *Unit) (string, error) {
	for i := range lookupUnits {
		row := &lookupUnits[i]
		if equalLookupUnit(&row.Unit, u) {
			return row.Symbol, nil
		}
	}
	return "", &InvalidInputError{Name: "u", Reason: "no unit of the table is equal"}
}

func equalLookupUnit(a, b *Unit) bool {
	return a.Dimension() == b.Dimension() && a.Pi() == b.Pi() && a.Value() == b.Value() &&
		a.Factor().Numer().Cmp(b.Factor().Numer()) == 0 && a.Factor().Denom().Cmp(b.Factor().Denom()) == 0 &&
		a.Offset().Numer().Cmp(b.Offset().Numer()) == 0 && a.Offset().Denom().Cmp(b.Offset().Denom()) == 0
}
