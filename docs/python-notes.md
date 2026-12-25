# pyrmathunitsglue: notes for Python users

## Number types

A function without a suffix takes Python floats and Python ints and returns a `float`.
The `_f32` form of each function rounds to binary32 and returns that value as a `float`.
`convert_exact` takes and returns a `Rational`.
Its `num` and `den` are Python ints that fit i128.
The exponent of `power` and the degree of `root` are Python ints that fit a 32-bit integer.

```python
import pyrmathunitsglue as glue

metre = glue.find_unit("m")
print(glue.convert(1, metre, metre))
print(glue.convert_f32(0.1, metre, metre))
print(glue.convert_exact(glue.Rational(1, 2), glue.find_unit("ft"), metre))
```

The program prints `1.0`, `0.10000000149011612` and `Rational(num=381, den=2500)`.

## Records are frozen

`Unit`, `Rational`, `Conversion`, `Prefix` and `Argument` are frozen dataclasses.
A function returns a new record each time.
You cannot change a field of a record.

```python
import dataclasses

import pyrmathunitsglue as glue

ratio = glue.Rational(1, 2)
try:
    ratio.num = 3
except dataclasses.FrozenInstanceError:
    print("frozen")
```

## Sequences and buffers

`format_base` takes seven dimension exponents and a writable buffer.
The exponents can be a list, a tuple, an `array.array` of `i` items or a `memoryview`.
Fewer than seven exponents are filled with zeros.
More than seven exponents raise `IndexError`.
The buffer can be a `bytearray`, a `memoryview` or an `array.array`.
The function writes the text into the buffer and returns the text.
A read-only buffer raises `TypeError`.
A buffer that is too short raises `InvalidInputError`.

```python
import array

import pyrmathunitsglue as glue

buf = bytearray(32)
print(glue.format_base([1, 2, -2, 0, 0, 0, 0], buf))
print(glue.format_base(array.array("i", [1, 0, 0, 0, 0, 0, 0]), memoryview(bytearray(32))))
```

`arguments` returns a tuple of `Argument` records.
The package code does not import NumPy.

## NaN and infinity

A NaN or an infinity as a value is an input error.
The function raises `InvalidInputError`.
The error `name` is `value` and its `position` is 0.

```python
import math

import pyrmathunitsglue as glue

foot = glue.find_unit("ft")
metre = glue.find_unit("m")
for bad in (math.nan, math.inf):
    try:
        glue.convert(bad, foot, metre)
    except glue.InvalidInputError as error:
        print(error.name, error.position)
```

## Exception classes

Every error of the Rust core is a subclass of `UnitsGlueError`.
Each subclass is a C error kind.
The Rust core gives the kinds 1 to 7.
The kinds 8 and 9 come from the C layer.
Kind 10 is for a core error that the package does not know.

| Class | Kind | Rust error | Also a |
|---|---|---|---|
| `InvalidInputError` | 1 | `InvalidInput` | `ValueError` |
| `UnitSyntaxError` | 2 | `Syntax` | `ValueError` |
| `UnknownUnitError` | 3 | `UnknownUnit` | `ValueError` |
| `PrefixNotAllowedError` | 4 | `PrefixNotAllowed` | `ValueError` |
| `AffineInCompoundError` | 5 | `AffineInCompound` | `ValueError` |
| `DimensionMismatchError` | 6 | `DimensionMismatch` | `ValueError` |
| `NoValueError` | 7 | `NoValue` | `ArithmeticError` |
| `NullPointerError` | 8 | none | `ValueError` |
| `PanicError` | 9 | none | `ValueError` |
| `UnknownErrorError` | 10 | none | `ValueError` |

`LibraryNotFoundError` is an `OSError`.
It does not come from a C status.
The field `status` is the C status code.
The low byte of `status` is the kind.
When one argument is at fault, `status` is `kind + 256 * (k + 1)`, with `k` the zero-based C argument.
The field `position` is `k`, or `None`.
The field `index` is the byte offset in the unit text, when the error has one.

```python
import pyrmathunitsglue as glue

try:
    glue.convert_text(1.0, "m", "s")
except glue.DimensionMismatchError as error:
    print(error.status, error.kind_name, error.position)
try:
    glue.parse_unit("kft")
except glue.UnitsGlueError as error:
    print(type(error).__name__, error.status, error.index)
```

The program prints `6 dimension_mismatch None` and `PrefixNotAllowedError 4 0`.
Python itself raises `TypeError` for a value that is not a number.
It raises `OverflowError` for an int that does not fit the C type.

## Arguments and defaults

Each argument can be passed by position or by name.
The names are in the stub file `_native_pyo3.pyi`.
No argument has a default value.
Python writes `from_` for the argument that is `from` in Rust and C.

```python
import pyrmathunitsglue as glue

foot = glue.find_unit("ft")
metre = glue.find_unit("m")
print(glue.convert(value=1.0, from_=foot, to=metre))
```

## Temperature scales

A temperature scale with an offset, such as `degC` or `degF`, works in `convert` and `convert_text`.
It does not work in a compound unit.
`product`, `quotient`, `power` and `root` raise `InvalidInputError` for it.
`parse_unit` raises `AffineInCompoundError` for a compound unit that holds it.

```python
import pyrmathunitsglue as glue

print(glue.convert_text(100.0, "degC", "degF"))
try:
    glue.product(glue.find_unit("degC"), glue.find_unit("m"))
except glue.InvalidInputError as error:
    print(error.name)
```

## Threads and the GIL

The compiled module reads the Python inputs first.
Then it does the calculation with the GIL released.
In the ctypes layer, ctypes releases the GIL during each C call.
The C library has no shared state.
Two threads can call a function at the same time.
Give each thread its own buffer for `format_base`.
`python/tests/test_threads.py` compares calls from eight threads with serial calls.

## Which backend is in use

The compiled module `pyrmathunitsglue._native_pyo3` is the first choice.
The ctypes layer over the C library is the fallback.
The module name of an error class shows which one is in use.

```python
import pyrmathunitsglue as glue

print(glue.UnitsGlueError.__module__)
```

The program prints `pyrmathunitsglue._native_pyo3` for the compiled module.
It prints `pyrmathunitsglue._errors` for the ctypes layer.

## Differences from the Rust API

- A Rust function is generic over the float type.
  The Python package has one name for f64 and one name with the `_f32` ending for f32.
- A Rust function returns `Result`.
  A Python function returns the value or raises an exception.
- Rust has `converter`, `convert_slice` and `Converter`.
  The Python package has no such names.
- `find_prefix` returns a `Prefix` record.
  Rust returns a reference to a static `Prefix`.
- `format_base` writes into the buffer that you pass and returns the text as a `str`.
  Rust writes into a `&mut [u8]` and returns a `&str`.
- `arguments` returns a tuple of `Argument` records.
  Each `Argument` holds a `Unit` in the field `unit`.
- The `value` field of a `Unit` is a `float`.
  It is the float form of the factor, in f64 or in f32.

<!-- build-notes -->
## How the source package and free-threaded wheels are built

The workflow `wheels.yml` builds the source package with `maturin sdist`, and it holds only Rust and Python sources.
The module file keeps the C functions, so the ctypes layer loads them from that file when no C library is installed.
The free-threaded wheel uses the feature `free-threaded` without `abi3` and marks the module as safe to run without the GIL; the artifacts have names that start with `extra-`.
