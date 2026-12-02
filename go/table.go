package unitsglue

import "strconv"

// Kind groups table units by definition; it has no scale or unit and no validation.
type Kind int

const (
	// KindSiBase identifies SI base units and the gram; no scale or errors.
	KindSiBase Kind = iota
	// KindSiDerived identifies named SI derived units; no scale or errors.
	KindSiDerived
	// KindSiAccepted identifies units accepted for use with SI; no scale or errors.
	KindSiAccepted
	// KindCustomary identifies customary and other non-SI units; no scale or errors.
	KindCustomary
	// KindTemperature identifies Rankine, Fahrenheit and temperature differences; no errors.
	KindTemperature
)

// String returns the Rust category name, or Kind(n) for unknown n; no units or errors.
func (k Kind) String() string {
	switch k {
	case KindSiBase:
		return "SiBase"
	case KindSiDerived:
		return "SiDerived"
	case KindSiAccepted:
		return "SiAccepted"
	case KindCustomary:
		return "Customary"
	case KindTemperature:
		return "Temperature"
	default:
		return "Kind(" + strconv.Itoa(int(k)) + ")"
	}
}

// UnitDef holds unit-table metadata and the SI = (v + offset)*factor*pi^pi map.
// It adds no validation or errors to Unit.
type UnitDef struct {
	Symbol     string // Parser symbol, case-sensitive.
	Name       string // Unit name.
	Kind       Kind   // Definition category.
	Prefixable bool   // Whether an SI prefix may precede Symbol.
	Unit       Unit   // Exact SI mapping.
}

// Prefix describes the unitless factor 10^Exponent; metadata adds no checks or errors.
type Prefix struct {
	Symbol   string // Prefix symbol, including u and µ for micro.
	Name     string // Prefix name.
	Exponent int32  // Dimensionless integer power of ten.
}

// Role identifies an argument's direction; it has no scale or unit and no validation.
type Role int

const (
	// RoleInput identifies a function input; no scale, units or errors.
	RoleInput Role = iota
	// RoleOutput identifies a function output; no scale, units or errors.
	RoleOutput
)

// String returns input, output, or Role(n) for unknown n; no units or errors.
func (r Role) String() string {
	switch r {
	case RoleInput:
		return "input"
	case RoleOutput:
		return "output"
	default:
		return "Role(" + strconv.Itoa(int(r)) + ")"
	}
}

// Argument holds a specification's unit text and SI = (v + offset)*factor*pi^pi map.
// It adds no validation or errors to Unit.
type Argument struct {
	Krate      string // Crate package name.
	Function   string // Function name in the specification.
	Variant    string // Specification variant, such as si or ip.
	Role       Role   // Input or output.
	Name       string // Argument name in the specification.
	Stated     string // Unit text as stated in the specification.
	Expression string // Unit text in this package's grammar.
	Unit       Unit   // Exact SI mapping.
}
