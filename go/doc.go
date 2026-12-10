// Package unitsglue is a port of the Rust crate ricemath-units-glue. It
// calculates with units: exact unit definitions, unit text parsing, checked
// conversions, and the unit algebra.
//
// The package is pure Go. It uses the standard library only. It needs no cgo
// and no other module.
//
// # Units
//
// The unit set holds the SI base and named derived units with prefixes. It
// also holds inch, foot, mile, pound, pound-force, psi, atm, bar, torr, mmHg,
// BTU_IT, cal_IT, kWh, horsepower, US gallon, litre, degree, minute, hour,
// day, Rankine, Fahrenheit, Celsius, and temperature differences.
// Use [FindUnit] to look up a symbol. Use [ParseUnit] to read a unit
// expression. Use [Product], [Quotient], [Power], and [Root] to combine units.
//
// # Conversion
//
// Use [Convert] to convert a value from one unit to another. Use
// [ConvertExact] and [ConvertText] for exact text results.
//
// # Types
//
// The type set [Float] is ~float32 | ~float64. Functions that take a value
// are generic over [Float]. Algebra and conversion functions take pointers to
// [Unit].
//
// # Errors
//
// Functions return a value and an error. Use errors.Is with a sentinel such
// as [ErrNoValue] to classify an error. Use errors.As with a pointer to a
// concrete type such as [NoValueError] to read its fields.
//
// # Examples
//
// See the examples of this package for complete programs.
package unitsglue
