package unitsglue

import (
	"regexp"
	"strconv"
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
	p.pos = len(p.text) - len(strings.TrimLeft(p.text[p.pos:], " "))
}

func (p *unitParser) syntax(reason string) error {
	return &SyntaxError{Position: p.pos, Reason: reason}
}

var unitSymbol = regexp.MustCompile(`^[a-zA-Z_µ]+`)

func (p *unitParser) symbol(end int) (Unit, error) {
	start := p.pos
	found, err := FindUnit(p.text[start:end])
	switch e := err.(type) {
	case *UnknownUnitError:
		return Unit{}, &UnknownUnitError{Position: e.Position + start}
	case *PrefixNotAllowedError:
		return Unit{}, &PrefixNotAllowedError{Position: e.Position + start}
	}
	if err != nil {
		return Unit{}, err
	}
	if found.IsAffine() {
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
		if name := unitSymbol.FindString(p.text[p.pos:]); name != "" {
			return p.symbol(p.pos + len(name))
		}
		return Unit{}, p.syntax("a unit, '1' or '(' is expected")
	}
}

var unitExponent = regexp.MustCompile(`^[+-]?[0-9]+`)

func (p *unitParser) integer() (int32, error) {
	first := p.pos
	token := unitExponent.FindString(p.text[first:])
	if token == "" {
		if p.peek() == '+' || p.peek() == '-' {
			p.pos++
		}
		return 0, p.syntax("an integer exponent is expected")
	}
	p.pos += len(token)
	value, err := strconv.ParseInt(token, 10, 32)
	if err != nil || value < -99 || value > 99 {
		return 0, &SyntaxError{Position: first, Reason: "the exponent is larger than 99"}
	}
	return int32(value), nil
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
	for err == nil {
		p.skipSpace()
		op := p.peek()
		if op != '*' && op != '/' {
			break
		}
		p.pos++
		var right Unit
		right, err = p.term()
		if err != nil {
			break
		}
		combine := Product
		if op == '/' {
			combine = Quotient
		}
		acc, err = combine(&acc, &right)
	}
	return acc, err
}

// ParseUnit evaluates *, / and integer powers: SI = (v+offset)*factor*pi^pi.
// SyntaxError reports grammar/depth/exponent limits at byte offsets; lookup and
// affine errors report symbol offsets. NoValueError reports algebra overflow.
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

// ConvertText computes (value-zero)*ratio*pi^pi in the target unit. Errors are
// InvalidInputError for nonfinite value, then from/to parse errors, then Convert errors.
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
