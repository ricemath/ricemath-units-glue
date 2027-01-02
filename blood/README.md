# Blood: ricemath_units_glue

**Languages:** [Rust](https://github.com/ricemath/ricemath-units-glue/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-units-glue/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-units-glue/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-units-glue/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-units-glue/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-units-glue/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-units-glue/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-units-glue/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-units-glue/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-units-glue/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-units-glue/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-units-glue/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-units-glue/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-units-glue/blob/main/blood/README.md)

Convert engineering values between units. Read unit expressions such as `kg*m/s^2`.
Check that a value has the units a function expects. An incompatible unit gives an error.
This package is written in Blood only. It calls no C library and no Rust library.

**Blood itself is pre-alpha, changes often and is not for production use. This package is tested with Blood 0.0.25 only.**

## Install

Blood has no package registry: a package comes from a Git repository. Add it with `blood pkg add`, the Git address,
a tag or a full commit, and `--path blood/units_glue`, which picks the folder of the package in this repository
(`blood guide packages` describes the command):

```sh
blood pkg add github:ricemath/ricemath-units-glue@FULL_COMMIT --path blood/units_glue
```

Replace `FULL_COMMIT` with the 40 digit commit of the version that you want. Then add `Dep { name: "ricemath_units_glue" }`
to `deps` in your `package.blood` if the command did not, and run `blood pkg lock`.

## Example

Save this complete program as `main.blood` in a package that depends on `ricemath_units_glue`
(the folder [blood/example](https://github.com/ricemath/ricemath-units-glue/tree/main/blood/example) holds it):

```blood
namespace example

pub fn main() -> u8 fails { std.sys.IoError } {
    provide { std.sys.Host } {
        let feet = ricemath_units_glue.convert_text(3.0, "ft", "m") catch {
            e => { std.sys.Stdio.write_out("Error: ${e.text()}\n")?
                   return 1 }
        }
        std.sys.Stdio.write_out("3 ft in m: $feet\n")?
        let zero = ricemath_units_glue.convert_text(32.0, "degF", "degC") catch {
            e => { std.sys.Stdio.write_out("Error: ${e.text()}\n")?
                   return 1 }
        }
        std.sys.Stdio.write_out("32 degF in degC: $zero\n")?
        let _bad = ricemath_units_glue.convert_text(1.0, "m", "kg") catch {
            e => { std.sys.Stdio.write_out("Error: ${e.text()}\n")?
                   return 0 }
        }
        1
    }
}
```

Run it with `blood run example.main`.

Output:

```text
3 ft in m: 0.9144000000000001
32 degF in degC: 0.0
Error: dimension mismatch: [0, 1, 0, 0, 0, 0, 0] and [1, 0, 0, 0, 0, 0, 0]
```

## Errors

A function that can refuse its input has `fails { Error }` in its signature. Catch the error, or pass it on with `?`.
`Error` has these cases: `InvalidInput`, `Syntax`, `UnknownUnit`, `PrefixNotAllowed`, `AffineInCompound`,
`DimensionMismatch` and `NoValue`. Each case holds the position, the reason or the two dimensions that caused it.
Call `.text()` on an error to get a line for a person. A dimension is shown as the seven exponents of
the base units, in the order of the library.

Some compiler faults that the package works around are in [COMPILER-BUGS.md](https://github.com/ricemath/ricemath-units-glue/blob/main/blood/COMPILER-BUGS.md).

## Functions

All names are in the namespace `ricemath_units_glue`. A number function has a form for `f32` that ends in `_f32`.

Not in this language: the forms with the endings `_ratio`, `_i64`, `_u` and `_propagate` (they need the shared number types as a Blood package); convert_ratio convert_u convert_text_u apply_u convert_table_u MeasuredFloat call_batch_stats call_batch_stats_f32 merge_statistics (bulk statistics and uncertainty are not in this package).

### `product`
**In plain words:** Tells you the unit that you get when you multiply two units. Use it to build a new unit, for example force times length gives energy.
- **Inputs:** `a` and `b`: two units that are not affine (not `degC` and not `degF`). Use a temperature difference unit when you need a temperature.
- **Result:** The new unit.
- **It fails when:** `a` or `b` is an affine unit, a dimension exponent does not fit a 32-bit whole number, the factor is too large, or the power of pi is outside -4 to 4.

### `quotient`
**In plain words:** Tells you the unit that you get when you divide one unit by another. Use it for rates, for example metres divided by seconds gives a speed.
- **Inputs:** `a` and `b`: two units that are not affine (not `degC` and not `degF`).
- **Result:** The new unit.
- **It fails when:** `a` or `b` is an affine unit, a dimension exponent does not fit a 32-bit whole number, the factor is too large, or the power of pi is outside -4 to 4.

### `power`
**In plain words:** Tells you the unit that you get when you multiply a unit by itself several times. Use it for area (length squared) or volume (length cubed).
- **Inputs:** `u`: a unit that is not affine. `k`: a whole number, positive, zero or negative. The result must stay inside the limits of the exponents.
- **Result:** The new unit.
- **It fails when:** `u` is an affine unit, the exponent of a dimension does not fit a 32-bit whole number, the factor is too large, or the power of pi is outside -4 to 4.

### `root`
**In plain words:** Tells you the unit whose power is the unit that you give. Use it to go back from an area unit to a length unit.
- **Inputs:** `u`: a unit that is not affine. `n`: a whole number of 1 or more.
- **Result:** The new unit.
- **It fails when:** `u` is an affine unit, `n` is less than 1, or the root is not exact: an exponent or the power of pi is not a multiple of `n`, or the factor has no exact root.

### `find_unit`
**In plain words:** Finds the unit for one symbol, for example `km` or `psi`. Use it when you have a name from the user and you need the unit.
- **Inputs:** `symbol`: text of one unit symbol, with an SI prefix or without. Capital letters count.
- **Result:** The unit.
- **It fails when:** the symbol is empty or unknown, a prefix stands before a unit that takes no prefix (for example `kft`), or the factor of the prefixed unit is too large.

### `find_prefix`
**In plain words:** Finds an SI prefix by its symbol, for example `k` or `m`. Use it when you need the power of ten and the name of the prefix.
- **Inputs:** `symbol`: the prefix symbol as text. It must match the whole symbol.
- **Result:** The prefix, with its symbol, name and power of ten.
- **It fails when:** the symbol is not in the prefix table, or it is empty.

### `parse_unit`
**In plain words:** Reads a unit written as text, for example `kg*m/s^2` or `lbf/in^2`, and gives you the unit. Use it when a person types the unit.
- **Inputs:** `text`: unit text. It can use `*`, `/`, `^` with a whole-number exponent up to 99, spaces, and up to 8 levels of brackets.
- **Result:** The unit.
- **It fails when:** the text breaks the rules of unit text, a symbol is unknown, a prefix is not allowed, `degC` or `degF` is part of a longer formula, or the exact value is too large.

### `convert`
**In plain words:** Changes a number from one unit to another unit of the same kind. Use it for a single value, for example feet to metres or Fahrenheit to Celsius.
- **Inputs:** `value`: a finite number (`f32` or `f64`). `from` and `to`: units with the same dimension.
- **Result:** The value in the unit `to`.
- **It fails when:** `value` is not a finite number, the dimensions of `from` and `to` differ, or the factor or the result is too large or too small for the number type.

### `convert_exact`
**In plain words:** Changes a number from one unit to another with no rounding error. Use it when you need the exact fraction as the answer.
- **Inputs:** `value`: a rational number. `from` and `to`: units with the same dimension, with no difference in the power of pi.
- **Result:** The value in the unit `to`, as an exact fraction.
- **It fails when:** the dimensions differ, a step needs a number that is too large, or the conversion includes pi (for example from degrees to radians), which is not a fraction.

### `convert_text`
**In plain words:** Changes a number from one unit text to another. Use it when both units come as text from a person, for example `"m"` and `"km"`.
- **Inputs:** `value`: a finite number. `from` and `to`: unit text as for `parse_unit`.
- **Result:** The value in the unit `to`.
- **It fails when:** `value` is not finite, either text is not a valid unit, or the conversion fails as for `convert`.

### `converter`
**In plain words:** Prepares one conversion that you use many times. Use it when you convert a large amount of numbers between the same two units.
- **Inputs:** `from` and `to`: units with the same dimension.
- **Result:** A converter. It keeps the factor and the zero point.
- **It fails when:** the dimensions differ, or the factor or the zero point is too large or too small for the number type.

### `ratio`
**In plain words:** Gives you the factor of a prepared converter. Use it when you want to show or check the factor.
- **Inputs:** None. You call it on a converter.
- **Result:** The factor as a number.
- **It fails when:** it never fails.

### `zero`
**In plain words:** Gives you the zero point of a prepared converter. Use it when you want to show or check the zero point.
- **Inputs:** None. You call it on a converter.
- **Result:** The zero point as a number. It is 0 for units that have no offset.
- **It fails when:** it never fails.

### `apply`
**In plain words:** Converts one number with a prepared converter. Use it in a loop, after you call `converter` once.
- **Inputs:** `value`: a finite number.
- **Result:** The converted number, with the same bits as `convert`.
- **It fails when:** `value` is not finite, or the result is not finite.

### `convert_slice`
**In plain words:** Converts a whole list of numbers in place. Use it for a column of data. Either all numbers change or none changes.
- **Inputs:** `values`: a list of finite numbers (it can be empty). `from` and `to`: units with the same dimension.
- **Result:** Nothing. The numbers in the list have the new unit.
- **It fails when:** one number is not finite, the dimensions differ, the factor is too large or too small, or one result is not finite. In each case no number changes.

### `convert_table`
**In plain words:** Changes a table of values, each with its own unit text, to one target unit in one call.
- **Inputs:** `values`: numbers (`f32` or `f64`). `from_units`: one unit text for each value. `to_unit`: the target unit text. `out` and `errors`: lists with the length of `values`.
- **Result:** A summary: `converted`, `failed`, `first_failed` and `dimension` (the dimension of the target unit). `out` has the converted values; a bad row has NaN and its error is in `errors`.
- **It fails when:** `from_units`, `out` or `errors` has another length than `values`, or `to_unit` is not a valid unit. A bad row (a value that is not finite, a bad unit text, other dimension) does not stop the table.

### `factor_value`
**In plain words:** Gives you the number that you multiply by to change a unit to its SI unit. Use it when you want to show the scale of a unit, for example 0.0254 for the inch.
- **Inputs:** `u`: a unit.
- **Result:** The factor as a number (`f32` or `f64`).
- **It fails when:** the factor or the power of pi is outside the range of the number type, or too small to be a normal number (for `f32`, below about 1.18e-38).

### `conversion`
**In plain words:** Tells you the exact rule to change one unit to another. Use it when you want to see the factor and the zero point, and not change a value yet.
- **Inputs:** `from` and `to`: units with the same dimension. Affine units are allowed.
- **Result:** The rule: a factor, a zero point and a power of pi.
- **It fails when:** the dimensions differ, a part is too large, or the powers of pi differ and one unit is affine.

### `format_base`
**In plain words:** Writes a dimension as text in SI base units, for example `kg*m^-1*s^-2` for pressure. Use it to show a person what a unit is made of.
- **Inputs:** `d`: a dimension. `buf`: a list of bytes that you own, long enough for the text.
- **Result:** The text, a part of `buf`. A dimension with no exponents gives `1`.
- **It fails when:** `buf` is too short for the text.

### `symbol_of`
**In plain words:** Gives you the symbol of a unit from the table. Use it to find the name that you show for a unit that you computed.
- **Inputs:** `u`: a unit.
- **Result:** The symbol, for example `L` for the litre.
- **It fails when:** no unit in the table is equal to `u`.

### `arguments`
**In plain words:** Lists the arguments of one function of another ricemath library, with the unit that its spec states for each. Use it to know which units that function expects.
- **Inputs:** `krate`: the package name of the library, as text. `function`: the function name. `variant`: the variant, for example `si` or `ip`. Capital letters and spaces count.
- **Result:** The list of arguments of that function and variant.
- **It fails when:** the package, the function or the variant is not in the table. The error names which one.

### `find_argument`
**In plain words:** Finds one argument of a function of another ricemath library by its name. Use it when you need the unit of one input.
- **Inputs:** `krate`, `function`, `variant`: as for `arguments`. `name`: the argument name.
- **Result:** The argument, with its stated unit.
- **It fails when:** the package, the function or the variant is not in the table, or the function has no argument with that name.

### `check_argument`
**In plain words:** Tells you if the unit of your value fits an argument, and how to convert it. Use it before you pass a value to a function of another library.
- **Inputs:** `argument`: one argument from `arguments` or `find_argument`. `unit`: the unit of your value.
- **Result:** The exact rule to change your unit to the unit of the argument.
- **It fails when:** the dimensions differ, or a part of the rule is too large.

## Release notes

Version 0.1.2 adds the Blood package `ricemath_units_glue`, its example and this page. It needs Blood 0.0.25.

[Blood source folder](https://github.com/ricemath/ricemath-units-glue/tree/main/blood)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
