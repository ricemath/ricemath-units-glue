# Parse unit text and look up SI prefixes

Parse SI and US customary unit expressions such as `kg*m/s^2` with `parse_unit`, look up one symbol with `find_unit`, and inspect an SI prefix with `find_prefix`. `convert_text` parses source and target units and converts a value.

## Parse a force and convert a distance

These are test inputs. Run the body in a function returning `Result`, as in [the example tests](../../tests/doc_examples.rs).

```rust
use ricemath_units_glue::{convert_text, find_prefix, find_unit, parse_unit};
use std::io::{self, Write};
let force = parse_unit("kg*m/s^2")?;
assert_eq!(force, find_unit("N")?);
assert_eq!(find_unit("µm")?, find_unit("um")?);
let kilo = find_prefix("k")?;
let distance = convert_text(1000.0_f64, "m", "km")?;
assert_eq!(distance.to_bits(), 1.0_f64.to_bits());
writeln!(
    io::stdout().lock(),
    "{distance} km; kilo exponent {}",
    kilo.exponent
)?;
Ok::<(), Box<dyn core::error::Error>>(())
```

## Inputs

| Name | Unit | Valid range | Outside it |
|---|---|---|---|
| `text`, `from`, `to` | Unit expression | `*`, `/`, `^`, parentheses, `1`, symbols, ASCII spaces; signed integer exponent magnitude at most 99; at most 8 open parentheses | `Syntax` at a byte offset |
| `symbol` | Unit or prefix text | Whole case-sensitive symbol; prefix only on a prefixable unit | `UnknownUnit` or `PrefixNotAllowed` |
| Conversion `value` | `from` | Finite `f32` or `f64`; compatible target dimension and representable map | `InvalidInput`, `DimensionMismatch` or `NoValue` |

## Errors

Use `?` to return errors. Report `Syntax` positions as UTF-8 byte offsets, not character indices. Correct an unknown symbol rather than guessing a unit. `PrefixNotAllowed` means the base symbol exists but refuses that prefix. `AffineInCompound` requires a delta unit for a temperature difference. `NoValue` means checked factor, exponent, pi or float limits were exceeded. Match `Error` with a fallback arm.
For `convert_text`, nonfinite values are checked first, then source text, then target text, then conversion.

## Accuracy

The [report](../validation-report.json) uses exact text equality for `parse_unit`, `find_unit` and `find_prefix`. `convert_text` has `worst` 0.8015 (`f64`) and 0.8701 (`f32`) in units of `eps * scale + tiny`, not relative error. `scale = |ratio * pi^pi| * (|value| + |zero|)`; the conversion bound multiplier is 4, or 8 with pi. See the [parser](../../spec/parse.yaml) and [lookup](../../spec/lookup.yaml) specs.

## Pitfalls

Exact symbols win before prefix lookup. Use `mg`, not `mkg`; both `µ` and `u` mean micro. Symbols contain ASCII letters, `_` and `µ`, not digits. Write `m^2`, not `m2`; multiplication must be explicit. Only ASCII spaces are whitespace. Division and multiplication associate left to right: `a/b*c` means `(a/b)*c`. Parenthesize a compound denominator.
Text exponents within the grammar can still overflow exact factors (`g^13`) or pi powers (`deg^5`). Absolute `degC` and `degF` must stand alone. Parsed units do not select a float type; conversion does. `f32` can reject a coefficient that is representable in `f64`.

## Related

[Convert values and batches](convert-si-and-us-customary-units.md) · [Temperature differences](convert-temperature-scales-and-differences.md) · [Build units without parsing](build-unit-products-powers-and-roots.md). Use `format_base` for dimension text or `symbol_of` for a table symbol; see the [function index](../../README.md#find-a-function-by-task).
