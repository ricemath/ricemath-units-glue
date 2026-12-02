# Build unit products, powers and exact roots

Build compound units with `product`, `quotient` and integer `power`, and recover an exact unit root with `root`. The SI dimension exponents and rational factors are checked; roots are accepted only when exact.

## Build pressure from force and area

These are test inputs. Run the body in a Rust function returning `Result`; [the example tests](../../tests/doc_examples.rs) do this.

```rust
use ricemath_units_glue::{Error, find_unit, power, product, quotient, root, symbol_of};
use std::io::{self, Write};
let inch = find_unit("in")?;
let area = power(&inch, 2)?;
assert_eq!(root(&area, 2)?, inch);
let pressure = quotient(&find_unit("lbf")?, &area)?;
assert_eq!(pressure, find_unit("psi")?);
assert_eq!(product(&pressure, &area)?, find_unit("lbf")?);
assert!(matches!(
    root(&find_unit("gal")?, 3),
    Err(Error::InvalidInput { .. })
));
writeln!(
    io::stdout().lock(),
    "pressure unit: {}",
    symbol_of(&pressure)?
)?;
Ok::<(), Box<dyn core::error::Error>>(())
```

## Inputs

| Name | Unit | Valid range | Outside it |
|---|---|---|---|
| `a`, `b`, `u` | Runtime `Unit` | Linear units; rational factor fits `i128`; dimension exponents fit `i32`; unit pi power magnitude at most 4 | Affine: `InvalidInput`; overflow: `NoValue` |
| Power `k` | Dimensionless integer | Any `i32`, including zero and negative values, subject to result limits | `NoValue` on overflow |
| Root `n` | Dimensionless integer | `n >= 1`; dimension, rational factor and pi power have an exact root | `InvalidInput` for invalid or inexact root |

## Errors

Propagate errors with `?`. For `InvalidInput`, check affine operands or the root degree and exactness. Use temperature differences rather than absolute Celsius or Fahrenheit in algebra. For `NoValue`, inspect the requested powers and exact factor sizes; changing float type cannot fix an exact arithmetic overflow. `symbol_of` returns `InvalidInput` if no table row matches. Lookups can return `UnknownUnit` or `PrefixNotAllowed`. Include a fallback arm when matching `Error`.

## Accuracy

The [report](../validation-report.json) compares exact text for `product` (24 rows), `quotient` (24), `power` (21), `root` (18) and `conversion` (23), including expected errors. `symbol_of` also uses exact text equality. If a numeric SI factor is needed, `factor_value` has `worst` 0.8015 (`f64`) and 0.8303 (`f32`) in units of `eps * scale + tiny`; these are measured errors, not relative-error promises. See [the algebra spec](../../spec/algebra.yaml).

## Pitfalls

`root` does not approximate: the cube root of a US gallon is rejected. Affine units are refused even for a zero power. Text parsing limits exponents to magnitude 99; the algebra accepts an `i32` but still checks the result. `factor_value` excludes an absolute temperature offset and can fail below the chosen type's smallest normal value, including for `f32`. Use `conversion` for a dimension-checked exact map; use `convert` to apply the map to a value.

## Related

[Parse compound unit text](parse-unit-text-and-si-prefixes.md) · [Convert SI and US customary values](convert-si-and-us-customary-units.md) · [Temperature scales and differences](convert-temperature-scales-and-differences.md). See `factor_value`, `conversion`, `symbol_of` and dimension arithmetic in the [function index](../../README.md#find-a-function-by-task).
