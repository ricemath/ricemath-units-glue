# PHP: RiceMath\UnitsGlue

**Languages:** [Rust](https://github.com/ricemath/ricemath-units-glue/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-units-glue/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-units-glue/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-units-glue/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-units-glue/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-units-glue/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-units-glue/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-units-glue/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-units-glue/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-units-glue/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-units-glue/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-units-glue/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-units-glue/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-units-glue/blob/main/blood/README.md)

Convert engineering values between units. Read unit expressions such as `kg*m/s^2`.
Check that a value has the units a function expects. An incompatible unit raises an error.
The package calls the C library of this project through the PHP `ffi` extension.
It needs PHP 8.2 or later with `ext-ffi`, and no other package.

## Install

Build the C library, then copy the `php/` folder into your project and use a Composer path repository.
Put the C library in `php/lib/`, or set `RICEMATH_UNITS_GLUE_LIB` to its full path.

```sh
cargo build --offline --locked --release -p ricemath-units-glue-capi
cp target/release/libricemath_units_glue_capi.so php/lib/
```

Copy the folder `php/` to `packages/units-glue` in your project, then add it to your `composer.json`:

```json
{
    "repositories": [{"type": "path", "url": "packages/units-glue"}],
    "require": {"ricemath/units-glue": "*"}
}
```

Run `composer update ricemath/units-glue`. If you do not use Composer, `require` the file
`php/src/autoload.php`.

The package looks for the C library in this order: the variable `RICEMATH_UNITS_GLUE_LIB`, the folder
`php/lib/`, then the search path of the system. When it finds none, the error names each place that it tried.

### Web server

PHP turns off `ffi` for web requests by default: the setting `ffi.enable` is `preload`, and then FFI
works in the command line and in preloaded files only. To use the package in a web server (PHP-FPM or
Apache), set `ffi.enable=1` in the `php.ini` of the pool, or use preloading:

1. Make a header file. Its first lines are `#define FFI_SCOPE "ricemath_units_glue"` and
   `#define FFI_LIB "/full/path/to/libricemath_units_glue_capi.so"`. Then add the text of
   `php/src/declarations.h`.
2. Set `ffi.enable=preload` and set `opcache.preload` to a PHP file that calls `FFI::load('/path/to/that.h')`.

The package uses the loaded scope `ricemath_units_glue` when it exists. Preloading keeps the library
loaded for all requests. Set `ffi.enable=1` only on a server that you control: it lets PHP code call any native library.

## Example

This complete program is `php/examples/example.php`:

```php
<?php

declare(strict_types=1);

require __DIR__ . '/../src/autoload.php';

use RiceMath\UnitsGlue\UnitsGlue;
use RiceMath\UnitsGlue\UnitsGlueException;

echo sprintf('3 ft in m: %.4F', UnitsGlue::convertText(3.0, 'ft', 'm')), "\n";
echo sprintf('32 degF in degC: %.0F', UnitsGlue::convertText(32.0, 'degF', 'degC')), "\n";
try {
    UnitsGlue::convertText(1.0, 'm', 'kg');
} catch (UnitsGlueException $error) {
    echo 'Error: ', $error->kind->name, "\n";
}
```

It prints:

```text
3 ft in m: 0.9144
32 degF in degC: 0
Error: DIMENSION_MISMATCH
```

Run it from the folder `php/` with `php -d ffi.enable=1 examples/example.php`.

## Errors

A rejected input throws `RiceMath\UnitsGlue\UnitsGlueException`. Read `$error->kind` to get the kind. It is a
case of the enum `ErrorKind`, for example `DIMENSION_MISMATCH`, `UNKNOWN_UNIT` or `SYNTAX`.
The fields `errorCode`, `set`, `expected`, `found`, `index`, `expectedValue`, `foundValue`, `field` and
`reason` hold the error detail of the C library. The field `field` names the argument that failed.
When the C library does not load, the kind is `LOAD_FAILED` and `reason` names each place that was tried.
A failure leaves the process usable.

## Functions

All functions are static methods of the class `RiceMath\UnitsGlue\UnitsGlue`. Results are readonly objects.
A unit that you make with `findUnitF32` or `parseUnitF32` has `single` set, and every function that takes it uses the
single precision form of the C library. The functions that take only text have a second function with the suffix `F32`,
for example `convertTextF32`. The `F32` form shares the line of its function.
The functions `errorKind`, `errorKindName` and `version` read the code of an error and the library version.

Not in this language: converter ratio zero apply

The C header has no prepared-converter function. Use `convert` again for a fixed pair of units.

The bulk functions have no PHP function: bulk calls are offered in Rust, C and Python only.

Unavailable: `rm_unitsglue_call_batch` — bulk calls are offered in Rust, C and Python only.

Unavailable: `rm_unitsglue_bulk_find` — bulk calls are offered in Rust, C and Python only.

Unavailable: `rm_unitsglue_bulk_shape` — bulk calls are offered in Rust, C and Python only.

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
| `convertSlice` | `values`: an array of numbers in the unit `from`; `from`, `to`: units | none; the numbers are now in the unit `to` | Converts a whole list of numbers in place. Use it for a column of data. Either all numbers change or none changes. |
| `factorValue` | `u`: a unit | a number: the factor to the SI unit | Gives you the number that you multiply by to change a unit to its SI unit. Use it when you want to show the scale of a unit, for example 0.0254 for the inch. |
| `conversion` | `from`, `to`: units | a conversion rule with ratio, power of pi and zero | Tells you the exact rule to change one unit to another. Use it when you want to see the factor and the zero point, and not change a value yet. |
| `formatBase` | `d`: a list of 7 exponents; `capacity`: the largest text size in bytes | text, for example `kg*m^-1*s^-2` | Writes a dimension as text in SI base units, for example `kg*m^-1*s^-2` for pressure. Use it to show a person what a unit is made of. |
| `symbolOf` | `u`: a unit of the table | text: the symbol | Gives you the symbol of a unit from the table. Use it to find the name that you show for a unit that you computed. |
| `arguments` | `krate`, `function`: names; `variant`: text, empty by default | a list of argument rows, each with its unit | Lists the arguments of one function of another ricemath library, with the unit that its spec states for each. Use it to know which units that function expects. |
| `findArgument` | `krate`, `function`, `variant`, `name`: text | one argument row, with its unit | Finds one argument of a function of another ricemath library by its name. Use it when you need the unit of one input. |
| `checkArgument` | `argument`: an argument row; `unit`: a unit | a conversion rule from `unit` to the unit of the argument | Tells you if the unit of your value fits an argument, and how to convert it. Use it before you pass a value to a function of another library. |

## Release notes

Version 0.1.2 adds the PHP package over the C library. Use it from a checkout of the repository.

[PHP source folder](https://github.com/ricemath/ricemath-units-glue/tree/main/php)

Unavailable: `rm_unitsglue_convert_ratio` — the forms of this language come with its own task.

Unavailable: `rm_unitsglue_convert_i64` — the forms of this language come with its own task.

Unavailable: `rm_unitsglue_convert_text_ratio` — the forms of this language come with its own task.

Unavailable: `rm_unitsglue_convert_text_i64` — the forms of this language come with its own task.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
