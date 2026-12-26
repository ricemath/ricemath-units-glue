# Convert numbers with an uncertainty

Convert a measured value together with its standard deviation. The plain call stays as it is. The measured call is an addition for values that have an uncertainty.

## The plain call

`convert_text` takes a value and two unit texts. It gives the value in the second unit.

```rust
use ricemath_units_glue::convert_text;
let metres = convert_text(2.5_f64, "km", "m")?;
assert_eq!(metres.to_bits(), 2500.0_f64.to_bits());
Ok::<(), ricemath_units_glue::Error>(())
```

## Without uncertainty nothing changes

The plain call has the same signature, the same result bits and the same speed as before. You change nothing in a program that has no uncertainty.

The measured call has a standard deviation `std_dev`. A `std_dev` of 0 means an exact value. The value of the measured result then has the bits of the plain result.

```rust
use ricemath_units_glue::convert_text;
use ricemath_units_glue::uncertain::{Measured, convert_text_u};
let plain = convert_text(68.0_f64, "degF", "degC")?;
let exact = convert_text_u(Measured::exact(68.0_f64), "degF", "degC")?;
assert_eq!(exact.value().to_bits(), plain.to_bits());
assert_eq!(exact.std_dev().to_bits(), 0.0_f64.to_bits());
Ok::<(), ricemath_units_glue::Error>(())
```

## The plain and the measured call side by side

Take 68 degF with a standard deviation of 1.8 degF. The plain call converts the value. The measured call converts the value and the standard deviation.

| Call | Input | Result |
|---|---|---|
| Plain: `convert_text(68.0, "degF", "degC")` | 68 | 20 degC |
| Measured: `convert_text_u(Measured::new(68.0, 1.8)?, "degF", "degC")` | 68, `std_dev` 1.8 | 20 degC, `std_dev` 1 degC |

```rust
use ricemath_units_glue::convert_text;
use ricemath_units_glue::uncertain::{Measured, convert_text_u};
let plain = convert_text(68.0_f64, "degF", "degC")?;
let measured = convert_text_u(Measured::new(68.0_f64, 1.8)?, "degF", "degC")?;
assert!((plain - 20.0).abs() < 1e-12);
assert!((measured.value() - 20.0).abs() < 1e-12);
assert!((measured.std_dev() - 1.0).abs() < 1e-12);
Ok::<(), ricemath_units_glue::Error>(())
```

In the other languages the measured call has the same name with the ending `_u` or `U`. For example, COBOL calls `rm_unitsglue_convert_text_u`, and Excel has `UNITSGLUE.CONVERT_TEXT_U`, which returns one row: the value and the `std_dev`.

## Why the offset does not change std_dev

`std_dev` has the unit of its number. A temperature `std_dev` is a difference between two temperatures, not a point on a scale. A difference of 1.8 degF is a difference of 1 degC. The zero point of the scale cancels when you subtract two temperatures. So the library multiplies `std_dev` by the absolute value of the factor and never adds the offset.

If the library added the offset, 1.8 degF would become a std_dev of -16.8 degC, which is not a difference at all.

## Errors

A `std_dev` that is negative, infinite or NaN is an error. The error names `std_dev`.

`Measured` is the type of `ricemath_core::measured`, shared by the ricemath libraries.

## Related

[Convert Celsius, Fahrenheit and temperature differences](convert-temperature-scales-and-differences.md) · [Convert values between SI and US customary units](convert-si-and-us-customary-units.md)
