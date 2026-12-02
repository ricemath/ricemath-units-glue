# Format dimensions as SI base units

Format a dimension as SI base unit text with `format_base`, or find a unit's table symbol with `symbol_of`. Base text describes dimensions; a table symbol also identifies the unit's scale and offset.

## Format pressure and find a unit symbol

These are test inputs. Run the body in a function returning `Result`, as in [the example tests](../../tests/doc_examples.rs).

```rust
use ricemath_units_glue::{Dimension, Error, find_unit, format_base, parse_unit, symbol_of};
let mut buffer = [0_u8; 32];
let text = format_base(Dimension::PRESSURE, &mut buffer)?;
assert_eq!(text, "kg*m^-1*s^-2");
assert_eq!(parse_unit(text)?, find_unit("Pa")?);
assert_eq!(symbol_of(&find_unit("Btu")?)?, "BTU_IT");
assert_eq!(format_base(Dimension::DIMENSIONLESS, &mut buffer)?, "1");
assert!(matches!(
    format_base(Dimension::PRESSURE, &mut []),
    Err(Error::InvalidInput { name: "buf", .. })
));
assert!(symbol_of(&find_unit("km")?).is_err());
Ok::<(), Error>(())
```

## Inputs

| Name | Unit | Valid range | Outside it |
|---|---|---|---|
| `d` | Dimension exponents | Every `i32` exponent in order `kg`, `m`, `s`, `A`, `K`, `mol`, `cd` | No exponent restriction in formatting |
| `buf` | Caller-owned bytes | Enough space for the entire text; returned `&str` borrows it | `InvalidInput` named `buf` |
| `u` | Runtime `Unit` | Entire unit equals a row of `UNITS` | `InvalidInput` named `u` |

## Errors

Propagate errors with `?`. Enlarge a short buffer and retry; the capacity is checked before writing. `symbol_of` requires a table match, so a valid prefixed or compound unit can have no symbol. `NoValue` covers failure to read the written bytes as UTF-8. Include a fallback arm when matching the non-exhaustive `Error` enum.

## Accuracy

The [validation report](../validation-report.json) compares exact text for `format_base` (60 rows) and `symbol_of` (68 rows), including expected errors. These functions do no float conversion. The [format spec](../../spec/format.yaml) records the text and alias rules.

## Pitfalls

`format_base` discards scale and offset: formatting the dimension of `psi` gives the SI pressure form, not a label for psi values. `symbol_of` picks the first equal table row: `Btu` gives `BTU_IT`, and `delta_degC` gives `K`. Dimensionless text is `1`. Formatting accepts all `i32` exponents, while parsing limits text exponents to magnitude 99 and checks exact factors.

## Related

[Parse unit text](parse-unit-text-and-si-prefixes.md) · [Build unit products and roots](build-unit-products-powers-and-roots.md) · [Convert values](convert-si-and-us-customary-units.md) · [Guide index](index.md).
