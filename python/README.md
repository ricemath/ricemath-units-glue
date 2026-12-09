# pyrmathunitsglue

`pyrmathunitsglue` converts values between SI and US customary units, for engineers and scientists.
It reads unit text, converts temperature scales and checks dimensions.
It uses exact rational definitions from the SI and NIST SP 811, as commonly known.

## Install

Run this command:

```sh
pip install pyrmathunitsglue
```

The package needs CPython 3.11 or later.
There are wheels for these platforms:

- Linux x86_64 and aarch64
- macOS x86_64 and arm64
- Windows AMD64

A wheel has no runtime dependency.
The [install instructions](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/python.md#install) also tell you how to build from source.
Read the [install guide](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/python-notes.md) for more.

## Example

```python
import pyrmathunitsglue as glue

foot = glue.find_unit("ft")
metre = glue.find_unit("m")
print(f"3 ft in m: {glue.convert(3.0, foot, metre):.15g}")
print(f"32 degF in degC: {glue.convert_text(32.0, 'degF', 'degC'):.6g}")
print(f"force factor: {glue.parse_unit('kg*m/s^2').value:.15g}")
try:
    glue.convert_text(1.0, "m", "s")
except glue.DimensionMismatchError as error:
    print(f"error: {type(error).__name__}")
```

The example prints this output:

```text
3 ft in m: 0.9144
32 degF in degC: 0
force factor: 1
error: DimensionMismatchError
```

## What you can calculate

Each function also has an `_f32` form, for example `convert_f32`.

Conversion:

- `convert`: convert a value between two units.
- `convert_text`: convert a value between two unit texts.
- `convert_exact`: convert a rational value exactly.
- `conversion`: get the exact map between two units.

Unit text and symbols:

- `parse_unit`: read unit text.
- `find_unit`: get the unit of a symbol or prefixed symbol.
- `find_prefix`: get the prefix of a symbol.
- `symbol_of`: get the symbol of a unit.
- `format_base`: write the SI base form into a `bytearray`.

Unit algebra:

- `product`: multiply two units.
- `quotient`: divide two units.
- `power`: raise a unit to an integer power.
- `root`: take an exact root of a unit.
- `factor_value`: get the unit factor as a `float`.

Argument units of other functions:

- `arguments`: get the stated argument units of a function.
- `find_argument`: get one argument and its stated unit.
- `check_argument`: get the exact map from your unit to the stated unit.

The argument table contains stated units from `ricemath-psychro` (`si` and `ip`).
These functions check units only. They do not run the other library.

The [Python interface document](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/python.md) gives the result type of each function.

## Errors and number types

`UnitsGlueError` is the base class of the calculation errors.

| Exception | Cause |
|---|---|
| `InvalidInputError` | An input is not valid, for example NaN, infinity or an inexact root. |
| `UnitSyntaxError` | The unit text does not obey the grammar or its limits. |
| `UnknownUnitError` | No unit or prefix matches the symbol. |
| `PrefixNotAllowedError` | The unit does not accept the prefix, for example `mkg` or `kft`. |
| `AffineInCompoundError` | Absolute `degC` or `degF` is part of a compound unit. |
| `DimensionMismatchError` | The dimensions are not compatible. |
| `NoValueError` | The result cannot be represented, or `convert_exact` needs pi. |
| `NullPointerError` | A required pointer is null. |
| `PanicError` | The package caught a panic in the compiled code. |
| `UnknownErrorError` | The core gave an error that the package does not know. |

`NoValueError` is also an `ArithmeticError`.
The other subclasses of `UnitsGlueError` are also a `ValueError`.
`LibraryNotFoundError` is an `OSError`. It tells you that a shared library did not load.

The number types are these:

- A value to convert is a `float` or an `int`. The result is a `float`.
- An `_f32` function rounds to binary32 and returns that value as a `float`.
- `convert_exact` takes and returns a `Rational`. Its `num` and `den` are integers that fit i128.
- The exponent of `power` and the degree of `root` are integers.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/validation-report.json) records 3,662 replayed rows of the Rust core.
These are 708 exact rows, 1,478 `f64` rows and 1,476 `f32` rows.
The largest float `worst` in the report is 1.299, in units of `eps * scale + tiny`.
It is not a relative error.

## Rust core

The package calls the Rust crate [`ricemath-units-glue`](https://crates.io/crates/ricemath-units-glue).

## Licence

`MIT OR Apache-2.0`
