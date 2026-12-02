// Package unitsglue ports this repository's Rust crate ricemath-units-glue:
// exact unit definitions, unit text parsing, checked float32 and float64
// conversions, and the units stated by other ricemath crates' specifications.
// Units include the SI base and named derived units and prefixes; inch, foot,
// mile, pound, pound-force, psi, atm, bar, torr, mmHg, BTU_IT, cal_IT, kWh,
// horsepower, US gallon, litre, degree, minute, hour, day, Rankine, Fahrenheit,
// Celsius, and temperature differences.
package unitsglue

// Version is the version shared with the Rust crate.
const Version = "0.1.0"

// Float admits both supported floating-point types, including named types.
type Float interface{ ~float32 | ~float64 }
