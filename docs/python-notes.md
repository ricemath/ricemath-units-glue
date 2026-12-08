# pyrmathunitsglue: notes for Python users

## Number types

A value to convert is a `float` or an `int`, and the result is a `float`.
The exponent of `power` and the degree of `root` are integers.

```python
import pyrmathunitsglue as glue

foot = glue.find_unit("ft")
metre = glue.find_unit("m")
print(glue.convert(3, foot, metre))
```

## The f32 forms

Each function has a second form with the suffix `_f32`, for example `convert_f32`.
An `_f32` function uses binary32 and returns a Python `float` that holds the binary32 value.
Use records from the same form when you connect calls.

```python
import pyrmathunitsglue as glue

print(glue.convert_text(0.1, "m", "m"))
print(glue.convert_text_f32(0.1, "m", "m"))
```

## Exact values

`convert_exact` takes and returns the record `Rational`, with the integers `num` and `den`.
The two integers must fit a signed 128-bit integer.
A `fractions.Fraction` has other field names, so make a `Rational` from it.

```python
from fractions import Fraction

import pyrmathunitsglue as glue

foot = glue.find_unit("ft")
metre = glue.find_unit("m")
value = Fraction(3, 2)
print(glue.convert_exact(glue.Rational(value.numerator, value.denominator), foot, metre))
```

## One value for each call

A conversion function takes one value, not a list or an array.
Use a loop or a list comprehension for more values.

```python
import pyrmathunitsglue as glue

print([glue.convert_text(v, "ft", "m") for v in (1.0, 2.0, 3.0)])
```

## Sequences and buffers

`format_base` takes the dimension exponents as a sequence, such as a tuple.
It writes the text into a writable buffer, such as a `bytearray`, and also returns a `str`.
A buffer that is too small raises `InvalidInputError`.

```python
import pyrmathunitsglue as glue

buffer = bytearray(64)
text = glue.format_base((1, 1, -2, 0, 0, 0, 0), buffer)
print(text, buffer[: len(text.encode())])
```

## NaN and infinity

A conversion of NaN or infinity raises `InvalidInputError`.

```python
import math

import pyrmathunitsglue as glue

for value in (math.nan, math.inf):
    try:
        glue.convert_text(value, "ft", "m")
    except glue.InvalidInputError as error:
        print(error)
```

## Errors

`UnitsGlueError` is the base class of the calculation errors.
Each class matches one C status kind.

| Exception | Rust `Error` variant | C status kind |
|---|---|---|
| `InvalidInputError` | `InvalidInput` | 1 |
| `UnitSyntaxError` | `Syntax` | 2 |
| `UnknownUnitError` | `UnknownUnit` | 3 |
| `PrefixNotAllowedError` | `PrefixNotAllowed` | 4 |
| `AffineInCompoundError` | `AffineInCompound` | 5 |
| `DimensionMismatchError` | `DimensionMismatch` | 6 |
| `NoValueError` | `NoValue` | 7 |
| `NullPointerError` | none | 8 |
| `PanicError` | none | 9 |
| `UnknownErrorError` | a variant that the package does not know | 10 |

`NoValueError` is also an `ArithmeticError`, and the other classes are also a `ValueError`.
Each error has `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
The kind is the low byte of `status`.
Some errors also have `index`, the byte offset in the unit text.

```python
import pyrmathunitsglue as glue

try:
    glue.parse_unit("m*?")
except glue.UnitsGlueError as error:
    print(type(error).__name__, error.status, error.kind_name, error.index)
```

## Keyword arguments

You can give each argument by position or by name.
No argument has a default value.
The source unit has the name `from_`, because `from` is a Python keyword.

```python
import pyrmathunitsglue as glue

print(glue.convert_text(value=1.0, from_="ft", to="m"))
```

## Records

`Unit`, `Rational`, `Conversion`, `Prefix` and `Argument` are frozen dataclasses.
You cannot change a field after you make a record.
A record constructor only stores the fields, and the operations check them.

## Threads and the GIL

The compiled module reads the Python arguments first, then releases the GIL for the calculation.
The ctypes layer also releases the GIL during each C call.
The library keeps no state between calls.
Give each thread its own buffer for `format_base`.

## The backend in use

The package uses the compiled pyo3 module when it can import it, as in a wheel.
If not, it uses the ctypes layer over the C library.
Both have the same public names, signatures and error classes.
This program shows the module in use:

```python
import pyrmathunitsglue as glue

print(glue._backend.__name__)
```

The name `pyrmathunitsglue._native_pyo3` is the compiled module.
The name `pyrmathunitsglue._native` is the ctypes layer.

## Differences from the Rust API

- The `_f32` suffix selects the number type. Rust uses a generic type for this.
- Errors are exceptions, not `Result` values.
- Units, conversions and fractions are plain records with integer fields.
- A `Unit` has the field `value`, the factor as a `float`.
- `Unit.exponents` is a tuple of seven integers, in the order kg, m, s, A, K, mol, cd.
- `arguments` returns a tuple of `Argument` records.
- `Argument.role` is an integer: 0 for an input and 1 for an output.
- The package has no `converter` and no `convert_slice`.

```python
import pyrmathunitsglue as glue

print(glue.find_unit("N").exponents)
```
