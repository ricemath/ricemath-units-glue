# Check function argument units

Check a caller's unit against a function argument's stated unit with `check_argument`, find one argument with `find_argument`, or list a signature with `arguments`. The generated table holds ricemath-psychro SI and IP argument units.

## Check Fahrenheit input for an SI dry-bulb argument

These are test inputs. This checks and converts units; it does not call psychro. Run the body in a function returning `Result`, as in [the example tests](../../tests/doc_examples.rs).

```rust
use ricemath_units_glue::{
    Error, arguments, check_argument, convert, find_argument, find_unit,
};
let signature = arguments("ricemath-psychro", "calc_from_rel_hum", "si")?;
let argument = find_argument("ricemath-psychro", "calc_from_rel_hum", "si", "t_dry_bulb")?;
assert!(signature.iter().any(|row| row == argument));
let caller = find_unit("degF")?;
let map = check_argument(argument, &caller)?;
assert_eq!(map.pi(), 0);
let celsius = convert(32.0_f64, &caller, &argument.unit)?;
assert_eq!(celsius.to_bits(), 0.0_f64.to_bits());
assert!(matches!(
    check_argument(argument, &find_unit("m")?),
    Err(Error::DimensionMismatch { .. })
));
assert!(find_argument("ricemath-psychro", "calc_from_rel_hum", "si", "missing").is_err());
Ok::<(), Error>(())
```

## Inputs

| Name | Unit | Valid range | Outside it |
|---|---|---|---|
| `krate`, `function`, `variant`, `name` | Exact text keys | Names in `ARGUMENTS`; variants `si` and `ip` | `InvalidInput` names the missing key |
| `argument` | `Argument` reference | Stated unit selected from the signature | Lookup errors precede checking |
| `unit` | Caller runtime `Unit` | Same dimension as `argument.unit`; exact map fits `i128` | `DimensionMismatch` or `NoValue` |
| Conversion `value` | Caller unit | Finite `f32` or `f64`; representable coefficients and result | `InvalidInput` or `NoValue` |

## Errors

Lookup checks `krate`, `function`, `variant`, then `name`, in that order; spelling, case and whitespace must match. On `DimensionMismatch`, correct the caller unit. `NoValue` means the exact conversion map cannot be represented. The separate `convert` call can also fail its float checks. Propagate errors with `?`; include a fallback arm when matching `Error`.

## Accuracy

The [validation report](../validation-report.json) checks exact results for `arguments` (33 rows), `find_argument` (89) and `check_argument` (33), including expected errors. These validate lookup and exact maps, not psychrometric calculations. Numeric conversion uses `convert`; see [its accuracy notes](convert-si-and-us-customary-units.md).

## Pitfalls

The [signature spec](../../spec/signature.yaml) records 314 psychro rows. The fluid-friction and heat-exchanger specs state no units and contribute no rows; see [decision D-U8](../../PLAN.md). A dimension check does not validate physical ranges or run the named function. The map goes from caller units to stated units: `target = (source - zero) * ratio * pi^pi`. Use `convert` to apply the conversion to a value.

## Related

[Temperature scales and differences](convert-temperature-scales-and-differences.md) · [Parse caller unit text](parse-unit-text-and-si-prefixes.md) · [Convert values](convert-si-and-us-customary-units.md) · [Guide index](index.md).
