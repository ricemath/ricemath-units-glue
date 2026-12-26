# unitsglue, for R

<<<<<<< HEAD
**Languages:** [Rust](https://github.com/ricemath/ricemath-units-glue/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-units-glue/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-units-glue/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-units-glue/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-units-glue/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-units-glue/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-units-glue/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-units-glue/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#php) | [Swift](https://github.com/ricemath/ricemath-units-glue/blob/main/swift/README.md) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-units-glue/blob/main/cobol/README.md)
=======
**Languages:** [Rust](https://github.com/ricemath/ricemath-units-glue/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-units-glue/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-units-glue/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-units-glue/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-units-glue/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-units-glue/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-units-glue/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-units-glue/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-units-glue/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-units-glue/blob/main/php/README.md) | [Swift (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-units-glue/blob/main/cobol/README.md)
>>>>>>> origin/dev-001

Numbers in engineering have units: metres, feet, pounds, pascals, degrees. A mistake with a unit can ruin a result. This library helps you to avoid that mistake.
It knows many units and how they relate to each other. You give it a number and two units, and it gives you the number in the second unit.
It also refuses a conversion that makes no sense, for example feet into kilograms.
Example: you have a pressure of 30 psi. The library tells you that this is about 206 843 pascals. It will not turn 30 psi into metres.

Package `ricemathunitsglue` is the R version of this library. It calls the C library of the same name.

## Install

You need R 4.0 or newer, a C compiler, Rust with `cargo`, and the C library. Build the C library and install the package from a checkout of the repository:

```sh
git clone https://github.com/ricemath/ricemath-units-glue
cd ricemath-units-glue
cargo build --release -p ricemath-units-glue-capi
RICEMATH_CAPI_INCLUDE=$PWD/capi/include RICEMATH_CAPI_LIB=$PWD/target/release R CMD INSTALL r
```

## Quick start

```r
library(ricemathunitsglue)
pa <- convert_text(30, "psi", "Pa")
cat("30 psi =", format(pa, digits = 7), "Pa\n")
ft <- find_unit("ft")
m <- find_unit("m")
convert(c(0, 1, 3), ft, m)
```

It prints:

```text
30 psi = 206842.7 Pa
[1] 0.0000 0.3048 0.9144
```

## Bulk call

`call_batch(name, inputs)` runs `convert`, `convert_u` or `factor_value` on a whole column with one call of the C library. A failed row is `NA` and its code is in `status`.

## Errors

A function that fails stops with an R error. Catch it with `tryCatch`. The error has the classes `unitsglue_<kind>` and `unitsglue_error`, and the fields `kind`, `position` (the byte of a text fault, or `NA`) and `field` (the name of the bad input).

```r
e <- tryCatch(convert_text(1, "m", "kg"), unitsglue_error = function(e) e)
c(class(e)[1], e$kind)
```

It prints:

```text
[1] "unitsglue_dimension_mismatch" "dimension_mismatch"
```

The kinds are `invalid_input`, `syntax`, `unknown_unit`, `prefix_not_allowed`, `affine_in_compound`, `dimension_mismatch` and `no_value`.

A unit that you pass as a unit object (not as text) must be linear. The units degC and degF have a zero point and give `unitsglue_invalid_input`. Use `convert_text` for them: `convert_text(32, "degF", "degC")` gives `0`.

## Functions

### `product`

**In plain words:** Tells you the unit that you get when you multiply two units. Use it to build a new unit, for example force times length gives energy.

- **Call:** `product(a, b)`
- **Inputs:** two units `a` and `b` (linear units, no unit).
- **Result:** A unit.
- **Errors:** `unitsglue_invalid_input` for degC or degF, `unitsglue_no_value` when a part is too large.

```r
product(find_unit("m"), find_unit("s"))
```

It prints:

```text
<unit> exponents 0,1,1,0,0,0,0 factor 1
```

### `quotient`

**In plain words:** Tells you the unit that you get when you divide one unit by another. Use it for rates, for example metres divided by seconds gives a speed.

- **Call:** `quotient(a, b)`
- **Inputs:** two units `a` and `b` (linear units, no unit).
- **Result:** A unit.
- **Errors:** `unitsglue_invalid_input` for degC or degF, `unitsglue_no_value` when a part is too large.

```r
exponents(quotient(find_unit("m"), find_unit("s")))
```

It prints:

```text
[1]  0  1 -1  0  0  0  0
```

### `power`

**In plain words:** Tells you the unit that you get when you multiply a unit by itself several times. Use it for area (length squared) or volume (length cubed).

- **Call:** `power(u, k)`
- **Inputs:** a unit `u` (linear) and a whole number `k` (no unit).
- **Result:** A unit.
- **Errors:** `unitsglue_invalid_input` for degC or degF or a `k` that is not a whole number, `unitsglue_no_value` when a part is too large.

```r
exponents(power(find_unit("m"), 2L))
```

It prints:

```text
[1] 0 2 0 0 0 0 0
```

### `root`

**In plain words:** Tells you the unit whose power is the unit that you give. Use it to go back from an area unit to a length unit.

- **Call:** `root(u, n)`
- **Inputs:** a unit `u` (linear) and a whole number `n`, at least 1 (no unit).
- **Result:** A unit.
- **Errors:** `unitsglue_invalid_input` for degC or degF, or when the root is not exact.

```r
exponents(root(power(find_unit("m"), 2L), 2L))
```

It prints:

```text
[1] 0 1 0 0 0 0 0
```

### `find_unit`

**In plain words:** Finds the unit for one symbol, for example `km` or `psi`. Use it when you have a name from the user and you need the unit.

- **Call:** `find_unit(symbol)`
- **Inputs:** one text, for example `"ft"` (no unit).
- **Result:** A unit.
- **Errors:** `unitsglue_unknown_unit` when no unit has this symbol.

```r
find_unit("ft")
```

It prints:

```text
<unit> exponents 0,1,0,0,0,0,0 factor 0.3048
```

### `find_prefix`

**In plain words:** Finds an SI prefix by its symbol, for example `k` or `m`. Use it when you need the power of ten and the name of the prefix.

- **Call:** `find_prefix(symbol)`
- **Inputs:** one text, for example `"k"` (no unit).
- **Result:** A list with `symbol`, `name` and `exponent` (the power of ten).
- **Errors:** `unitsglue_unknown_unit` when no prefix has this symbol.

```r
find_prefix("k")$name
```

It prints:

```text
[1] "kilo"
```

### `parse_unit`

**In plain words:** Reads a unit written as text, for example `kg*m/s^2` or `lbf/in^2`, and gives you the unit. Use it when a person types the unit.

- **Call:** `parse_unit(text)`
- **Inputs:** one text, for example `"kg*m/s^2"` (no unit).
- **Result:** A unit.
- **Errors:** `unitsglue_syntax` with the byte position of the fault, `unitsglue_unknown_unit`, `unitsglue_prefix_not_allowed`, `unitsglue_affine_in_compound`.

```r
parse_unit("kg*m/s^2")
```

It prints:

```text
<unit> exponents 1,1,-2,0,0,0,0 factor 1
```

### `convert`

**In plain words:** Changes a number from one unit to another unit of the same kind. Use it for a single value, for example feet to metres or Fahrenheit to Celsius.

- **Call:** `convert(value, from, to)`
- **Inputs:** a numeric vector `value` in the unit `from`; two units `from` and `to`.
- **Result:** A numeric vector in the unit `to`, as long as `value`.
- **Errors:** `unitsglue_dimension_mismatch` when the units are of different kinds, `unitsglue_no_value` when a result is not a finite number. A degC or degF unit gives `unitsglue_invalid_input`: use `convert_text` for those.

```r
convert(c(0, 1, 3), find_unit("ft"), find_unit("m"))
```

It prints:

```text
[1] 0.0000 0.3048 0.9144
```

### `convert_exact`

**In plain words:** Changes a number from one unit to another with no rounding error. Use it when you need the exact fraction as the answer.

- **Call:** `convert_exact(value, from, to)`
- **Inputs:** `value`, one text for a fraction such as `"3/2"` or `"-5"`; two linear units `from` and `to`.
- **Result:** One text with the exact fraction in the unit `to`, for example `"1500/1"`. It has no rounding error.
- **Errors:** `unitsglue_invalid_input` when `value` is not a fraction of whole numbers, or for degC and degF; `unitsglue_dimension_mismatch`; `unitsglue_no_value` when the result needs an irrational number (for example deg to rad) or is too large.

```r
convert_exact("3/2", find_unit("km"), find_unit("m"))
```

It prints:

```text
[1] "1500/1"
```

### `convert_text`

**In plain words:** Changes a number from one unit text to another. Use it when both units come as text from a person, for example `"m"` and `"km"`.

- **Call:** `convert_text(value, from, to)`
- **Inputs:** a numeric vector `value`; two texts `from` and `to`, for example `"psi"` and `"Pa"`.
- **Result:** A numeric vector in the unit `to`. This is the way to convert degC and degF.
- **Errors:** `unitsglue_syntax`, `unitsglue_unknown_unit`, `unitsglue_dimension_mismatch`, `unitsglue_no_value`.

```r
convert_text(30, "psi", "Pa")
```

It prints:

```text
[1] 206842.7
```

### `factor_value`

**In plain words:** Gives you the number that you multiply by to change a unit to its SI unit. Use it when you want to show the scale of a unit, for example 0.0254 for the inch.

- **Call:** `factor_value(u)`
- **Inputs:** a unit `u` (linear).
- **Result:** One number: the factor to the SI unit.
- **Errors:** `unitsglue_invalid_input` for degC or degF.

```r
factor_value(find_unit("ft"))
```

It prints:

```text
[1] 0.3048
```

### `conversion`

**In plain words:** Tells you the exact rule to change one unit to another. Use it when you want to see the factor and the zero point, and not change a value yet.

- **Call:** `conversion(from, to)`
- **Inputs:** two linear units `from` and `to`.
- **Result:** A list with `ratio` (the factor), `pi` (a power of pi) and `zero` (the zero point shift).
- **Errors:** `unitsglue_dimension_mismatch`, `unitsglue_invalid_input` for degC or degF.

```r
conversion(find_unit("ft"), find_unit("m"))$ratio
```

It prints:

```text
[1] 0.3048
```

### `format_base`

**In plain words:** Writes a dimension as text in SI base units, for example `kg*m^-1*s^-2` for pressure. Use it to show a person what a unit is made of.

- **Call:** `format_base(exponents)`
- **Inputs:** seven whole numbers: the exponents of kg, m, s, A, K, mol and cd.
- **Result:** One text.
- **Errors:** `unitsglue_invalid_input` when an exponent is not a whole number.

```r
format_base(c(1, 1, -2, 0, 0, 0, 0))
```

It prints:

```text
[1] "kg*m*s^-2"
```

### `symbol_of`

**In plain words:** Gives you the symbol of a unit from the table. Use it to find the name that you show for a unit that you computed.

- **Call:** `symbol_of(u)`
- **Inputs:** a unit `u` (linear).
- **Result:** One text, the symbol of the table unit that equals `u`.
- **Errors:** `unitsglue_invalid_input` when `u` is degC or degF or no table unit equals it.

```r
symbol_of(find_unit("m"))
```

It prints:

```text
[1] "m"
```

### `arguments`

**In plain words:** Lists the arguments of one function of another ricemath library, with the unit that its spec states for each. Use it to know which units that function expects.

- **Call:** `arguments(krate, function_name, variant)`
- **Inputs:** three texts: the crate, for example `"ricemath-psychro"`; the function; the variant, `"si"` or `"ip"`.
- **Result:** A list of arguments. Each has `name`, `role` (`"input"` or `"output"`), `stated`, `expression` and `unit`.
- **Errors:** `unitsglue_invalid_input` with the field `krate`, `function` or `variant` that is not known.

```r
a <- arguments("ricemath-psychro", "calc_from_rel_hum", "si")
c(length(a), a[[1]]$name, a[[1]]$role)
```

It prints:

```text
[1] "10"         "t_dry_bulb" "input"
```

### `find_argument`

**In plain words:** Finds one argument of a function of another ricemath library by its name. Use it when you need the unit of one input.

- **Call:** `find_argument(krate, function_name, variant, name)`
- **Inputs:** four texts: the crate, the function, the variant and the name of the argument.
- **Result:** One argument, as in `arguments`.
- **Errors:** `unitsglue_invalid_input` with the field `krate`, `function`, `variant` or `name` that is not known.

```r
a <- find_argument("ricemath-psychro", "sea_level_pressure", "si", "altitude")
c(a$role, a$stated)
```

It prints:

```text
[1] "input" "m"
```

### `check_argument`

**In plain words:** Tells you if the unit of your value fits an argument, and how to convert it. Use it before you pass a value to a function of another library.

- **Call:** `check_argument(argument, unit)`
- **Inputs:** an argument from `find_argument` or `arguments`; the unit of your value.
- **Result:** A list with `ratio`, `pi` and `zero`: the map from your unit to the stated unit of the argument.
- **Errors:** `unitsglue_dimension_mismatch` when the unit is of another kind; `unitsglue_invalid_input` when your unit or the stated unit is degC or degF.

```r
check_argument(a, find_unit("ft"))$ratio
```

It prints:

```text
[1] 0.3048
```

Not in this language: converter, ratio, zero, apply, convert_slice. The function `convert` takes a whole vector, so `convert_slice` and the prepared converter have no use in R.

Also in this package: `unit_fields(u)` gives the parts of a unit, `exponents(u)` gives its seven exponents, and `unitsglue_version()` gives the version of the C library.

## Release notes

This version adds `convert_exact`, `arguments`, `find_argument` and `check_argument`.

## Help

The source is in the folder [r](https://github.com/ricemath/ricemath-units-glue/tree/main/r).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
