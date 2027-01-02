# Visual Basic: RiceMath.UnitsGlue

**Languages:** [Rust](https://github.com/ricemath/ricemath-units-glue/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-units-glue/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-units-glue/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-units-glue/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-units-glue/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-units-glue/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-units-glue/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-units-glue/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-units-glue/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-units-glue/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-units-glue/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-units-glue/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-units-glue/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-units-glue/blob/main/blood/README.md)

Convert engineering values between units. Read unit expressions such as `kg*m/s^2`.
Check that a value has the units a function expects. An incompatible unit raises an error.
Visual Basic uses the .NET assembly `RiceMath.UnitsGlue` of the [C# and .NET page](https://github.com/ricemath/ricemath-units-glue/blob/main/csharp/README.md). There is no second package.

This page is for VB.NET with .NET 10 or newer. VBA in Office is not covered: for Excel, use the [Excel page](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/excel.md).

## Install

If the package index does not have this version, build it from a checkout of this repository
([Visual Basic source folder](https://github.com/ricemath/ricemath-units-glue/tree/main/vb)).

1. Build the C library: `cargo build --release -p ricemath-units-glue-capi`.
2. Add a project reference to `csharp/src/RiceMath.UnitsGlue.csproj` in your `.vbproj` file:

```xml
<ItemGroup>
  <ProjectReference Include="../units-glue/csharp/src/RiceMath.UnitsGlue.csproj" />
</ItemGroup>
```

3. Set `RICEMATH_UNITS_GLUE_LIB` to the full path of the C library when you run your program.
   On Linux the file is `target/release/libricemath_units_glue_capi.so`.

## Example

Save this complete program as `Program.vb`:

```vb
Imports System.Globalization
Imports RiceMath.UnitsGlue

Module Example
    Sub Main()
        Console.WriteLine("3 ft in m: " & UnitsGlue.ConvertText(3.0, "ft", "m").ToString("F4", CultureInfo.InvariantCulture))
        Console.WriteLine("32 degF in degC: " & UnitsGlue.ConvertText(32.0, "degF", "degC").ToString("F0", CultureInfo.InvariantCulture))
        Try
            UnitsGlue.ConvertText(1.0, "m", "kg")
        Catch failure As UnitsGlueException
            Console.WriteLine("Error: " & failure.Kind.ToString())
        End Try
    End Sub
End Module
```

Run it on Linux:

```sh
RICEMATH_UNITS_GLUE_LIB="$PWD/target/release/libricemath_units_glue_capi.so" dotnet run --project vb/example/Example.vbproj
```

Output:

```text
3 ft in m: 0.9144
32 degF in degC: 0
Error: DimensionMismatch
```

## Errors

A rejected input raises `UnitsGlueException`. Read `failure.Kind` to get the kind: a value of the enumeration
`ErrorKind`, for example `DimensionMismatch`, `UnknownUnit` or `Syntax`. Read `failure.Detail` for the fields of the
C error: `Set`, `Expected`, `Found`, `Index`, `ExpectedValue`, `FoundValue`, `Field` and `Reason`.
The field `Set` shows which number fields are set: 1 for `Expected`, 2 for `Found`, 4 for `Index`,
8 for `ExpectedValue` and 16 for `FoundValue`. A failure leaves your process running.
The library never gives you a numeric status code.

## Functions

All functions are `Shared` methods of the class `UnitsGlue`. A method with a `Double` value has an overload for `Single`
(`UnitF32`, `ArgumentF32`); the `Single` form shares the line of its function. Where the overload would clash,
the name ends in `F32`, for example `FindUnitF32`. The [C# page](https://github.com/ricemath/ricemath-units-glue/blob/main/csharp/README.md)
describes each method in full.

Not in this language: converter ratio zero apply convertSlice

The C header has no prepared-converter function and no function for a list of values. Use `Convert` again for each value.

| `Product` | `a`, `b`: two units | a unit | Tells you the unit that you get when you multiply two units. Use it to build a new unit, for example force times length gives energy. |
| `Quotient` | `a`, `b`: two units | a unit | Tells you the unit that you get when you divide one unit by another. Use it for rates, for example metres divided by seconds gives a speed. |
| `Power` | `u`: a unit; `k`: a whole number | a unit | Tells you the unit that you get when you multiply a unit by itself several times. Use it for area (length squared) or volume (length cubed). |
| `Root` | `u`: a unit; `n`: a whole number | a unit | Tells you the unit whose power is the unit that you give. Use it to go back from an area unit to a length unit. |
| `FindUnit` | `symbol`: text | a unit | Finds the unit for one symbol, for example `km` or `psi`. Use it when you have a name from the user and you need the unit. |
| `FindPrefix` | `symbol`: text | a prefix with symbol, name and power of ten | Finds an SI prefix by its symbol, for example `k` or `m`. Use it when you need the power of ten and the name of the prefix. |
| `ParseUnit` | `text`: a unit expression | a unit | Reads a unit written as text, for example `kg*m/s^2` or `lbf/in^2`, and gives you the unit. Use it when a person types the unit. |
| `Convert` | `value`: a number in the unit `from`; `from`, `to`: units | a number in the unit `to` | Changes a number from one unit to another unit of the same kind. Use it for a single value, for example feet to metres or Fahrenheit to Celsius. |
| `ConvertExact` | `value`: an exact fraction in the unit `from`; `from`, `to`: units | an exact fraction in the unit `to` | Changes a number from one unit to another with no rounding error. Use it when you need the exact fraction as the answer. |
| `ConvertText` | `value`: a number in the unit `from`; `from`, `to`: unit texts | a number in the unit `to` | Changes a number from one unit text to another. Use it when both units come as text from a person, for example `"m"` and `"km"`. |
| `FactorValue` | `u`: a unit | a number: the factor to the SI unit | Gives you the number that you multiply by to change a unit to its SI unit. Use it when you want to show the scale of a unit, for example 0.0254 for the inch. |
| `Conversion` | `from`, `to`: units | a conversion rule with ratio, power of pi and zero | Tells you the exact rule to change one unit to another. Use it when you want to see the factor and the zero point, and not change a value yet. |
| `FormatBase` | `exponents`: a list of 7 whole numbers; `capacity`: the largest text size in bytes | text, for example `kg*m^-1*s^-2` | Writes a dimension as text in SI base units, for example `kg*m^-1*s^-2` for pressure. Use it to show a person what a unit is made of. |
| `SymbolOf` | `u`: a unit of the table | text: the symbol | Gives you the symbol of a unit from the table. Use it to find the name that you show for a unit that you computed. |
| `Arguments` | `krate`, `function`: names; `variant`: text | a list of argument rows, each with its unit | Lists the arguments of one function of another ricemath library, with the unit that its spec states for each. Use it to know which units that function expects. |
| `FindArgument` | `krate`, `function`, `variant`, `name`: text | one argument row, with its unit | Finds one argument of a function of another ricemath library by its name. Use it when you need the unit of one input. |
| `CheckArgument` | `argument`: an argument row; `unit`: a unit | a conversion rule from `unit` to the unit of the argument | Tells you if the unit of your value fits an argument, and how to convert it. Use it before you pass a value to a function of another library. |
| `CallBatch` | `func`: the id of a bulk function; `inputs`: one array of `Double` for each input; `outputs`: one array of `Double` for each result; `status`: an array of `Integer`, one for each row | 0, or a negative code of the C call | Runs a bulk function on a whole column with one call of the C library. Use it when you have many rows to convert. A bad row is NaN in each result, with its code in `status`. |
| `BulkFind` | `name`: text | the function id, or -1 | Finds the id of a bulk function from its name. Use it to get the id that `CallBatch` needs. |
| `BulkShape` | `func`: the id of a bulk function | the number of inputs plus 256 times the number of results, or -1 | Tells you how many inputs and results a bulk function has. Use it to size the arrays for `CallBatch`. |

Unavailable: `rm_unitsglue_convert_ratio` — the forms of this language come with its own task.

Unavailable: `rm_unitsglue_convert_i64` — the forms of this language come with its own task.

Unavailable: `rm_unitsglue_convert_text_ratio` — the forms of this language come with its own task.

Unavailable: `rm_unitsglue_convert_text_i64` — the forms of this language come with its own task.

Unavailable: `rm_unitsglue_call_batch_stats` — bulk statistics are offered in Rust and C only.

Unavailable: `rm_unitsglue_stats_merge` — bulk statistics are offered in Rust and C only.

Unavailable: `rm_unitsglue_convert_table` — It gives a record of several results; the single functions that it joins are in this language.

Unavailable: `rm_unitsglue_convert_table_f32` — It gives a record of several results; the single functions that it joins are in this language.

Unavailable: `rm_unitsglue_summary_init` — bulk statistics are offered in Rust and C only.

Unavailable: `rm_unitsglue_summary_merge` — bulk statistics are offered in Rust and C only.

Unavailable: `rm_unitsglue_summary_count` — bulk statistics are offered in Rust and C only.

Unavailable: `rm_unitsglue_summary_failed` — bulk statistics are offered in Rust and C only.

Unavailable: `rm_unitsglue_summary_mean` — bulk statistics are offered in Rust and C only.

Unavailable: `rm_unitsglue_summary_std_dev` — bulk statistics are offered in Rust and C only.

Unavailable: `rm_unitsglue_summary_min` — bulk statistics are offered in Rust and C only.

Unavailable: `rm_unitsglue_summary_max` — bulk statistics are offered in Rust and C only.

## Release notes

Version 0.1.2 adds the Visual Basic examples, tests and this page over the C# assembly. Use it from a checkout of the repository.

[Visual Basic source folder](https://github.com/ricemath/ricemath-units-glue/tree/main/vb)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
