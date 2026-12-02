package unitsglue

import (
	"errors"
	"strings"
)

type unitParser struct {
	text       string
	pos, depth int
}

func (p *unitParser) peek() byte {
	if p.pos >= len(p.text) {
		return 0
	}
	return p.text[p.pos]
}

func (p *unitParser) skipSpace() {
	for p.peek() == ' ' {
		p.pos++
	}
}

func (p *unitParser) syntax(reason string) error {
	return &SyntaxError{Position: p.pos, Reason: reason}
}

func (p *unitParser) symbolEnd() int {
	end := p.pos
	for end < len(p.text) {
		b := p.text[end]
		switch {
		case b == 0xc2 && end+1 < len(p.text) && p.text[end+1] == 0xb5:
			end += 2
		case b >= 'a' && b <= 'z' || b >= 'A' && b <= 'Z' || b == '_':
			end++
		default:
			return end
		}
	}
	return end
}

func (p *unitParser) symbol(end int) (Unit, error) {
	start := p.pos
	found, err := FindUnit(p.text[start:end])
	var unknown *UnknownUnitError
	var prefix *PrefixNotAllowedError
	switch {
	case errors.As(err, &unknown):
		return Unit{}, &UnknownUnitError{Position: unknown.Position + start}
	case errors.As(err, &prefix):
		return Unit{}, &PrefixNotAllowedError{Position: prefix.Position + start}
	case err != nil:
		return Unit{}, err
	case found.IsAffine():
		return Unit{}, &AffineInCompoundError{Position: start}
	}
	p.pos = end
	return found, nil
}

func (p *unitParser) atom() (Unit, error) {
	p.skipSpace()
	switch p.peek() {
	case '1':
		p.pos++
		return NewUnit(Dimension{}, lookupRational("1", "1"), 0)
	case '(':
		if p.depth >= 8 {
			return Unit{}, p.syntax("more than 8 open parentheses")
		}
		p.pos++
		p.depth++
		inner, err := p.expr()
		if err != nil {
			return Unit{}, err
		}
		p.skipSpace()
		if p.peek() != ')' {
			return Unit{}, p.syntax("missing ')'")
		}
		p.pos++
		p.depth--
		return inner, nil
	default:
		if end := p.symbolEnd(); end > p.pos {
			return p.symbol(end)
		}
		return Unit{}, p.syntax("a unit, '1' or '(' is expected")
	}
}

func (p *unitParser) integer() (int32, error) {
	first := p.pos
	negative := p.peek() == '-'
	if negative || p.peek() == '+' {
		p.pos++
	}
	digits := p.pos
	value := int32(0)
	for p.peek() >= '0' && p.peek() <= '9' {
		value = min(100, value*10+int32(p.peek()-'0'))
		p.pos++
	}
	if p.pos == digits {
		return 0, p.syntax("an integer exponent is expected")
	}
	if value > 99 {
		return 0, &SyntaxError{Position: first, Reason: "the exponent is larger than 99"}
	}
	if negative {
		value = -value
	}
	return value, nil
}

func (p *unitParser) term() (Unit, error) {
	base, err := p.atom()
	if err != nil {
		return Unit{}, err
	}
	p.skipSpace()
	if p.peek() != '^' {
		return base, nil
	}
	p.pos++
	p.skipSpace()
	k, err := p.integer()
	if err != nil {
		return Unit{}, err
	}
	return Power(&base, k)
}

func (p *unitParser) expr() (Unit, error) {
	acc, err := p.term()
	if err != nil {
		return Unit{}, err
	}
	for {
		p.skipSpace()
		op := p.peek()
		if op != '*' && op != '/' {
			return acc, nil
		}
		p.pos++
		right, err := p.term()
		if err != nil {
			return Unit{}, err
		}
		if op == '*' {
			acc, err = Product(&acc, &right)
		} else {
			acc, err = Quotient(&acc, &right)
		}
		if err != nil {
			return Unit{}, err
		}
	}
}

// ParseUnit evaluates unit text left to right using *, / and integer powers;
// the result maps to SI as (v+offset)*factor*pi^pi. Only outer ASCII spaces
// are trimmed for an absolute temperature symbol. SyntaxError reports invalid
// grammar, depth > 8 or |exponent| > 99 at byte offsets. UnknownUnitError,
// PrefixNotAllowedError and AffineInCompoundError name the symbol's byte offset;
// NoValueError reports algebra overflow. Affine units must be the whole text.
func ParseUnit(text string) (Unit, error) {
	trimmed := strings.Trim(text, " ")
	for _, row := range lookupUnits {
		if row.Unit.IsAffine() && row.Symbol == trimmed {
			return row.Unit, nil
		}
	}
	p := unitParser{text: text}
	u, err := p.expr()
	if err != nil {
		return Unit{}, err
	}
	p.skipSpace()
	if p.pos < len(text) {
		return Unit{}, p.syntax("unexpected byte after the expression")
	}
	return u, nil
}

// ConvertText converts from one unit text to another as (value-zero)*ratio*pi^pi,
// with the rounding of Convert. InvalidInputError names a nonfinite value first;
// ParseUnit errors in from, then to, precede Convert's dimension and range errors.
func ConvertText[T Float](value T, from string, to string) (T, error) {
	if !isFinite(value) {
		return 0, &InvalidInputError{Name: "value", Reason: "must be finite"}
	}
	a, err := ParseUnit(from)
	if err != nil {
		return 0, err
	}
	b, err := ParseUnit(to)
	if err != nil {
		return 0, err
	}
	return Convert(value, &a, &b)
}
