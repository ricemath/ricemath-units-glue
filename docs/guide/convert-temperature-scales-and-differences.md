# Convert Celsius, Fahrenheit and temperature differences

Convert absolute Celsius (`degC`), Fahrenheit (`degF`), kelvin (`K`) and Rankine (`degR`) temperatures with `convert_text`. Use `delta_degC` and `delta_degF` for temperature differences, including heat-transfer compound units.

## Convert a temperature and a difference

These are test inputs, not material properties. Run the body in a function returning `Result`; [the tests](../../tests/doc_examples.rs) do this.

```rust
use ricemath_units_glue::{Error, convert_text, parse_unit};
use std::io::{self, Write};
let celsius = convert_text(32.0_f64, "degF", "degC")?;
assert_eq!(celsius.to_bits(), 0.0_f64.to_bits());
let difference = convert_text(1.0_f64, "delta_degC", "K")?;
assert_eq!(difference.to_bits(), 1.0_f64.to_bits());
assert!(matches!(
    parse_unit("degC/m"),
    Err(Error::AffineInCompound { .. })
));
let gradient = parse_unit("delta_degC/m")?;
assert_eq!(gradient, parse_unit("K/m")?);
writeln!(
    io::stdout().lock(),
    "{celsius} degC; difference {difference} K"
)?;
Ok::<(), Box<dyn core::error::Error>>(())
```

## Inputs

| Name | Unit | Valid range | Outside it |
|---|---|---|---|
| Absolute `value` | `degC`, `degF`, `K`, `degR` | Any finite `f32` or `f64`; no physical temperature range is enforced | NaN or infinity: `InvalidInput`; nonfinite result: `NoValue` |
| Difference `value` | `delta_degC`, `delta_degF`, `K`, `degR` | Finite value, including negative differences | Same float errors |
| `from`, `to` | Unit text | Matching dimensions; `degC` or `degF` only as the whole trimmed text | Parser error or `DimensionMismatch` |

## Errors

Propagate `Error` with `?`. On `AffineInCompound`, decide whether the input represents an absolute temperature or a difference. Keep absolute scales alone; use delta units in compounds. Even `(degC)` and `degC^1` are rejected. `Syntax`, `UnknownUnit` and `PrefixNotAllowed` report byte offsets in the relevant unit text.
`NoValue` also covers unrepresentable coefficients or exact arithmetic overflow. Include a fallback arm when matching the non-exhaustive `Error` enum.

## Accuracy

The [report](../validation-report.json) gives `convert_text` worst errors 0.8015 (`f64`) and 0.8701 (`f32`), over its replayed cases, not a temperature-only measurement. Errors are in units of `eps * scale + tiny`, with `scale = |ratio * pi^pi| * (|value| + |zero|)`. The bound multiplier is 4 for temperature conversions. The stable method `(value - zero) * ratio` gives exact zero at the rounded zero point. See [the conversion spec](../../spec/convert.yaml) and [parser spec](../../spec/parse.yaml).

## Pitfalls

Absolute Fahrenheit conversion includes an offset; a Fahrenheit difference only changes scale. The crate checks units and numerical representability, not physical plausibility or absolute zero. `K` and `degR` are linear units. Choose `f64` when `f32` cannot represent the required normal coefficients; neither type prevents overflow for all finite inputs. Near a zero point, the stated bound is not a relative-error guarantee.

## Related

[Convert scalar and slice values](convert-si-and-us-customary-units.md) · [Parse compound units](parse-unit-text-and-si-prefixes.md) · [Build linear unit products](build-unit-products-powers-and-roots.md). For parsed units, use `convert` or prepare a reusable `converter`; see the [function index](../../README.md#find-a-function-by-task).
