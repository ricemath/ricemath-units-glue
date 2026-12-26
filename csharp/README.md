# C# and .NET: RiceMath.UnitsGlue

<<<<<<< HEAD
**Languages:** [Rust](https://github.com/ricemath/ricemath-units-glue/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-units-glue/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-units-glue/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-units-glue/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-units-glue/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-units-glue/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-units-glue/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-units-glue/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#php) | [Swift](https://github.com/ricemath/ricemath-units-glue/blob/main/swift/README.md) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-units-glue/blob/main/cobol/README.md)
=======
**Languages:** [Rust](https://github.com/ricemath/ricemath-units-glue/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-units-glue/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-units-glue/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-units-glue/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-units-glue/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-units-glue/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-units-glue/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-units-glue/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-units-glue/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-units-glue/blob/main/php/README.md) | [Swift (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-units-glue/blob/main/cobol/README.md)
>>>>>>> origin/dev-001

Convert engineering values between units. Read unit expressions such as `kg*m/s^2`.
Check that a value has the units a function expects. A rejected call throws one exception class.
The assembly `RiceMath.UnitsGlue` targets .NET 10 and uses the C library `ricemath_units_glue_capi`
through source-generated P/Invoke. It has no third-party package.

## Install

Use the .NET 10 SDK. The package is not on NuGet yet.

Until then, build it from the source. From a copy of this repository, run these steps:

```sh
cargo build --release -p ricemath-units-glue-capi
dotnet build csharp/src/RiceMath.UnitsGlue.csproj
dotnet add reference csharp/src/RiceMath.UnitsGlue.csproj
```

Run the `dotnet add reference` step in the folder of your own project. Set the environment variable
`RICEMATH_UNITS_GLUE_LIB` to the full path of the C library that `cargo build` made in `target/release/`.

When the package is on NuGet, this command installs it:

```sh
dotnet add package RiceMath.UnitsGlue
```

The package holds `runtimes/<rid>/native/` for `linux-x64`, `linux-arm64`, `osx-x64`, `osx-arm64`
and `win-x64`. It has no library for `win-arm64`: the C release workflow does not build that platform.
On `win-arm64` build the C library yourself and set `RICEMATH_UNITS_GLUE_LIB`.

The assembly loads the C library in this order: the file named by the environment variable
`RICEMATH_UNITS_GLUE_LIB`; the file `runtimes/<platform>/native/<file>` next to your program
(where the package puts it); the system search path. The file is `libricemath_units_glue_capi.so`
on Linux, `libricemath_units_glue_capi.dylib` on macOS and `ricemath_units_glue_capi.dll` on Windows.
When none works, the error message names the variable and the file name.

## Example and errors

```csharp
using RiceMath.UnitsGlue;

Console.WriteLine($"3 ft in m: {UnitsGlue.ConvertText(3.0, "ft", "m"):F4}");
Console.WriteLine($"32 degF in degC: {UnitsGlue.ConvertText(32.0, "degF", "degC"):F0}");
try
{
    UnitsGlue.ConvertText(1.0, "m", "kg");
}
catch (UnitsGlueException error)
{
    Console.WriteLine($"Error: {error.Kind}");
}
```

Output:

```text
3 ft in m: 0.9144
32 degF in degC: 0
Error: DimensionMismatch
```

Every rejected call throws `UnitsGlueException`. Use `error.Kind` for the `ErrorKind` enum and
`error.Detail` for the fields of the C error detail: `Set`, `Expected`, `Found`, `Index`,
`ExpectedValue`, `FoundValue`, `Field` and `Reason`. `Set` says which number fields are set:
1 for `Expected`, 2 for `Found`, 4 for `Index`, 8 for `ExpectedValue` and 16 for `FoundValue`.
`ArgumentPosition` is the position of the argument that failed, when the library names one.
A failure leaves your process running. The library never gives you a numeric status code.

### F#

```fsharp
open RiceMath.UnitsGlue

printfn "3 ft in m: %.4f" (UnitsGlue.ConvertText(3.0, "ft", "m"))
```

### Visual Basic

```vb
Imports RiceMath.UnitsGlue

Module Example
    Sub Main()
        Console.WriteLine("3 ft in m: " & UnitsGlue.ConvertText(3.0, "ft", "m").ToString("F4"))
    End Sub
End Module
```

## Values and precision

A method with `double` has an overload with `float` for the single precision form of the library
(`UnitF32`, `ArgumentF32`); where the overload would clash, the name ends in `F32`, such as
`ParseUnitF32`. A unit is a `readonly record struct`. Exact fractions use `System.Numerics.BigInteger`.
Text is UTF-8. Several threads can call the library at the same time.

## Functions

Not in this language: converter

The C header has no prepared-converter export. Use `Convert` repeatedly for a fixed pair of units.
The header has no callback or solve function, so this API takes no callbacks.
The C header has no slice function; `ConvertSlice` accepts `ReadOnlySpan<double>` or `ReadOnlySpan<float>` and uses checked scalar calls.
The C function `rm_unitsglue_error_kind` has no method: it turns a status code into an error kind, and this library does that inside the exception so that no status code reaches you.

Every function of the C header has a method. The bulk methods `CallBatch`, `BulkFind` and `BulkShape` make one call of the C library for a whole column.

### `CallBatch`

`CallBatch(uint function, double[][] inputs, double[][] outputs, int[] status)` runs a bulk function on a column. The number of rows is `status.Length`; an input of length 1 is used for every row. A bad row is NaN in each result with its code in `status`. It returns 0, or a negative code of the C call (-4 for a column of a wrong length). `BulkFind(name)` gives the function id (-1 if unknown); `BulkShape(id)` gives inputs + 256 * results.

```csharp
var id = (uint)UnitsGlue.BulkFind("convert");
var o = new double[3]; var st = new int[3];
UnitsGlue.CallBatch(id, [[1, 2, double.NaN], [ft], [m]], [o], st);
```

### `BulkFind`

Find the id of a bulk function from its name. See `CallBatch`.

### `BulkShape`

Give the number of inputs plus 256 times the number of results of a bulk function. See `CallBatch`.

### `Product`

**In plain words:** Tells you the unit that you get when you multiply two units. Use it to build a new unit, for example force times length gives energy.
- **Inputs:** `a` and `b`: two units that are not affine (not `degC` and not `degF`). Use a temperature difference unit when you need a temperature.
- **Result:** The new unit.
- **It fails when:** `a` or `b` is an affine unit, a dimension exponent does not fit a 32-bit whole number, the factor is too large, or the power of pi is outside -4 to 4.

### `Quotient`

**In plain words:** Tells you the unit that you get when you divide one unit by another. Use it for rates, for example metres divided by seconds gives a speed.
- **Inputs:** `a` and `b`: two units that are not affine (not `degC` and not `degF`).
- **Result:** The new unit.
- **It fails when:** `a` or `b` is an affine unit, a dimension exponent does not fit a 32-bit whole number, the factor is too large, or the power of pi is outside -4 to 4.

### `Power`

**In plain words:** Tells you the unit that you get when you multiply a unit by itself several times. Use it for area (length squared) or volume (length cubed).
- **Inputs:** `u`: a unit that is not affine. `k`: a whole number, positive, zero or negative. The result must stay inside the limits of the exponents.
- **Result:** The new unit.
- **It fails when:** `u` is an affine unit, the exponent of a dimension does not fit a 32-bit whole number, the factor is too large, or the power of pi is outside -4 to 4.

### `Root`

**In plain words:** Tells you the unit whose power is the unit that you give. Use it to go back from an area unit to a length unit.
- **Inputs:** `u`: a unit that is not affine. `n`: a whole number of 1 or more.
- **Result:** The new unit.
- **It fails when:** `u` is an affine unit, `n` is less than 1, or the root is not exact: an exponent or the power of pi is not a multiple of `n`, or the factor has no exact root.

### `FindUnit`

**In plain words:** Finds the unit for one symbol, for example `km` or `psi`. Use it when you have a name from the user and you need the unit.
- **Inputs:** `symbol`: text of one unit symbol, with an SI prefix or without. Capital letters count.
- **Result:** The unit.
- **It fails when:** the symbol is empty or unknown, a prefix stands before a unit that takes no prefix (for example `kft`), or the factor of the prefixed unit is too large.

### `FindPrefix`

**In plain words:** Finds an SI prefix by its symbol, for example `k` or `m`. Use it when you need the power of ten and the name of the prefix.
- **Inputs:** `symbol`: the prefix symbol as text. It must match the whole symbol.
- **Result:** The prefix, with its symbol, name and power of ten.
- **It fails when:** the symbol is not in the prefix table, or it is empty.

### `ParseUnit`

**In plain words:** Reads a unit written as text, for example `kg*m/s^2` or `lbf/in^2`, and gives you the unit. Use it when a person types the unit.
- **Inputs:** `text`: unit text. It can use `*`, `/`, `^` with a whole-number exponent up to 99, spaces, and up to 8 levels of brackets.
- **Result:** The unit.
- **It fails when:** the text breaks the rules of unit text, a symbol is unknown, a prefix is not allowed, `degC` or `degF` is part of a longer formula, or the exact value is too large.

### `Convert`

**In plain words:** Changes a number from one unit to another unit of the same kind. Use it for a single value, for example feet to metres or Fahrenheit to Celsius.
- **Inputs:** `value`: a finite number (`f32` or `f64`). `from` and `to`: units with the same dimension.
- **Result:** The value in the unit `to`.
- **It fails when:** `value` is not a finite number, the dimensions of `from` and `to` differ, or the factor or the result is too large or too small for the number type.

### `ConvertExact`

**In plain words:** Changes a number from one unit to another with no rounding error. Use it when you need the exact fraction as the answer.
- **Inputs:** `value`: a rational number. `from` and `to`: units with the same dimension, with no difference in the power of pi.
- **Result:** The value in the unit `to`, as an exact fraction.
- **It fails when:** the dimensions differ, a step needs a number that is too large, or the conversion includes pi (for example from degrees to radians), which is not a fraction.

### `ConvertText`

**In plain words:** Changes a number from one unit text to another. Use it when both units come as text from a person, for example `"m"` and `"km"`.
- **Inputs:** `value`: a finite number. `from` and `to`: unit text as for `parse_unit`.
- **Result:** The value in the unit `to`.
- **It fails when:** `value` is not finite, either text is not a valid unit, or the conversion fails as for `convert`.

### `ConvertSlice`

**In plain words:** Converts a whole list of numbers in place. Use it for a column of data. Either all numbers change or none changes.
- **Inputs:** `values`: a list of finite numbers (it can be empty). `from` and `to`: units with the same dimension.
- **Result:** Nothing. The destination span holds the new values.
- **It fails when:** one number is not finite, the dimensions differ, the factor is too large or too small, or one result is not finite. In each case no number changes.

### `FactorValue`

**In plain words:** Gives you the number that you multiply by to change a unit to its SI unit. Use it when you want to show the scale of a unit, for example 0.0254 for the inch.
- **Inputs:** `u`: a unit.
- **Result:** The factor as a number (`f32` or `f64`).
- **It fails when:** the factor or the power of pi is outside the range of the number type, or too small to be a normal number (for `f32`, below about 1.18e-38).

### `Conversion`

**In plain words:** Tells you the exact rule to change one unit to another. Use it when you want to see the factor and the zero point, and not change a value yet.
- **Inputs:** `from` and `to`: units with the same dimension. Affine units are allowed.
- **Result:** The rule: a factor, a zero point and a power of pi.
- **It fails when:** the dimensions differ, a part is too large, or the powers of pi differ and one unit is affine.

### `FormatBase`

**In plain words:** Writes a dimension as text in SI base units, for example `kg*m^-1*s^-2` for pressure. Use it to show a person what a unit is made of.
- **Inputs:** `dimension`: a dimension. `capacity`: the size in bytes of the text buffer (the default is 256).
- **Result:** The text. A dimension with no exponents gives `1`.
- **It fails when:** `capacity` is too short for the text.


### `SymbolOf`

**In plain words:** Gives you the symbol of a unit from the table. Use it to find the name that you show for a unit that you computed.
- **Inputs:** `u`: a unit.
- **Result:** The symbol, for example `L` for the litre.
- **It fails when:** no unit in the table is equal to `u`.

### `Arguments`

**In plain words:** Lists the arguments of one function of another ricemath library, with the unit that its spec states for each. Use it to know which units that function expects.
- **Inputs:** `krate`: the package name of the library, as text. `function`: the function name. `variant`: the variant, for example `si` or `ip`. Capital letters and spaces count.
- **Result:** The list of arguments of that function and variant.
- **It fails when:** the package, the function or the variant is not in the table. The error names which one.

The result is an immutable `List<Argument>`, or `List<ArgumentF32>` for `argumentsF32`.

### `FindArgument`

**In plain words:** Finds one argument of a function of another ricemath library by its name. Use it when you need the unit of one input.
- **Inputs:** `krate`, `function`, `variant`: as for `arguments`. `name`: the argument name.
- **Result:** The argument, with its stated unit.
- **It fails when:** the package, the function or the variant is not in the table, or the function has no argument with that name.

### `CheckArgument`

**In plain words:** Tells you if the unit of your value fits an argument, and how to convert it. Use it before you pass a value to a function of another library.
- **Inputs:** `argument`: one argument from `arguments` or `find_argument`. `unit`: the unit of your value.
- **Result:** The exact rule to change your unit to the unit of the argument.
- **It fails when:** the dimensions differ, or a part of the rule is too large.

### `Version` and `KindName`

`Version()` gives the version of the C library as a string. `KindName(kind)` gives the name of an error kind as the C library writes it.

## Release notes

Version 0.1.2 adds the C# and .NET assembly `RiceMath.UnitsGlue`: all C functions, both floating-point precisions,
exact fractions, error details and atomic slice conversion.
See the [release notes](https://github.com/ricemath/ricemath-units-glue/blob/main/CHANGELOG.md) for what is new in each release.

More: [C# source and tests](https://github.com/ricemath/ricemath-units-glue/tree/main/csharp).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
