# First steps with pyrmathunitsglue

This notebook shows the Python package in a few short steps. You do not need to know Rust.

The package checks units for you. It converts a value from one unit to another. It refuses a conversion that makes no sense.

Install the package first. The line starts with a percent sign, so it runs only in a notebook.

```python
%pip install -q pyrmathunitsglue==0.1.2
import pyrmathunitsglue as glue
print("package loaded")
```

## Find a unit

Ask for a unit by its symbol. The symbol `ft` is a foot, and `m` is a metre.

```python
foot = glue.find_unit("ft")
metre = glue.find_unit("m")
print(glue.factor_value(foot))
```

## Task 1: convert a length

One foot is 0.3048 metres exactly. Three feet is 0.9144 metres.

```python
print(glue.convert(3.0, foot, metre))
```

Two miles is 3.218688 kilometres. The function `convert_text` takes the symbols as text.

```python
print(glue.convert_text(2.0, "mi", "km"))
```

## Task 2: convert a pressure

One pound-force on each square inch is called psi. Thirty psi is about 206 843 pascals.

```python
print(glue.convert_text(30.0, "psi", "Pa"))
```

## Task 3: convert temperatures

Absolute temperatures use a zero point. Water freezes at 32 degF, which is 0 degC. Water boils at 212 degF, which is 100 degC.

```python
print(glue.convert_text(32.0, "degF", "degC"))
print(glue.convert_text(100.0, "degC", "degF"))
```

A temperature difference has its own unit. One degree Celsius of difference is one kelvin.

```python
print(glue.convert_text(1.0, "delta_degC", "K"))
```

## Task 4: check the unit of a function argument

The package knows the units of some functions of other ricemath libraries. The argument `t_dry_bulb` of `calc_from_rel_hum` in the SI variant takes degC.

```python
argument = glue.find_argument("ricemath-psychro", "calc_from_rel_hum", "si", "t_dry_bulb")
print(argument.stated)
```

The check tells you that a caller with units of degC is correct, and it refuses a caller with metres.

```python
print(glue.check_argument(argument, glue.find_unit("degC")).ratio)
```

## One error and how to read it

A conversion from metres to seconds has no meaning. The package raises an error that you can catch.

```python
try:
    glue.convert_text(1.0, "m", "s")
except glue.DimensionMismatchError as error:
    print("error:", type(error).__name__)
```

The error name tells you what went wrong. `DimensionMismatchError` means that the two units measure different things.

## A table made with a loop

This loop makes a small table of conversions from miles to kilometres.

```python
for miles in [1.0, 5.0, 10.0]:
    print(miles, glue.convert_text(miles, "mi", "km"))
```

## Exercise

Convert 3 yd to m. One yard is 0.9144 metres exactly. The answer is in the next cell.

```python
print(glue.convert_text(3.0, "yd", "m"))
```

Answer: the result is 2.7432 metres. Do the same with `glue.convert` and two units from `find_unit`, and compare the two results.

## Read more

The function page of `convert` is in the [Python README](https://github.com/ricemath/ricemath-units-glue/blob/main/python/README.md#convert). The source of the function is in [the Python package](https://github.com/ricemath/ricemath-units-glue/blob/main/python/pyrmathunitsglue/__init__.py).

The guides are [convert SI and US customary units](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/guide/convert-si-and-us-customary-units.md), [convert temperature scales and differences](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/guide/convert-temperature-scales-and-differences.md) and [check function argument units](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/guide/check-function-argument-units.md).
