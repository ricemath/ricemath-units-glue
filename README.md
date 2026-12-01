# ricemath-units-glue

Units at the edge of numeric code, in Rust: exact unit definitions (the SI base units, the 22 SI derived
units with special names, the 24 SI prefixes, and the non-SI units of engineering work: inch, foot, mile,
pound, pound-force, psi, atm, bar, torr, mmHg, `BTU_IT`, `cal_IT`, kWh, horsepower, US gallon, litre,
degree, minute, hour, day, Rankine, Fahrenheit and the temperature differences), `const` dimension
arithmetic, a parser of unit text (`kg*m/s^2`, `W/(m^2*K)`, `BTU_IT/(h*ft^2*delta_degF)`) with typed errors,
`f32` and `f64` conversion with a dimension check, and a table of the units that the specs of other ricemath
crates state for their arguments. `no_std`, no allocation, no unsafe code.

## Status: started, nothing published

The repository is seeded: the dimension and unit types, exact `i128` rationals, the generated unit table,
the unit algebra (`product`, `quotient`, `power`, `root`, `factor_value`, `conversion`), the oracle fixtures
of every planned function and the gate. The SkyBuild factory writes the other functions row by row
(`PLAN.md`). Nothing is on crates.io; the crate has `publish = false`.

Every factor is exact and is checked against a second chain of units and against `scipy.constants`.

```rust
use ricemath_units_glue::algebra::{conversion, power, product};
use ricemath_units_glue::{Dimension, UNITS};
let unit = |s: &str| UNITS.iter().find(|d| d.symbol == s).map(|d| d.unit).unwrap();
let psi = product(&unit("lbf"), &power(&unit("in"), -2).unwrap()).unwrap();
assert_eq!(psi, unit("psi"));
assert_eq!(psi.dimension(), Dimension::PRESSURE);
// (F - 32) * 5/9: the exact map from degF to degC.
let c = conversion(&unit("degF"), &unit("degC")).unwrap();
assert_eq!((c.zero().numer(), c.zero().denom()), (32, 1));
```

This crate is not a typed quantity system: for compile-time units use the crate `uom`. Values are plain
`f32` and `f64`; a unit is a run-time value. An absolute temperature scale (`degC`, `degF`) is accepted
only alone; use `delta_degC` or `delta_degF` in a compound unit.

## Functions

The release row fills this table (function, domain, method, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
