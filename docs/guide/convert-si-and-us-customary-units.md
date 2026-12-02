# Convert values between SI and US customary units

Convert SI and US customary values with `convert`, keep rational results with `convert_exact`, or convert a slice with `convert_slice`. Factors use the crate's stated SI and NIST SP 811 definitions.

## Convert one value and a batch

These are test inputs. Run the body in a Rust function returning `Result`, as in [the example tests](../../tests/doc_examples.rs).

```rust
use ricemath_units_glue::{
    Rational, convert, convert_exact, convert_slice, converter, find_unit,
};
use std::io::{self, Write};
let metres = find_unit("m")?;
let kilometres = find_unit("km")?;
let distance = convert(1000.0_f64, &metres, &kilometres)?;
let reusable = converter::<f64>(&metres, &kilometres)?;
assert_eq!(distance.to_bits(), reusable.apply(1000.0)?.to_bits());
let mut readings = [0.0_f64, 1000.0]; // m
convert_slice(&mut readings, &metres, &kilometres)?;
assert_eq!(readings, [0.0, 1.0]);
let exact = convert_exact(Rational::ONE, &find_unit("atm")?, &find_unit("torr")?)?;
assert_eq!(exact, Rational::from_int(760)?);
writeln!(
    io::stdout().lock(),
    "{distance} km; {readings:?} km; {exact} torr"
)?;
Ok::<(), Box<dyn core::error::Error>>(())
```

## Inputs

| Name | Unit | Valid range | Outside it |
|---|---|---|---|
| `value`, slice entries | `from` | Finite `f32` or `f64`; negative and subnormal values accepted | NaN or infinity: `InvalidInput` |
| `from`, `to` | Runtime `Unit` | Same dimension; exact map fits `i128`; nonzero float coefficients must be normal | `DimensionMismatch` or `NoValue` |
| Exact `value` | `from` | `Rational`; intermediate results fit `i128`; map has no pi power | `NoValue` |

## Errors

Propagate errors with `?` as above. On `DimensionMismatch`, correct the selected units. On `InvalidInput`, reject nonfinite measurements. On `NoValue`, check magnitude, coefficient range and exact arithmetic limits. Lookup can also return `UnknownUnit` or `PrefixNotAllowed`.
`convert_slice` leaves every entry unchanged on any error; an empty slice is accepted.
`Error` is non-exhaustive: include a fallback arm when matching it.

## Accuracy

The [report](../validation-report.json) records `worst` 0.9630 for `f64` and 1.299 for `f32` for each of `convert`, `converter` and `convert_slice`. These are errors in units of `eps * scale + tiny`, not relative errors. Here `scale = |ratio * pi^pi| * (|value| + |zero|)`; the bound multiplier is 4, or 8 with pi. `convert_exact` has exact text equality on its reference rows. See [conversion](../../spec/convert.yaml) and [batch](../../spec/batch.yaml) specs.

## Pitfalls

`gal` means US liquid gallon; `lb` and `lbm` mean mass; `Btu` means `BTU_IT`. Conventional `mmHg` differs from `torr`. A conversion can fail in `f32` because a required coefficient is subnormal, even when the desired result seems small. Finite inputs can overflow the result; subnormal results are accepted. Exact conversion refuses a nonzero pi power even for zero input.

## Related

[Temperature scales and differences](convert-temperature-scales-and-differences.md) · [Parse unit text](parse-unit-text-and-si-prefixes.md) · [Build unit products](build-unit-products-powers-and-roots.md). Use `conversion` for the exact ratio and zero point; see the [function index](../../README.md#find-a-function-by-task).
