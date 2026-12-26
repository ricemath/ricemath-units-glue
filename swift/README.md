# Swift: RiceMathUnitsGlue

<<<<<<< HEAD:swift/README.md
**Languages:** [Rust](https://github.com/ricemath/ricemath-units-glue/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-units-glue/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-units-glue/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-units-glue/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-units-glue/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-units-glue/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-units-glue/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-units-glue/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#php) | [Swift](https://github.com/ricemath/ricemath-units-glue/blob/main/swift/README.md) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-units-glue/blob/main/cobol/README.md)
=======
**Languages:** [Rust](https://github.com/ricemath/ricemath-units-glue/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-units-glue/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-units-glue/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-units-glue/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-units-glue/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-units-glue/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-units-glue/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-units-glue/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-units-glue/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-units-glue/blob/main/php/README.md) | [Swift (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-units-glue/blob/main/cobol/README.md)
>>>>>>> origin/dev-001:kotlin/README.md

Convert engineering values between units. Read unit expressions such as `kg*m/s^2`.
Check that a value has the units a function expects. An incompatible unit throws an error.
The package calls the C library through a Swift system library target. It needs no other package.

## Install

Use Swift 6 on Linux (64-bit). The parts for iPhone and Mac are not in this release. The package is not in a package index yet.
Install it from a checkout of this repository ([Swift source folder](https://github.com/ricemath/ricemath-units-glue/tree/main/swift)):

1. Build the C library: `cargo build --release -p ricemath-units-glue-capi`.
2. Add a path dependency on the `swift/` folder to the `Package.swift` of your project:

```swift
dependencies: [
    .package(path: "libs/units-glue/swift"),
],
targets: [
    .executableTarget(name: "App", dependencies: [
        .product(name: "RiceMathUnitsGlue", package: "swift"),
    ]),
]
```

3. Tell the linker where the C library is, when you build and run:

```sh
swift build -Xlinker -L -Xlinker "$PWD/target/release" -Xlinker -rpath -Xlinker "$PWD/target/release"
```

The file is `libricemath_units_glue_capi.so`. The C header comes from the folder `capi/include` of the same checkout.

## Example

Save this complete program as `main.swift` in an executable target that depends on `RiceMathUnitsGlue`.

```swift
import Foundation
import RiceMathUnitsGlue

func show(_ label: String, _ value: Double) {
    print("\(label): \(String(format: "%.4f", value))")
}

do {
    show("3 ft in m", try UnitsGlue.convertText(3.0, from: "ft", to: "m"))
    show("32 degF in degC", try UnitsGlue.convertText(32.0, from: "degF", to: "degC"))
    _ = try UnitsGlue.convertText(1.0, from: "m", to: "kg")
} catch let error as UnitsGlueError {
    print("Error: \(error.kind)")
}
```

Output:

```text
3 ft in m: 0.9144
32 degF in degC: 0.0000
Error: dimensionMismatch
```

## Errors

A rejected input throws `UnitsGlueError`. Read `error.kind` to get the kind: a case of the enum `ErrorKind`,
for example `dimensionMismatch`, `unknownUnit` or `syntax`. The error also has the fields of the C error
detail: `code`, `set`, `expected`, `found`, `index`, `expectedValue`, `foundValue`, `field` and `reason`.
The field `set` shows which number fields are set: 1 for `expected`, 2 for `found`, 4 for `index`, 8 for
`expectedValue` and 16 for `foundValue`. A failure leaves the process usable.

## Functions

All functions are static functions of the enum `UnitsGlue`. Results are structs that you can send between threads:
`Unit`, `Rational`, `Conversion`, `Prefix` and `Argument`. A whole number of 128 bits is an `I128` with two 64-bit parts.
Each function with a `float` form has an overload for `Float` (`UnitF32`, `ArgumentF32`). The functions
`findUnit`, `findPrefix`, `parseUnit`, `formatBase`, `arguments` and `findArgument` have no `Float` value in their inputs,
so their `Float` form has the suffix `F32`, for example `findUnitF32`. The `Float` form shares the line of its function.
The functions `errorKind`, `errorKindName` and `version` read the code of an error and the library version.

Not in this language: converter ratio zero apply convertSlice

The C header has no prepared-converter function and no function for a list of values. Use `convert` again for each value.

The bulk functions have no Kotlin function: bulk calls are offered in Rust, C and Python only.

Unavailable: `rm_unitsglue_call_batch` — bulk calls are offered in Rust, C and Python only.

Unavailable: `rm_unitsglue_bulk_find` — bulk calls are offered in Rust, C and Python only.

Unavailable: `rm_unitsglue_bulk_shape` — bulk calls are offered in Rust, C and Python only.

| Function | Inputs, with units | Result, with unit | What it does |
|---|---|---|---|
| `product` | `a`, `b`: two units | a unit | Tells you the unit that you get when you multiply two units. Use it to build a new unit, for example force times length gives energy. |
| `quotient` | `a`, `b`: two units | a unit | Tells you the unit that you get when you divide one unit by another. Use it for rates, for example metres divided by seconds gives a speed. |
| `power` | `u`: a unit; `k`: a whole number | a unit | Tells you the unit that you get when you multiply a unit by itself several times. Use it for area (length squared) or volume (length cubed). |
| `root` | `u`: a unit; `n`: a whole number | a unit | Tells you the unit whose power is the unit that you give. Use it to go back from an area unit to a length unit. |
| `findUnit` | `symbol`: text | a unit | Finds the unit for one symbol, for example `km` or `psi`. Use it when you have a name from the user and you need the unit. |
| `findPrefix` | `symbol`: text | a prefix with symbol, name and power of ten | Finds an SI prefix by its symbol, for example `k` or `m`. Use it when you need the power of ten and the name of the prefix. |
| `parseUnit` | `text`: a unit expression | a unit | Reads a unit written as text, for example `kg*m/s^2` or `lbf/in^2`, and gives you the unit. Use it when a person types the unit. |
| `convert` | `value`: a number in the unit `from`; `from`, `to`: units | a number in the unit `to` | Changes a number from one unit to another unit of the same kind. Use it for a single value, for example feet to metres or Fahrenheit to Celsius. |
| `convertExact` | `value`: an exact fraction in the unit `from`; `from`, `to`: units | an exact fraction in the unit `to` | Changes a number from one unit to another with no rounding error. Use it when you need the exact fraction as the answer. |
| `convertText` | `value`: a number in the unit `from`; `from`, `to`: unit texts | a number in the unit `to` | Changes a number from one unit text to another. Use it when both units come as text from a person, for example `"m"` and `"km"`. |
| `factorValue` | `u`: a unit | a number: the factor to the SI unit | Gives you the number that you multiply by to change a unit to its SI unit. Use it when you want to show the scale of a unit, for example 0.0254 for the inch. |
| `conversion` | `from`, `to`: units | a conversion rule with ratio, power of pi and zero | Tells you the exact rule to change one unit to another. Use it when you want to see the factor and the zero point, and not change a value yet. |
| `formatBase` | `exponents`: a list of 7 whole numbers; `capacity`: the largest text size in bytes | text, for example `kg*m^-1*s^-2` | Writes a dimension as text in SI base units, for example `kg*m^-1*s^-2` for pressure. Use it to show a person what a unit is made of. |
| `symbolOf` | `u`: a unit of the table | text: the symbol | Gives you the symbol of a unit from the table. Use it to find the name that you show for a unit that you computed. |
| `arguments` | `krate`, `function`: names; `variant`: text | a list of argument rows, each with its unit | Lists the arguments of one function of another ricemath library, with the unit that its spec states for each. Use it to know which units that function expects. |
| `findArgument` | `krate`, `function`, `variant`, `name`: text | one argument row, with its unit | Finds one argument of a function of another ricemath library by its name. Use it when you need the unit of one input. |
| `checkArgument` | `argument`: an argument row; `unit`: a unit | a conversion rule from `unit` to the unit of the argument | Tells you if the unit of your value fits an argument, and how to convert it. Use it before you pass a value to a function of another library. |

## Release notes

Version 0.1.2 adds the Swift package over the C library. Use it from a checkout of the repository.

[Swift source folder](https://github.com/ricemath/ricemath-units-glue/tree/main/swift)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
