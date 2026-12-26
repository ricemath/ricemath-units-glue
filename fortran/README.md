# unitsglue, for Fortran

<<<<<<< HEAD
**Languages:** [Rust](https://github.com/ricemath/ricemath-units-glue/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-units-glue/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-units-glue/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-units-glue/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-units-glue/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-units-glue/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-units-glue/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-units-glue/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#php) | [Swift](https://github.com/ricemath/ricemath-units-glue/blob/main/swift/README.md) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-units-glue/blob/main/cobol/README.md)
=======
**Languages:** [Rust](https://github.com/ricemath/ricemath-units-glue/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-units-glue/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-units-glue/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-units-glue/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-units-glue/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-units-glue/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-units-glue/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-units-glue/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-units-glue/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-units-glue/blob/main/php/README.md) | [Swift (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-units-glue/blob/main/cobol/README.md)
>>>>>>> origin/dev-001

Numbers in engineering have units: metres, feet, pounds, pascals, degrees. A mistake with a unit can ruin a result. This library helps you to avoid that mistake.
It knows many units and how they relate to each other. You give it a number and two units, and it gives you the number in the second unit.
It also refuses a conversion that makes no sense, for example feet into kilograms.
Example: you have a pressure of 30 psi. The library tells you that this is about 206 843 pascals. It will not turn 30 psi into metres.

Module `ricemath_units_glue` is the Fortran version of this library. It uses `iso_c_binding` to call the C library of the same name.

## Install

You need a Fortran 2008 compiler (for example gfortran), the Fortran package manager `fpm`, and the C library `libricemath_units_glue`.

The package is not released yet. Build it from a checkout of the repository:

```sh
git clone https://github.com/ricemath/ricemath-units-glue
cd ricemath-units-glue
cargo build --release -p ricemath-units-glue-capi
fortran/run_tests.sh
```

To use it in your own program, copy `fortran/src/ricemath_units_glue.f90` into your project. Link your program with the C library from `target/release`.

## Quick start

```fortran
program example
  use, intrinsic :: iso_c_binding
  use ricemath_units_glue
  implicit none
  real(c_double) :: pascals
  integer(c_int32_t) :: status
  type(rm_detail) :: detail

  status = rm_convert_text(1.0_c_double, "psi", "Pa", pascals, detail)
  if (status == 0) print "(a,f0.3,a)", "1 psi = ", pascals, " Pa"

  status = rm_convert_text(1.0_c_double, "m", "s", pascals, detail)
  if (status /= 0) print "(2a)", "error: ", rm_error_kind_name(status)
end program example
```

Output:

```text
1 psi = 6894.757 Pa
error: dimension_mismatch
```

## Errors

Each function returns a status as an `integer(c_int32_t)`. Zero means success. A value that is not zero is an error, and the program does not stop. The last argument `detail` is optional. Give a `type(rm_detail)` to learn more.

- `rm_error_kind_name(status)` gives the name of the kind: `invalid_input`, `syntax`, `unknown_unit`, `prefix_not_allowed`, `affine_in_compound`, `dimension_mismatch`, `no_value`, `null_pointer` or `panic`.
- `rm_detail_reason(detail)` gives the reason as text.
- A value that is not finite is an invalid input. A result that the number type cannot hold is `no_value`.

## Functions

Each function returns the status. The result is in the argument `out`. Units are of `type(rm_unit)`. Text arguments are Fortran character strings.

### `product` (Fortran: `rm_product(a, b, out, detail)`)
**In plain words:** Tells you the unit that you get when you multiply two units. Use it to build a new unit, for example force times length gives energy.
- **Inputs:** `a` and `b`: two units that are not affine (not `degC` and not `degF`).
- **Result:** the new unit in `out`.
- **It fails when:** `a` or `b` is an affine unit, an exponent or the factor is too large, or the power of pi is outside -4 to 4.

### `quotient` (Fortran: `rm_quotient(a, b, out, detail)`)
**In plain words:** Tells you the unit that you get when you divide one unit by another. Use it for rates, for example metres divided by seconds gives a speed.
- **Inputs:** `a` and `b`: two units that are not affine.
- **Result:** the new unit in `out`.
- **It fails when:** as for `rm_product`.

### `power` (Fortran: `rm_power(u, k, out, detail)`)
**In plain words:** Tells you the unit that you get when you multiply a unit by itself several times. Use it for area (length squared) or volume (length cubed).
- **Inputs:** `u`: a unit that is not affine. `k`: a whole number.
- **Result:** the new unit in `out`.
- **It fails when:** `u` is affine, or an exponent or the factor is too large.

### `root` (Fortran: `rm_root(u, n, out, detail)`)
**In plain words:** Tells you the unit whose power is the unit that you give. Use it to go back from an area unit to a length unit.
- **Inputs:** `u`: a unit that is not affine. `n`: a whole number that is not zero.
- **Result:** the new unit in `out`.
- **It fails when:** `u` is affine, or a dimension exponent cannot be divided by `n`.

### `factor_value` (Fortran: `rm_factor_value(u, out, detail)`)
**In plain words:** Gives you the number that you multiply by to change a unit to its SI unit. Use it when you want to show the scale of a unit, for example 0.0254 for the inch.
- **Inputs:** `u`: a unit.
- **Result:** the factor in `out`.
- **It fails when:** the factor cannot be a finite number.

### `conversion` (Fortran: `rm_conversion_of(a, b, out, detail)`)
**In plain words:** Tells you the exact rule to change one unit to another. Use it when you want to see the factor and the zero point, and not change a value yet.
- **Inputs:** `a` and `b`: units with the same dimension.
- **Result:** the converter in `out`.
- **It fails when:** the dimensions differ.

### `convert` (Fortran: `rm_convert(value, a, b, out, detail)`)
**In plain words:** Changes a number from one unit to another unit of the same kind. Use it for a single value, for example feet to metres or Fahrenheit to Celsius.
- **Inputs:** `value`: a finite number. `a` and `b`: units with the same dimension.
- **Result:** the value in the unit `b`, in `out`.
- **It fails when:** `value` is not finite, the dimensions differ, or the result is too large or too small.

### `convert_exact` (Fortran: `rm_convert_exact(value, a, b, out, detail)`)
**In plain words:** Changes a number from one unit to another with no rounding error. Use it when you need the exact fraction as the answer.
- **Inputs:** `value`: a fraction. `a` and `b`: units with the same dimension and no pi in the conversion.
- **Result:** the value in the unit `b`, as an exact fraction, in `out`.
- **It fails when:** the dimensions differ, a step needs a number that is too large, or the conversion includes pi.

### `convert_text` (Fortran: `rm_convert_text(value, from, to, out, detail)`)
**In plain words:** Changes a number from one unit text to another. Use it when both units come as text from a person, for example `"m"` and `"km"`.
- **Inputs:** `value`: a finite number. `from` and `to`: unit text.
- **Result:** the value in the unit `to`, in `out`.
- **It fails when:** `value` is not finite, a text is not a valid unit, or the conversion fails as for `rm_convert`.

### `format_base` (Fortran: `rm_format_base(dims, text, detail)`)
**In plain words:** Writes a dimension as text in SI base units, for example `kg*m^-1*s^-2` for pressure. Use it to show a person what a unit is made of.
- **Inputs:** `dims`: the dimension exponents.
- **Result:** the text in `text`.
- **It fails when:** the text cannot be made.

### `symbol_of` (Fortran: `rm_symbol_of(u, text, detail)`)
**In plain words:** Gives you the symbol of a unit from the table. Use it to find the name that you show for a unit that you computed.
- **Inputs:** `u`: a unit.
- **Result:** the symbol in `text`.
- **It fails when:** the unit has no known symbol.

### `find_unit` (Fortran: `rm_find_unit(symbol, out, detail)`)
**In plain words:** Finds the unit for one symbol, for example `km` or `psi`. Use it when you have a name from the user and you need the unit.
- **Inputs:** `symbol`: a unit symbol.
- **Result:** the unit in `out`.
- **It fails when:** the symbol is unknown.

### `find_prefix` (Fortran: `rm_find_prefix(symbol, name, exponent, detail)`)
**In plain words:** Finds an SI prefix by its symbol, for example `k` or `m`. Use it when you need the power of ten and the name of the prefix.
- **Inputs:** `symbol`: a prefix symbol.
- **Result:** the prefix name in `name` and the power of ten in `exponent`.
- **It fails when:** the prefix is unknown.

### `parse_unit` (Fortran: `rm_parse_unit(text, out, detail)`)
**In plain words:** Reads a unit written as text, for example `kg*m/s^2` or `lbf/in^2`, and gives you the unit. Use it when a person types the unit.
- **Inputs:** `text`: a unit symbol or a formula of symbols.
- **Result:** the unit in `out`.
- **It fails when:** the text has a syntax error, a unit is unknown, a prefix is not allowed, or an affine unit is in a compound.

### `arguments` (Fortran: `rm_arguments(krate, function, variant, rows, detail)`)
**In plain words:** Lists the arguments of one function of another ricemath library, with the unit that its spec states for each. Use it to know which units that function expects.
- **Inputs:** `krate`, `function` and `variant`: names as text.
- **Result:** the rows in `rows`.
- **It fails when:** the function is unknown.

### `find_argument` (Fortran: `rm_find_argument(krate, function, variant, name, out, detail)`)
**In plain words:** Finds one argument of a function of another ricemath library by its name. Use it when you need the unit of one input.
- **Inputs:** `krate`, `function`, `variant` and `name`: text.
- **Result:** the argument in `out`.
- **It fails when:** the function or the argument is unknown.

### `check_argument` (Fortran: `rm_check_argument(argument, unit, out, detail)`)
**In plain words:** Tells you if the unit of your value fits an argument, and how to convert it. Use it before you pass a value to a function of another library.
- **Inputs:** `argument`: an argument. `unit`: a unit.
- **Result:** the answer in `out`.
- **It fails when:** the dimensions do not match.

The bulk functions `rm_bulk_convert`, `rm_bulk_convert_u` and `rm_bulk_factor_value` make one call of the C library for a whole array.

Not in this language: converter, ratio, zero, apply, convert_slice

### Helper functions

- `rm_version()` gives the version of the library as text.
- `rm_error_kind(status)` and `rm_error_kind_name(status)` give the kind of an error.
- `rm_detail_reason(detail)` gives the reason of an error.
- `rm_text_of(t)` turns a text result into a Fortran string.

## Release notes

Newest first. See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-units-glue/blob/main/CHANGELOG.md).

- **Not released yet.** The Fortran package exists in the repository. Build it from a checkout.

## Help

The source is in the folder [fortran](https://github.com/ricemath/ricemath-units-glue/tree/main/fortran).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
