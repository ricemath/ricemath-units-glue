# PHP: RiceMath\UnitsGlue

**Languages:** [Rust](https://github.com/ricemath/ricemath-units-glue/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-units-glue/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-units-glue/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-units-glue/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-units-glue/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-units-glue/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-units-glue/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-units-glue/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-units-glue/blob/main/php/README.md) | [Swift (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-units-glue/blob/main/cobol/README.md)

Convert engineering values between units. Read unit expressions such as `kg*m/s^2`.
Check that a value has the units a function expects. An incompatible unit raises an exception.
The package calls the C library through the PHP extension FFI. It needs no other package.

## Install

Use PHP 8.2 or later with the extension `ffi` (Composer name `ext-ffi`) on a 64-bit system. The package is not in a package registry yet.
Install it from a checkout of this repository ([PHP source folder](https://github.com/ricemath/ricemath-units-glue/tree/main/php)):

1. Build the C library: `cargo build --release -p ricemath-units-glue-capi`.
2. Copy the `php/` folder into your project, for example to `libs/units-glue`.
3. Add a Composer path repository to the `composer.json` of your project, then run `composer require ricemath/units-glue:*`:

```json
{
    "repositories": [{"type": "path", "url": "libs/units-glue"}],
    "require": {"ricemath/units-glue": "*"}
}
```

The loader looks for the C library in this order:

1. The file named by the environment variable `RICEMATH_UNITS_GLUE_LIB`.
2. The folder `lib/` of the package (copy `libricemath_units_glue_capi.so` there).
3. The system search path of the operating system.

The file is `libricemath_units_glue_capi.so` on Linux, `libricemath_units_glue_capi.dylib` on macOS and
`ricemath_units_glue_capi.dll` on Windows. When no place works, the exception names each place that it tried.

### FFI settings

PHP allows FFI only on the command line by default. For a command line program, set `ffi.enable` when you start PHP:

```sh
php -d ffi.enable=1 example.php
```

For a web server (PHP-FPM or Apache), `ffi.enable=preload` is the safe setting. Then PHP allows FFI only in
a file that the server loads at start with `opcache.preload`. Put the calls of the package into a preloaded file,
or load the package there, and set `ffi.enable=1` only when you accept that every script can use FFI.

## Example

Save this complete program as `example.php`. It needs the Composer autoloader (`vendor/autoload.php`) of your project.

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\UnitsGlue\UnitsGlue;
use RiceMath\UnitsGlue\UnitsGlueException;

printf("3 ft in m: %.4f\n", UnitsGlue::convertText(3.0, 'ft', 'm'));
printf("32 degF in degC: %.0f\n", UnitsGlue::convertText(32.0, 'degF', 'degC'));
try {
    UnitsGlue::convertText(1.0, 'm', 'kg');
} catch (UnitsGlueException $error) {
    echo 'Error: ', $error->kind->name, "\n";
}
```

Run it with the C library in place:

```sh
RICEMATH_UNITS_GLUE_LIB="$PWD/target/release/libricemath_units_glue_capi.so" php -d ffi.enable=1 example.php
```

Output:

```text
3 ft in m: 0.9144
32 degF in degC: 0
Error: DIMENSION_MISMATCH
```

## Errors

A rejected input throws `UnitsGlueException`. Read `$error->kind` to get the kind: a case of the enum `ErrorKind`,
for example `DIMENSION_MISMATCH`, `UNKNOWN_UNIT` or `SYNTAX`. The exception also has the fields of the C error
detail: `detailCode`, `set`, `expected`, `found`, `index`, `expectedValue`, `foundValue`, `field` and `reason`.
The field `set` shows which number fields are set: 1 for `expected`, 2 for `found`, 4 for `index`, 8 for
`expectedValue` and 16 for `foundValue`. A failure leaves the process usable.

## Functions

All functions are static methods of `UnitsGlue`. Results are readonly objects: `Unit`, `Rational`, `Conversion`,
`Prefix` and `Argument`. A whole number of 128 bits is an `I128` with two 64-bit parts; call `toDecimal()` to read it.
Each function with a `float` form has a second function with the suffix `F32`, for example `convertF32`.
It uses the single precision functions of the C library. The `F32` form shares the line of its function.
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

Version 0.1.2 adds the PHP package over the C library. Use it from a checkout of the repository.

[PHP source folder](https://github.com/ricemath/ricemath-units-glue/tree/main/php)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
