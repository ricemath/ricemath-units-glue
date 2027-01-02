# pyrmathunitsglue

**Languages:** [Rust](https://github.com/ricemath/ricemath-units-glue/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-units-glue/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-units-glue/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-units-glue/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-units-glue/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-units-glue/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-units-glue/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-units-glue/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-units-glue/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-units-glue/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-units-glue/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-units-glue/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-units-glue/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-units-glue/blob/main/blood/README.md)

Numbers in engineering have units: metres, feet, pounds, pascals, degrees. A mistake with a unit can ruin a result. This library helps you to avoid that mistake.
It knows many units and how they relate to each other. You give it a number and two units, and it gives you the number in the second unit.
It also refuses a conversion that makes no sense, for example feet into kilograms.
Programmers use it in their own tools, for example in a calculator for roof frames or for air conditioning.
Example: you have a pressure of 30 psi (pounds of force on each square inch). The library tells you that this is about 206 843 pascals. It will not turn 30 psi into metres.

`pyrmathunitsglue` is the Python package of this library. You do not need to know Rust. The package works with `float` and `int` numbers and plain Python classes.

## Install

Run this command:

```sh
pip install pyrmathunitsglue
```

The package needs CPython 3.11 or later. There are wheels (ready-made packages) for these platforms:

- Linux x86_64 and aarch64
- macOS x86_64 and arm64
- Windows AMD64

A wheel has no runtime dependency. The package has type hints for editors and type checkers.

Then add this line to your program:

```python
import pyrmathunitsglue as glue
```

To build from source, read the [Python guide](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/python.md#install). That guide also holds the technical details. Read also the [install guide](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/python-notes.md).

### Platforms and packages

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows with CPython 3.11 or later | abi3 wheel | On PyPI |
| Any system with Rust, for example FreeBSD, riscv64 or ppc64le | Source package (`.tar.gz`) | Build from source |
| Free-threaded Python 3.14t | Wheel built without abi3 | Build from source |

Try it in a notebook: https://colab.research.google.com/github/ricemath/ricemath-units-glue/blob/main/notebooks/first_steps.ipynb

## Quick start

The first program converts a length and a temperature:

```python
import pyrmathunitsglue as glue

foot = glue.find_unit("ft")
metre = glue.find_unit("m")
print(f"3 ft in m: {glue.convert(3.0, foot, metre):.15g}")
print(f"32 degF in degC: {glue.convert_text(32.0, 'degF', 'degC'):.6g}")
print(f"force factor: {glue.parse_unit('kg*m/s^2').value:.15g}")
```

The example prints this output:

```text
3 ft in m: 0.9144
32 degF in degC: 0
force factor: 1
```

The second program asks for a conversion that makes no sense, and shows the error:

```python
import pyrmathunitsglue as glue

try:
    glue.convert_text(1.0, "m", "s")
except glue.DimensionMismatchError as error:
    print(f"error: {type(error).__name__}")
```

The example prints this output:

```text
error: DimensionMismatchError
```

## Functions

Each function has an `_f32` form, for example `convert_f32`. It has the same inputs and rounds the result to a 32-bit float (binary32). The function sections name it again.

Index:

- Combine units: [`product`](#product), [`quotient`](#quotient), [`power`](#power), [`root`](#root)
- Find and read units: [`find_unit`](#find_unit), [`find_prefix`](#find_prefix), [`parse_unit`](#parse_unit)
- Convert values: [`convert`](#convert), [`convert_exact`](#convert_exact), [`convert_text`](#convert_text), [`convert_table`](#convert_table)
- Inspect units: [`factor_value`](#factor_value), [`conversion`](#conversion), [`format_base`](#format_base), [`symbol_of`](#symbol_of)
- Check units of other ricemath libraries: [`arguments`](#arguments), [`find_argument`](#find_argument), [`check_argument`](#check_argument)

Not in this language: converter, convert_slice

A `Unit` is the result of many calls, and it is the input of many more. These are its fields:

<a id="the-unit-class"></a>

| Field | Type | Meaning |
|---|---|---|
| `exponents` | `tuple[int, ...]` | Seven exponents of the dimension, in the order kg, m, s, A, K, mol, cd. |
| `pi` | `int` | The power of pi in the factor. |
| `factor_num`, `factor_den` | `int` | The exact factor to the SI unit, as a fraction. |
| `offset_num`, `offset_den` | `int` | The exact zero point, as a fraction. It is 0 for most units. |
| `value` | `float` | The factor as a float. |

A `Unit` is a frozen class: you read its fields and you do not change them.

### `product`

- **In plain words:** Tells you the unit that you get when you multiply two units. Use it to build a new unit, for example force times length gives energy.
- **Call:** `glue.product(a: Unit, b: Unit) -> Unit`. The `_f32` form is `product_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Unit` | none | The first unit. | Not affine. |
| `b` | `Unit` | none | The second unit. | Not affine. |

- **Result:** A `Unit`. Its fields are listed in the [`Unit` table](#the-unit-class).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is an affine unit (`degC` or `degF`). Use a temperature difference unit, or do not combine a temperature scale.
  - `NoValueError` (also an `ArithmeticError`): a factor is too large. Use smaller units.
- **Example:**

```python
import pyrmathunitsglue as glue

m = glue.find_unit("m")
area = glue.product(m, m)
print(area.exponents, area.value)
```

The example prints this output:

```text
(0, 2, 0, 0, 0, 0, 0) 1.0
```

- **Method:** It adds the exponents of the dimensions and multiplies the factors, with exact fractions.

### `quotient`

- **In plain words:** Tells you the unit that you get when you divide one unit by another. Use it for rates, for example metres divided by seconds gives a speed.
- **Call:** `glue.quotient(a: Unit, b: Unit) -> Unit`. The `_f32` form is `quotient_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Unit` | none | The unit to divide. | Not affine. |
| `b` | `Unit` | none | The unit to divide by. | Not affine. |

- **Result:** A `Unit`. Its fields are listed in the [`Unit` table](#the-unit-class).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is an affine unit (`degC` or `degF`). Use a unit that is not affine.
  - `NoValueError` (also an `ArithmeticError`): a factor is too large. Use smaller units.
- **Example:**

```python
import pyrmathunitsglue as glue

speed = glue.quotient(glue.find_unit("m"), glue.find_unit("s"))
print(speed.exponents, speed.value)
```

The example prints this output:

```text
(0, 1, -1, 0, 0, 0, 0) 1.0
```

- **Method:** It subtracts the exponents of the dimensions and divides the factors, with exact fractions.

### `power`

- **In plain words:** Tells you the unit that you get when you multiply a unit by itself several times. Use it for area (length squared) or volume (length cubed).
- **Call:** `glue.power(u: Unit, k: int) -> Unit`. The `_f32` form is `power_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Unit` | none | The unit to raise. | Not affine. |
| `k` | `int` | none | The power. | Positive, zero or negative. The result must stay inside the limits of the exponents. |

- **Result:** A `Unit`. Its fields are listed in the [`Unit` table](#the-unit-class).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `u` is an affine unit. Use a unit that is not affine.
  - `NoValueError` (also an `ArithmeticError`): the result is too large. Use a smaller `k`.
- **Example:**

```python
import pyrmathunitsglue as glue

volume = glue.power(glue.find_unit("m"), 3)
print(volume.exponents, volume.value)
```

The example prints this output:

```text
(0, 3, 0, 0, 0, 0, 0) 1.0
```

- **Method:** It multiplies the exponents of the dimension by `k` and raises the factor to the power `k`, with exact fractions.

### `root`

- **In plain words:** Tells you the unit whose power is the unit that you give. Use it to go back from an area unit to a length unit.
- **Call:** `glue.root(u: Unit, n: int) -> Unit`. The `_f32` form is `root_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Unit` | none | The unit to take the root of. | Not affine. |
| `n` | `int` | none | The degree of the root. | 1 or more. |

- **Result:** A `Unit`. Its fields are listed in the [`Unit` table](#the-unit-class).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `u` is affine, `n` is less than 1, or the root is not exact. Give a unit whose exponents divide by `n`.
- **Example:**

```python
import pyrmathunitsglue as glue

length = glue.root(glue.power(glue.find_unit("m"), 2), 2)
print(length.exponents, length.value)
```

The example prints this output:

```text
(0, 1, 0, 0, 0, 0, 0) 1.0
```

- **Method:** It divides the exponents by `n` and takes the exact root of the factor.

### `find_unit`

- **In plain words:** Finds the unit for one symbol, for example `km` or `psi`. Use it when you have a name from the user and you need the unit.
- **Call:** `glue.find_unit(symbol: str) -> Unit`. The `_f32` form is `find_unit_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `symbol` | `str` | none | One unit symbol, with an SI prefix or without. | Capital letters count. |

- **Result:** A `Unit`. Its fields are listed in the [`Unit` table](#the-unit-class).
- **Errors:**
  - `UnknownUnitError` (also a `ValueError`): the symbol is empty or unknown. Correct the symbol.
  - `PrefixNotAllowedError` (also a `ValueError`): the unit takes no prefix, for example `kft`. Remove the prefix.
  - `NoValueError` (also an `ArithmeticError`): the factor of the prefixed unit is too large.
- **Example:**

```python
import pyrmathunitsglue as glue

km = glue.find_unit("km")
print(km.exponents, km.value)
```

The example prints this output:

```text
(0, 1, 0, 0, 0, 0, 0) 1000.0
```

- **Method:** It looks for the whole symbol in the unit table first, and then tries each prefix before a table symbol.

### `find_prefix`

- **In plain words:** Finds an SI prefix by its symbol, for example `k` or `m`. Use it when you need the power of ten and the name of the prefix.
- **Call:** `glue.find_prefix(symbol: str) -> Prefix`. The `_f32` form is `find_prefix_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `symbol` | `str` | none | The prefix symbol. | It must match the whole symbol. |

- **Result:** A `Prefix`. Fields: `symbol` (`str`, the symbol), `name` (`str`, the name) and `exponent` (`int`, the power of ten).
- **Errors:**
  - `UnknownUnitError` (also a `ValueError`): the symbol is empty or not in the prefix table. Correct the symbol.
- **Example:**

```python
import pyrmathunitsglue as glue

prefix = glue.find_prefix("k")
print(prefix.symbol, prefix.name, prefix.exponent)
```

The example prints this output:

```text
k kilo 3
```

- **Method:** It looks for the exact symbol in the prefix table.

### `parse_unit`

- **In plain words:** Reads a unit written as text, for example `kg*m/s^2` or `lbf/in^2`, and gives you the unit. Use it when a person types the unit.
- **Call:** `glue.parse_unit(text: str) -> Unit`. The `_f32` form is `parse_unit_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `text` | `str` | none | Unit text. | It can use `*`, `/`, `^` with a whole-number exponent up to 99, spaces, and up to 8 levels of brackets. |

- **Result:** A `Unit`. Its fields are listed in the [`Unit` table](#the-unit-class).
- **Errors:**
  - `UnitSyntaxError` (also a `ValueError`): the text breaks the rules of unit text. Correct the text.
  - `UnknownUnitError` (also a `ValueError`): a symbol is unknown. Correct the symbol.
  - `PrefixNotAllowedError` (also a `ValueError`): a prefix is not allowed. Remove the prefix.
  - `AffineInCompoundError` (also a `ValueError`): `degC` or `degF` is part of a longer formula. Use the scale alone.
  - `NoValueError` (also an `ArithmeticError`): the exact value is too large.
- **Example:**

```python
import pyrmathunitsglue as glue

force = glue.parse_unit("kg*m/s^2")
print(force.exponents, force.value)
```

The example prints this output:

```text
(1, 1, -2, 0, 0, 0, 0) 1.0
```

- **Method:** It reads the text from left to right, finds each symbol with `find_unit`, and combines the units as it goes.

### `convert`

- **In plain words:** Changes a number from one unit to another unit of the same kind. Use it for a single value, for example feet to metres or Fahrenheit to Celsius.
- **Call:** `glue.convert(value: float, from_: Unit, to: Unit) -> float`. The `_f32` form is `convert_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | `float` | the unit `from_` | The number to convert. | Finite. NaN and infinity are not allowed. |
| `from_` | `Unit` | none | The unit of `value`. | Same dimension as `to`. |
| `to` | `Unit` | none | The unit of the result. | Same dimension as `from_`. |

- **Result:** A `float`: the value in the unit `to`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `value` is not finite. Give a finite number.
  - `DimensionMismatchError` (also a `ValueError`): `from_` and `to` measure different things. Use units of the same dimension.
  - `NoValueError` (also an `ArithmeticError`): the factor or the result is too large or too small for a `float`.
- **Example:**

```python
import pyrmathunitsglue as glue

foot = glue.find_unit("ft")
metre = glue.find_unit("m")
print(glue.convert(3.0, foot, metre))
```

The example prints this output:

```text
0.9144000000000001
```

- **Method:** It subtracts the zero point and multiplies by the conversion factor, which the library first computes exactly.

### `convert_exact`

- **In plain words:** Changes a number from one unit to another with no rounding error. Use it when you need the exact fraction as the answer.
- **Call:** `glue.convert_exact(value: Rational, from_: Unit, to: Unit) -> Rational`. The `_f32` form is `convert_exact_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | `Rational` | the unit `from_` | The number to convert, as a fraction. | `num` and `den` are integers that fit i128. |
| `from_` | `Unit` | none | The unit of `value`. | Same dimension as `to`. |
| `to` | `Unit` | none | The unit of the result. | Same dimension as `from_`. |

- **Result:** A `Rational`: the value in the unit `to`. Fields: `num` (`int`, the numerator) and `den` (`int`, the denominator).
- **Errors:**
  - `DimensionMismatchError` (also a `ValueError`): the dimensions differ. Use units of the same dimension.
  - `NoValueError` (also an `ArithmeticError`): a step needs a number that is too large, or the conversion includes pi (for example degrees to radians). Use `convert` for these.
- **Example:**

```python
import pyrmathunitsglue as glue

foot = glue.find_unit("ft")
metre = glue.find_unit("m")
print(glue.convert_exact(glue.Rational(3, 1), foot, metre))
```

The example prints this output:

```text
Rational(num=1143, den=1250)
```

- **Method:** It subtracts the zero point and multiplies by the exact conversion factor.

### `convert_table`

- **In plain words:** Changes a table of values, each with its own unit text, to one target unit in one call. A bad row does not stop the table. It takes plain numbers; a caller with measured inputs uses `convert_text` with a `Measured`, one call for each value.
- **Call:** `glue.convert_table(*, values: Sequence[float], from_units: Sequence[str], to_unit: str) -> TableResult`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `Sequence[float]` | the unit of its row text | The values. | Each finite, or its row fails. |
| `from_units` | `Sequence[str]` | none | One unit text for each value. | Same length as `values`. |
| `to_unit` | `str` | none | Unit text of the results. | As for `parse_unit`. |

- **Result:** A frozen `TableResult`: `values` (a tuple of `float`; a bad row has `nan`), `errors` (a tuple: `None`, or the exception object of the row, not raised), `converted`, `failed` and `first_failed` (`None` when no row failed).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `from_units` has another length than `values`; the error names `from_units`.
  - `UnitSyntaxError`, `UnknownUnitError`, `PrefixNotAllowedError` or `AffineInCompoundError`: `to_unit` is not a valid unit.
- **Example:**

```python
import pyrmathunitsglue as glue

result = glue.convert_table(values=[12.0, 3.0, 250.0], from_units=["in", "ft", "cm"], to_unit="m")
print(result.values)
print(result.converted, result.failed, result.first_failed)
```

The example prints this output:

```text
(0.30479999999999996, 0.9144000000000001, 2.5)
3 0 None
```

### `convert_text`

- **In plain words:** Changes a number from one unit text to another. Use it when both units come as text from a person, for example `"m"` and `"km"`.
- **Call:** `glue.convert_text(value: float, from_: str, to: str) -> float`. The `_f32` form is `convert_text_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `value` | `float` | the unit `from_` | The number to convert. | Finite. |
| `from_` | `str` | none | Unit text of `value`. | As for `parse_unit`. |
| `to` | `str` | none | Unit text of the result. | As for `parse_unit`. |

- **Result:** A `float`: the value in the unit `to`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `value` is not finite.
  - `UnitSyntaxError`, `UnknownUnitError`, `PrefixNotAllowedError` or `AffineInCompoundError` (each also a `ValueError`): a text is not a valid unit. Correct the text.
  - `DimensionMismatchError` (also a `ValueError`): the units measure different things.
  - `NoValueError` (also an `ArithmeticError`): the factor or the result is too large or too small.
- **Example:**

```python
import pyrmathunitsglue as glue

print(glue.convert_text(32.0, "degF", "degC"))
print(glue.convert_text(1500.0, "m", "km"))
```

The example prints this output:

```text
0.0
1.5
```

- **Method:** It reads both texts with `parse_unit` and then calls `convert`.

### `factor_value`

- **In plain words:** Gives you the number that you multiply by to change a unit to its SI unit. Use it when you want to show the scale of a unit, for example 0.0254 for the inch.
- **Call:** `glue.factor_value(u: Unit) -> float`. The `_f32` form is `factor_value_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Unit` | none | The unit. | None. |

- **Result:** A `float`: the number that you multiply by to change `u` to its SI unit.
- **Errors:**
  - `NoValueError` (also an `ArithmeticError`): the factor is outside the range of the number type. For `factor_value_f32`, a factor below about 1.18e-38 is also too small.
- **Example:**

```python
import pyrmathunitsglue as glue

print(glue.factor_value(glue.find_unit("in")))
```

The example prints this output:

```text
0.0254
```

- **Method:** It rounds the exact fraction once to the number type.

### `conversion`

- **In plain words:** Tells you the exact rule to change one unit to another. Use it when you want to see the factor and the zero point, and not change a value yet.
- **Call:** `glue.conversion(from_: Unit, to: Unit) -> Conversion`. The `_f32` form is `conversion_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `from_` | `Unit` | none | The unit to change from. | Same dimension as `to`. Affine units are allowed. |
| `to` | `Unit` | none | The unit to change to. | Same dimension as `from_`. Affine units are allowed. |

- **Result:** A `Conversion`. Fields: `ratio` (`Rational`, the factor), `pi` (`int`, the power of pi) and `zero` (`Rational`, the zero point).
- **Errors:**
  - `DimensionMismatchError` (also a `ValueError`): the dimensions differ. Use units of the same dimension.
  - `NoValueError` (also an `ArithmeticError`): a part is too large, or the powers of pi differ and one unit is affine.
- **Example:**

```python
import pyrmathunitsglue as glue

rule = glue.conversion(glue.find_unit("ft"), glue.find_unit("m"))
print(rule)
```

The example prints this output:

```text
Conversion(ratio=Rational(num=381, den=1250), pi=0, zero=Rational(num=0, den=1))
```

- **Method:** It divides the factors of the two units and finds the zero point with exact fractions.

### `format_base`

- **In plain words:** Writes a dimension as text in SI base units, for example `kg*m^-1*s^-2` for pressure. Use it to show a person what a unit is made of.
- **Call:** `glue.format_base(d: Sequence[int] | Buffer, buf: Buffer) -> str`. The `_f32` form is `format_base_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `Sequence[int]` | none | Seven exponents, in the order kg, m, s, A, K, mol, cd. | Seven integers. |
| `buf` | `bytearray` | none | A buffer that you own. The function writes the text into it. | Long enough for the text. |

- **Result:** A `str`: the text. A dimension with no exponents gives `1`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `buf` is too short. Give a longer `bytearray`.
- **Example:**

```python
import pyrmathunitsglue as glue

buf = bytearray(32)
print(glue.format_base((1, -1, -2, 0, 0, 0, 0), buf))
```

The example prints this output:

```text
kg*m^-1*s^-2
```

- **Method:** It writes the SI base symbols that have an exponent, joined by `*`, with `^` and the exponent when it is not 1.

### `symbol_of`

- **In plain words:** Gives you the symbol of a unit from the table. Use it to find the name that you show for a unit that you computed.
- **Call:** `glue.symbol_of(u: Unit) -> str`. The `_f32` form is `symbol_of_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `Unit` | none | The unit. | None. |

- **Result:** A `str`: the symbol, for example `L` for the litre.
- **Errors:**
  - `UnknownUnitError` (also a `ValueError`): no unit in the table is equal to `u`. Show the unit in another way, for example with `format_base`.
- **Example:**

```python
import pyrmathunitsglue as glue

print(glue.symbol_of(glue.parse_unit("kg*m^2/s^2")))
```

The example prints this output:

```text
J
```

- **Method:** It returns the first table row that equals the unit in dimension, factor, power of pi and offset.

### `arguments`

- **In plain words:** Lists the arguments of one function of another ricemath library, with the unit that its spec states for each. Use it to know which units that function expects.
- **Call:** `glue.arguments(krate: str, function: str, variant: str) -> tuple[Argument, ...]`. The `_f32` form is `arguments_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `krate` | `str` | none | The package name of the other library. | Capital letters and spaces count. |
| `function` | `str` | none | The function name. | Same. |
| `variant` | `str` | none | The variant, for example `si` or `ip`. | Same. |

- **Result:** A `tuple` of `Argument`. Fields of `Argument`: `krate`, `function`, `variant`, `name`, `stated` and `expression` (all `str`), `role` (`int`, 0 for an input) and `unit` (`Unit`, the stated unit).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): the package, the function or the variant is not in the table. The `name` attribute tells which one. Correct that text.
- **Example:**

```python
import pyrmathunitsglue as glue

for argument in glue.arguments("ricemath-psychro", "calc_from_rel_hum", "si"):
    print(argument.name, argument.stated)
```

The example prints this output:

```text
t_dry_bulb degC
rel_hum 1
pressure Pa
hum_ratio kg/kg
t_wet_bulb degC
t_dew_point degC
vap_pres Pa
moist_air_enthalpy J/kg
moist_air_volume m3/kg
degree_of_saturation 1
```

- **Method:** It looks for the package, the function and the variant in the table, in this order.

### `find_argument`

- **In plain words:** Finds one argument of a function of another ricemath library by its name. Use it when you need the unit of one input.
- **Call:** `glue.find_argument(krate: str, function: str, variant: str, name: str) -> Argument`. The `_f32` form is `find_argument_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `krate`, `function`, `variant` | `str` | none | As for `arguments`. | As for `arguments`. |
| `name` | `str` | none | The argument name. | Must exist in that function. |

- **Result:** An `Argument`, with its stated unit. Its fields are listed under `arguments`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): the package, the function, the variant or the argument name is not in the table. The `name` attribute tells which one.
- **Example:**

```python
import pyrmathunitsglue as glue

argument = glue.find_argument("ricemath-psychro", "calc_from_rel_hum", "si", "pressure")
print(argument.stated, argument.unit.value)
```

The example prints this output:

```text
Pa 1.0
```

- **Method:** It calls `arguments` and takes the first argument with that name.

### `check_argument`

- **In plain words:** Tells you if the unit of your value fits an argument, and how to convert it. Use it before you pass a value to a function of another library.
- **Call:** `glue.check_argument(argument: Argument, unit: Unit) -> Conversion`. The `_f32` form is `check_argument_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `argument` | `Argument` | none | One argument from `arguments` or `find_argument`. | None. |
| `unit` | `Unit` | none | The unit of your value. | Same dimension as the stated unit. Affine units are allowed. |

- **Result:** A `Conversion`: the exact rule to change your unit to the stated unit. Its fields are listed under `conversion`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): the argument or your unit is an affine unit (`degC` or `degF`), for example the argument `t_dry_bulb`. Use an argument or a unit that is not affine.
  - `DimensionMismatchError` (also a `ValueError`): your unit has another dimension than the stated unit. Use a unit of the right dimension.
  - `NoValueError` (also an `ArithmeticError`): a part of the rule is too large.
- **Example:**

```python
import pyrmathunitsglue as glue

argument = glue.find_argument("ricemath-psychro", "calc_from_rel_hum", "si", "pressure")
print(glue.check_argument(argument, glue.find_unit("psi")))
```

The example prints this output:

```text
Conversion(ratio=Rational(num=8896443230521, den=1290320000), pi=0, zero=Rational(num=0, den=1))
```

- **Method:** It calls `conversion` from your unit to the unit of the argument.

## Bulk calls

`call_batch(function, inputs, outputs, status)` converts a whole column with one call. It takes buffers such as `array.array` and works without NumPy. `call_array(name, inputs)` takes lists, NumPy arrays or pandas columns; it needs the extra `pip install 'pyrmathunitsglue[numpy]'` and raises an `ImportError` that names the extra when NumPy is missing. A bad row has NaN and a status that is not 0. An input of length 1 is used for every row. A bulk call has no formula of its own: each row uses the plain function, and its sources are in [the function list](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/functions.md). Both take the keywords `summary=True`, `limits=[...]`, `histogram=(low, high, bins)`, `groups=...`, `values=False`, `first_row` and `stats=`: the library gives statistics in the same pass, one `ColumnStatistics` object (with `merge`) for each result column, and `call_array` then returns `(results, status, stats)`. The statistics describe the results of the formula, not the uncertainty of the inputs; a failed row is counted and left out; a percentile from a histogram is a range between two bin edges. With no such keyword the return value is the same as before. See [the bulk guide](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/guide/bulk-data.md).

## Errors

`UnitsGlueError` is the base class of all calculation errors. Catch it to catch every error of the package. Catch a subclass to treat one cause alone.

| Exception | Also a | Cause |
|---|---|---|
| `InvalidInputError` | `ValueError` | An input is not valid, for example NaN, infinity or an inexact root. |
| `UnitSyntaxError` | `ValueError` | The unit text does not obey the grammar or its limits. |
| `UnknownUnitError` | `ValueError` | No unit or prefix matches the symbol. |
| `PrefixNotAllowedError` | `ValueError` | The unit does not accept the prefix, for example `mkg` or `kft`. |
| `AffineInCompoundError` | `ValueError` | Absolute `degC` or `degF` is part of a compound unit. |
| `DimensionMismatchError` | `ValueError` | The dimensions are not compatible. |
| `NoValueError` | `ArithmeticError` | The result cannot be represented, or `convert_exact` needs pi. |
| `NullPointerError` | `ValueError` | A required pointer is null. It is a fault of the package. |
| `PanicError` | `ValueError` | The package caught a panic in the compiled code. |
| `UnknownErrorError` | `ValueError` | The core gave an error that the package does not know. |
| `LibraryNotFoundError` | `OSError` | The compiled library did not load. |

An error has these attributes:

- `status`: the full status code (`int`).
- `kind` and `kind_name`: the kind of error, as an `ErrorKind` and as text.
- `name`: the name of the input that caused the error. It can be empty.
- `reason`: a short text. It can be empty.
- `position`: the zero-based position of that input, or `None`.

This program catches an error and reads these attributes:

```python
import pyrmathunitsglue as glue

try:
    glue.convert(float("nan"), glue.find_unit("m"), glue.find_unit("ft"))
except glue.InvalidInputError as error:
    print(type(error).__name__, error.kind_name, error.name, error.reason, error.position)
except glue.UnitsGlueError as error:
    print("other error:", error)
```

The example prints this output:

```text
InvalidInputError invalid_input value must be finite 0
```

## Number types

`convert` and `convert_text` look at the type of the value. The name stays the same.

- A `float` gives the plain form. The bits are the same as before.
- An `int` or a `fractions.Fraction` gives the integer or ratio form. The library checks the number and rounds the result to a `float`. An `int` that a `float` cannot hold, such as 2^53 + 1, is an error. A number that does not fit in 64 bits is an `OverflowError`.
- A `numpy.float32` gives the `f32` form, and the result is a `numpy.float32`. The package does not import numpy: it only looks for it when you have imported it.
- A `bool` is refused with a `TypeError`.

```python
from fractions import Fraction

import numpy
import pyrmathunitsglue as glue

m, km = glue.parse_unit("m"), glue.parse_unit("km")
print(glue.convert(1500.0, m, km))
print(glue.convert(1500, m, km))
print(glue.convert(Fraction(3, 2), m, km))
print(glue.convert(numpy.float32(1500.0), m, km))
```

```text
1.5
1.5
0.0015
1.5000001
```

An integer that a `float` cannot hold is an error:

```python
import pyrmathunitsglue as glue

try:
    glue.convert(2**53 + 1, glue.parse_unit("m"), glue.parse_unit("km"))
except glue.UnitsGlueError as error:
    print(type(error).__name__)
```

```text
InvalidInputError
```

Functions with no such form:

- `converter`: it has no real-number form other than the `_f32` form of `convert`.
- `convert_table`: it takes a list of `float` values and has the `_f32` form only in the table of the C library. The ratio and integer forms need a list that the library would have to allocate, so it has none.
- `convert_slice`: it writes into an output slice that the caller owns. Python has `convert_table` for lists, so it has no form of its own.
- `call_batch` and `call_batch_stats`: their columns are nested lists of `float`, and the library has no ratio or integer form for them.
- `convert_exact` already takes and returns a `Rational`.
- An `_f32` function rounds to binary32 and returns that value as a `float`.
- The exponent of `power` and the degree of `root` are integers.
- `Rational` has the fields `num` and `den`. `Conversion` has `ratio`, `pi` and `zero`. See the sections of `convert_exact` and `conversion`.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/validation-report.json) records 3,662 checks. Each check compares a result of the Rust core with a value that was computed in a separate way. The checks are 708 exact results, 1,478 `float` results and 1,476 `_f32` results. The Python package gives the same bits as the core.

The largest difference in the report is 1.299, in units of `eps * scale + tiny`. `eps` is the size of one rounding step of the number type. It is not a relative error.

## Release notes

Newest first. Read the [full list of changes](https://github.com/ricemath/ricemath-units-glue/blob/main/CHANGELOG.md).

- **0.1.2 (2026-12-14):** New pages. Each function has a section in plain words with its inputs, its result, its errors and an example. No change to the functions or their results.
- **0.1.1 (2026-12-11):** First release of `pyrmathunitsglue` on PyPI. It has the 17 functions of this page, each with an `_f32` form.
- **0.1.0 (2026-12-08):** Release of the Rust crate only. There was no Python package.

## Help

Do you have a question, or did you find a fault? Open an [issue](https://github.com/ricemath/ricemath-units-glue/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->