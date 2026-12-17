# ricemath-units-glue

**Languages:** [Rust](https://github.com/ricemath/ricemath-units-glue/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-units-glue/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-units-glue/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-units-glue/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-units-glue/blob/main/cobol/README.md)

## In plain words

Numbers in engineering have units: metres, feet, pounds, pascals, degrees. A mistake with a unit can ruin a result. This library helps you to avoid that mistake.
It knows many units and how they relate to each other. You give it a number and two units, and it gives you the number in the second unit.
It also refuses a conversion that makes no sense, for example feet into kilograms.
Programmers use it in their own tools, for example in a calculator for roof frames or for air conditioning.
Example: you have a pressure of 30 psi (pounds of force on each square inch). The library tells you that this is about 206 843 pascals. It will not turn 30 psi into metres.

## Words to know

- **Unit**: a fixed amount that you use to measure, for example the metre, the foot or the pascal.
- **Unit symbol**: the short text for a unit, for example `m`, `ft` or `Pa`.
- **Unit text**: a symbol or a formula of symbols, for example `kg*m/s^2`.
- **Dimension**: the kind of thing that a unit measures, for example length, mass or time. Feet and metres have the same dimension.
- **SI**: the international system of units. Its base units are the metre, kilogram, second, ampere, kelvin, mole and candela.
- **Prefix**: a letter that goes before a symbol and multiplies it by a power of ten. `k` means 1000, so `km` is a kilometre.
- **Conversion factor**: the number that you multiply by to change one unit to another.
- **Zero point**: the value in one unit that is zero in another unit. Temperature scales have one: 0 degrees Celsius is 32 degrees Fahrenheit.
- **Affine unit**: a unit with a zero point that differs from the other units. Degree Celsius and degree Fahrenheit are affine units.
- **Exact value**: a number kept as a fraction, so it has no rounding error.
- **Rational number**: a fraction of two whole numbers, for example 5/9.
- **Slice**: a list of numbers in a row that you convert together.
- **Spec**: the written rules of a function in another ricemath library, with the unit of each argument.
- **Argument**: an input value of a function.

## Combine units

### `product`
**In plain words:** Tells you the unit that you get when you multiply two units. Use it to build a new unit, for example force times length gives energy.
- **Inputs:** `a` and `b`: two units that are not affine (not `degC` and not `degF`). Use a temperature difference unit when you need a temperature.
- **Result:** The new unit.
- **It fails when:** `a` or `b` is an affine unit, a dimension exponent does not fit a 32-bit whole number, the factor is too large, or the power of pi is outside -4 to 4.
- **Method:** It adds the exponents of the dimensions and multiplies the factors, with exact fractions.

### `quotient`
**In plain words:** Tells you the unit that you get when you divide one unit by another. Use it for rates, for example metres divided by seconds gives a speed.
- **Inputs:** `a` and `b`: two units that are not affine (not `degC` and not `degF`).
- **Result:** The new unit.
- **It fails when:** `a` or `b` is an affine unit, a dimension exponent does not fit a 32-bit whole number, the factor is too large, or the power of pi is outside -4 to 4.
- **Method:** It subtracts the exponents of the dimensions and divides the factors, with exact fractions.

### `power`
**In plain words:** Tells you the unit that you get when you multiply a unit by itself several times. Use it for area (length squared) or volume (length cubed).
- **Inputs:** `u`: a unit that is not affine. `k`: a whole number, positive, zero or negative. The result must stay inside the limits of the exponents.
- **Result:** The new unit.
- **It fails when:** `u` is an affine unit, the exponent of a dimension does not fit a 32-bit whole number, the factor is too large, or the power of pi is outside -4 to 4.
- **Method:** It multiplies the exponents of the dimension by `k` and raises the factor to the power `k`, with exact fractions.

### `root`
**In plain words:** Tells you the unit whose power is the unit that you give. Use it to go back from an area unit to a length unit.
- **Inputs:** `u`: a unit that is not affine. `n`: a whole number of 1 or more.
- **Result:** The new unit.
- **It fails when:** `u` is an affine unit, `n` is less than 1, or the root is not exact: an exponent or the power of pi is not a multiple of `n`, or the factor has no exact root.
- **Method:** It divides the exponents by `n` and takes the exact root of the factor.

## Find and read units

### `find_unit`
**In plain words:** Finds the unit for one symbol, for example `km` or `psi`. Use it when you have a name from the user and you need the unit.
- **Inputs:** `symbol`: text of one unit symbol, with an SI prefix or without. Capital letters count.
- **Result:** The unit.
- **It fails when:** the symbol is empty or unknown, a prefix stands before a unit that takes no prefix (for example `kft`), or the factor of the prefixed unit is too large.
- **Method:** It looks for the whole symbol in the unit table first, and then tries each prefix before a table symbol.

### `find_prefix`
**In plain words:** Finds an SI prefix by its symbol, for example `k` or `m`. Use it when you need the power of ten and the name of the prefix.
- **Inputs:** `symbol`: the prefix symbol as text. It must match the whole symbol.
- **Result:** The prefix, with its symbol, name and power of ten.
- **It fails when:** the symbol is not in the prefix table, or it is empty.
- **Method:** It looks for the exact symbol in the prefix table.

### `parse_unit`
**In plain words:** Reads a unit written as text, for example `kg*m/s^2` or `lbf/in^2`, and gives you the unit. Use it when a person types the unit.
- **Inputs:** `text`: unit text. It can use `*`, `/`, `^` with a whole-number exponent up to 99, spaces, and up to 8 levels of brackets.
- **Result:** The unit.
- **It fails when:** the text breaks the rules of unit text, a symbol is unknown, a prefix is not allowed, `degC` or `degF` is part of a longer formula, or the exact value is too large.
- **Method:** It reads the text from left to right, finds each symbol with `find_unit`, and combines the units as it goes.

## Convert values

### `convert`
**In plain words:** Changes a number from one unit to another unit of the same kind. Use it for a single value, for example feet to metres or Fahrenheit to Celsius.
- **Inputs:** `value`: a finite number (`f32` or `f64`). `from` and `to`: units with the same dimension.
- **Result:** The value in the unit `to`.
- **It fails when:** `value` is not a finite number, the dimensions of `from` and `to` differ, or the factor or the result is too large or too small for the number type.
- **Method:** It subtracts the zero point and multiplies by the conversion factor, which the library first computes exactly.

### `convert_exact`
**In plain words:** Changes a number from one unit to another with no rounding error. Use it when you need the exact fraction as the answer.
- **Inputs:** `value`: a rational number. `from` and `to`: units with the same dimension, with no difference in the power of pi.
- **Result:** The value in the unit `to`, as an exact fraction.
- **It fails when:** the dimensions differ, a step needs a number that is too large, or the conversion includes pi (for example from degrees to radians), which is not a fraction.
- **Method:** It subtracts the zero point and multiplies by the exact conversion factor.

### `convert_text`
**In plain words:** Changes a number from one unit text to another. Use it when both units come as text from a person, for example `"m"` and `"km"`.
- **Inputs:** `value`: a finite number. `from` and `to`: unit text as for `parse_unit`.
- **Result:** The value in the unit `to`.
- **It fails when:** `value` is not finite, either text is not a valid unit, or the conversion fails as for `convert`.
- **Method:** It reads both texts with `parse_unit` and then calls `convert`.

### `converter`
**In plain words:** Prepares one conversion that you use many times. Use it when you convert a large amount of numbers between the same two units.
- **Inputs:** `from` and `to`: units with the same dimension.
- **Result:** A converter. It keeps the factor and the zero point.
- **It fails when:** the dimensions differ, or the factor or the zero point is too large or too small for the number type.
- **Method:** It computes the exact conversion once and rounds the factor and the zero point once.

### `ratio` (method of the converter)
**In plain words:** Gives you the factor of a prepared converter. Use it when you want to show or check the factor.
- **Inputs:** None. You call it on a converter.
- **Result:** The factor as a number.
- **It fails when:** it never fails.
- **Method:** It returns the factor that `converter` stored.

### `zero` (method of the converter)
**In plain words:** Gives you the zero point of a prepared converter. Use it when you want to show or check the zero point.
- **Inputs:** None. You call it on a converter.
- **Result:** The zero point as a number. It is 0 for units that have no offset.
- **It fails when:** it never fails.
- **Method:** It returns the zero point that `converter` stored.

### `apply` (method of the converter)
**In plain words:** Converts one number with a prepared converter. Use it in a loop, after you call `converter` once.
- **Inputs:** `value`: a finite number.
- **Result:** The converted number, with the same bits as `convert`.
- **It fails when:** `value` is not finite, or the result is not finite.
- **Method:** It subtracts the zero point and multiplies by the factor.

### `convert_slice`
**In plain words:** Converts a whole list of numbers in place. Use it for a column of data. Either all numbers change or none changes.
- **Inputs:** `values`: a list of finite numbers (it can be empty). `from` and `to`: units with the same dimension.
- **Result:** Nothing. The numbers in the list have the new unit.
- **It fails when:** one number is not finite, the dimensions differ, the factor is too large or too small, or one result is not finite. In each case no number changes.
- **Method:** It checks all numbers and all results first, and then writes the results.

## Inspect units

### `factor_value`
**In plain words:** Gives you the number that you multiply by to change a unit to its SI unit. Use it when you want to show the scale of a unit, for example 0.0254 for the inch.
- **Inputs:** `u`: a unit.
- **Result:** The factor as a number (`f32` or `f64`).
- **It fails when:** the factor or the power of pi is outside the range of the number type, or too small to be a normal number (for `f32`, below about 1.18e-38).
- **Method:** It rounds the exact fraction once to the number type.

### `conversion`
**In plain words:** Tells you the exact rule to change one unit to another. Use it when you want to see the factor and the zero point, and not change a value yet.
- **Inputs:** `from` and `to`: units with the same dimension. Affine units are allowed.
- **Result:** The rule: a factor, a zero point and a power of pi.
- **It fails when:** the dimensions differ, a part is too large, or the powers of pi differ and one unit is affine.
- **Method:** It divides the factors of the two units and finds the zero point with exact fractions.

### `format_base`
**In plain words:** Writes a dimension as text in SI base units, for example `kg*m^-1*s^-2` for pressure. Use it to show a person what a unit is made of.
- **Inputs:** `d`: a dimension. `buf`: a list of bytes that you own, long enough for the text.
- **Result:** The text, a part of `buf`. A dimension with no exponents gives `1`.
- **It fails when:** `buf` is too short for the text.
- **Method:** It writes the SI base symbols that have an exponent, joined by `*`, with `^` and the exponent when it is not 1.

### `symbol_of`
**In plain words:** Gives you the symbol of a unit from the table. Use it to find the name that you show for a unit that you computed.
- **Inputs:** `u`: a unit.
- **Result:** The symbol, for example `L` for the litre.
- **It fails when:** no unit in the table is equal to `u`.
- **Method:** It returns the first table row that equals the unit in dimension, factor, power of pi and offset.

## Check units of other ricemath libraries

### `arguments`
**In plain words:** Lists the arguments of one function of another ricemath library, with the unit that its spec states for each. Use it to know which units that function expects.
- **Inputs:** `krate`: the package name of the library, as text. `function`: the function name. `variant`: the variant, for example `si` or `ip`. Capital letters and spaces count.
- **Result:** The list of arguments of that function and variant.
- **It fails when:** the package, the function or the variant is not in the table. The error names which one.
- **Method:** It looks for the package, the function and the variant in the table, in this order.

### `find_argument`
**In plain words:** Finds one argument of a function of another ricemath library by its name. Use it when you need the unit of one input.
- **Inputs:** `krate`, `function`, `variant`: as for `arguments`. `name`: the argument name.
- **Result:** The argument, with its stated unit.
- **It fails when:** the package, the function or the variant is not in the table, or the function has no argument with that name.
- **Method:** It calls `arguments` and takes the first argument with that name.

### `check_argument`
**In plain words:** Tells you if the unit of your value fits an argument, and how to convert it. Use it before you pass a value to a function of another library.
- **Inputs:** `argument`: one argument from `arguments` or `find_argument`. `unit`: the unit of your value.
- **Result:** The exact rule to change your unit to the unit of the argument.
- **It fails when:** the dimensions differ, or a part of the rule is too large.
- **Method:** It calls `conversion` from your unit to the unit of the argument.

## Release notes

See the [release notes](https://github.com/ricemath/ricemath-units-glue/blob/main/CHANGELOG.md) for what is new in each release.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
