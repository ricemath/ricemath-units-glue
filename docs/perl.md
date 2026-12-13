# Math::RiceMath::UnitsGlue, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-units-glue/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-units-glue/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-units-glue/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-units-glue/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#vb)

`Math::RiceMath::UnitsGlue` is the Perl module of the library `ricemath-units-glue`. Here is what the library does, in plain words:

Numbers in engineering have units: metres, feet, pounds, pascals, degrees. A mistake with a unit can ruin a result. This library helps you to avoid that mistake.
It knows many units and how they relate to each other. You give it a number and two units, and it gives you the number in the second unit.
It also refuses a conversion that makes no sense, for example feet into kilograms.
Programmers use it in their own tools, for example in a calculator for roof frames or for air conditioning.
Example: you have a pressure of 30 psi (pounds of force on each square inch). The library tells you that this is about 206 843 pascals. It will not turn 30 psi into metres.

The module is pure Perl. It needs no compiler, no shared library and no XS code.

## Install

The module is not on CPAN. It is not in any package registry. Use it from a checkout of the repository:

```sh
git clone https://github.com/ricemath/ricemath-units-glue
cd ricemath-units-glue
perl -Iperl/lib perl/examples/example.pl
```

- Perl version: 5.20 or later.
- Platforms: any platform that runs Perl 5.20 or later.
- Dependencies: only Perl core modules (for example `Math::BigInt`). `Test2::V0` is only for the tests.
- There is no build step. Add `perl/lib` to the module search path of your program: use `-Iperl/lib` or set `PERL5LIB=perl/lib`.
- The module reads its unit tables from the files `src/generated/units.rs` and `src/generated/signatures.rs` of the checkout. Keep the layout of the repository as it is.
- Import line: `use Math::RiceMath::UnitsGlue qw(convert_text);`. Nothing is exported by default. Name each function that you need.
- The version is in `$Math::RiceMath::UnitsGlue::VERSION`.

## Quick start

This program gets results: a lookup, algebra, an exact conversion, a temperature conversion and a text for a dimension. At the end it makes an error on purpose (`root` with the value 0) and catches it with `eval`.

```perl
package main;

use strict;
use warnings;
use Scalar::Util              qw(blessed);
use Carp                      qw(croak);
use Math::RiceMath::UnitsGlue qw(find_unit power convert_exact Rational convert_text
    parse_unit format_base root);

my $foot = find_unit('ft');
printf "foot factor: %.8g\n",        $foot->value;
printf "square foot factor: %.8g\n", power( $foot, 2 )->value;
my $exact = convert_exact( Rational->from_int(3), $foot, find_unit('m') );
printf "3 ft in m (exact): %s\n",       $exact->to_string;
printf "32 degF in degC (f32): %.8g\n", convert_text( 32, 'degF', 'degC', 'f32' );
my $force  = parse_unit('kg*m/s^2');
my $buffer = "\0" x 32;
printf "force base: %s\n", format_base( $force->dimension, \$buffer );

my $ok    = eval { root( $foot, 0 ); 1 };
my $error = $@;
croak 'expected InvalidInput' if $ok;
if ( blessed($error) && $error->isa('Math::RiceMath::UnitsGlue::Error::InvalidInput') ) {
    printf "root error: %s field=%s reason=%s\n", $error->kind, $error->name, $error->reason;
}
else { croak $error; }

1;
```

<!-- expected output of perl/examples/example.pl -->
```text
foot factor: 0.3048
square foot factor: 0.09290304
3 ft in m (exact): 1143/1250
32 degF in degC (f32): 0
force base: kg*m*s^-2
root error: InvalidInput field=n reason=must be 1 or greater
```

## Functions

Operations are ordinary functions. Pass units as `Unit` objects (from `find_unit` or `parse_unit`). A failure throws an exception object: see the Errors section. The optional last argument `type` is `'f64'` (double precision, the default) or `'f32'` (single precision). There are no separate `_f32` function names. The examples below are complete programs, and each one shows its printed result.

| Function | Use |
|---|---|
| [`product`](#product) | Multiply two units. |
| [`quotient`](#quotient) | Divide one unit by another. |
| [`power`](#power) | Raise a unit to an integer power. |
| [`root`](#root) | Take an integer root of a unit. |
| [`factor_value`](#factor_value) | Get the factor of a unit as a float. |
| [`conversion`](#conversion) | Get the exact rule to change one unit to another. |
| [`find_unit`](#find_unit) | Look up a unit by symbol. |
| [`find_prefix`](#find_prefix) | Look up a prefix by symbol. |
| [`convert`](#convert) | Convert a number between two units. |
| [`convert_exact`](#convert_exact) | Convert a `Rational` value exactly. |
| [`format_base`](#format_base) | Write a dimension as text. |
| [`symbol_of`](#symbol_of) | Get the symbol of a unit of the table. |
| [`parse_unit`](#parse_unit) | Read a unit expression such as `kg*m/s^2`. |
| [`convert_text`](#convert_text) | Convert a number between two unit texts. |
| [`arguments`](#arguments) | List the arguments of a function of the signature table. |
| [`find_argument`](#find_argument) | Find one argument by name. |
| [`check_argument`](#check_argument) | Check a unit against an argument. |

Not in this language: converter, ratio, zero, apply, convert_slice. There is no batch port. To convert many values, call `convert` in a loop.

### `product`
- **In plain words:** Tells you the unit that you get when you multiply two units. Use it to build a new unit, for example force times length gives energy.
- **Call:** `product($a, $b)` after `use Math::RiceMath::UnitsGlue qw(product);`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$a` | `Unit` object | any | The first unit. | Not affine (not `degC`, not `degF`). |
  | `$b` | `Unit` object | any | The second unit. | Not affine. |

- **Result:** a `Unit` object. It is the product of the two units.
- **Errors:** `InvalidInput` when a unit is affine: use `delta_degC` or `delta_degF`. `NoValue` when an exponent does not fit in 32 bits, the factor is too large, or the power of pi is outside -4 to 4.
- **Example:**

  ```perl
  use Math::RiceMath::UnitsGlue qw(find_unit product);
  my $work = product( find_unit('lbf'), find_unit('ft') );
  printf "%.10g\n", $work->value;
  ```

  ```text
  ?
  ```

- **Method:** It adds the exponents of the dimensions and multiplies the factors, with exact fractions.

### `quotient`
- **In plain words:** Tells you the unit that you get when you divide one unit by another. Use it for rates, for example metres divided by seconds gives a speed.
- **Call:** `quotient($a, $b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$a` | `Unit` object | any | The unit to divide. | Not affine. |
  | `$b` | `Unit` object | any | The divisor unit. | Not affine. |

- **Result:** a `Unit` object. It is `$a` divided by `$b`.
- **Errors:** `InvalidInput` when a unit is affine. `NoValue` when an exponent does not fit in 32 bits, the factor is too large, or the power of pi is outside -4 to 4.
- **Example:**

  ```perl
  use Math::RiceMath::UnitsGlue qw(find_unit quotient);
  my $speed = quotient( find_unit('m'), find_unit('s') );
  printf "%.10g %s\n", $speed->value, $speed->is_affine ? 'affine' : 'linear';
  ```

  ```text
  ?
  ```

- **Method:** It subtracts the exponents of the dimensions and divides the factors, with exact fractions.

### `power`
- **In plain words:** Tells you the unit that you get when you multiply a unit by itself several times. Use it for area (length squared) or volume (length cubed).
- **Call:** `power($u, $k)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$u` | `Unit` object | any | The unit to raise. | Not affine. |
  | `$k` | integer | none | The exponent. | Positive, zero or negative. The result must stay inside the limits of the exponents. |

- **Result:** a `Unit` object. It is `$u` to the power `$k`.
- **Errors:** `InvalidInput` when `$u` is affine. `NoValue` when an exponent does not fit in 32 bits, the factor is too large, or the power of pi is outside -4 to 4.
- **Example:**

  ```perl
  use Math::RiceMath::UnitsGlue qw(find_unit power);
  printf "%.8g\n", power( find_unit('ft'), 2 )->value;
  ```

  ```text
  ?
  ```

- **Method:** It multiplies the exponents of the dimension by `$k` and raises the factor to the power `$k`, with exact fractions.

### `root`
- **In plain words:** Tells you the unit whose power is the unit that you give. Use it to go back from an area unit to a length unit.
- **Call:** `root($u, $n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$u` | `Unit` object | any | The unit to take the root of. | Not affine. |
  | `$n` | integer | none | The root: 2 is a square root. | 1 or more. |

- **Result:** a `Unit` object. Its `$n`-th power is `$u`.
- **Errors:** `InvalidInput` when `$u` is affine, `$n` is less than 1, or the root is not exact (an exponent or the power of pi is not a multiple of `$n`, or the factor has no exact root). Choose a unit that has an exact root.
- **Example:**

  ```perl
  use Math::RiceMath::UnitsGlue qw(find_unit power root);
  my $area = power( find_unit('ft'), 2 );
  printf "%.8g\n", root( $area, 2 )->value;
  ```

  ```text
  ?
  ```

- **Method:** It divides the exponents by `$n` and takes the exact root of the factor.

### `factor_value`
- **In plain words:** Gives you the number that you multiply by to change a unit to its SI unit. Use it when you want to show the scale of a unit, for example 0.0254 for the inch.
- **Call:** `factor_value($u, $type)`. `$type` is optional: `'f64'` (default) or `'f32'`. The `'f32'` form gives the single-precision (32-bit) result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$u` | `Unit` object | any | The unit. | None. |
  | `$type` | text | none | `'f64'` or `'f32'`. | Optional. |

- **Result:** a Perl number. It is the factor to multiply by to get the SI unit, rounded once to the type.
- **Errors:** `NoValue` when the factor or the power of pi is outside the range of the type, or too small to be a normal number (for `'f32'`, below about 1.18e-38).
- **Example:**

  ```perl
  use Math::RiceMath::UnitsGlue qw(find_unit factor_value);
  my $inch = find_unit('in');
  printf "%.10g %.10g\n", factor_value($inch), factor_value( $inch, 'f32' );
  ```

  ```text
  ?
  ```

- **Method:** It rounds the exact fraction once to the number type.

### `conversion`
- **In plain words:** Tells you the exact rule to change one unit to another. Use it when you want to see the factor and the zero point, and not change a value yet.
- **Call:** `conversion($from, $to)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$from` | `Unit` object | any | The unit to convert from. | Same dimension as `$to`. Affine units are allowed. |
  | `$to` | `Unit` object | any | The unit to convert to. | Same dimension as `$from`. |

- **Result:** a `Conversion` object with the methods `ratio`, `zero` (both `Rational` objects) and `pi` (integer). A source value `v` becomes `(v - zero) * ratio * pi**pi`.
- **Errors:** `DimensionMismatch` when the dimensions differ: pick units of the same kind. `NoValue` when a part is too large, or the powers of pi differ and one unit is affine.
- **Example:**

  ```perl
  use Math::RiceMath::UnitsGlue qw(find_unit conversion);
  my $rule = conversion( find_unit('degF'), find_unit('degC') );
  printf "ratio %s, zero %s\n", $rule->ratio->to_string, $rule->zero->to_string;
  ```

  ```text
  ?
  ```

- **Method:** It divides the factors of the two units and finds the zero point with exact fractions.

### `find_unit`
- **In plain words:** Finds the unit for one symbol, for example `km` or `psi`. Use it when you have a name from the user and you need the unit.
- **Call:** `find_unit($symbol)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$symbol` | text | none | One unit symbol, with an SI prefix or without. | Capital letters count. Not empty. |

- **Result:** a `Unit` object. Its `value` method gives the factor as a number.
- **Errors:** `UnknownUnit` when the symbol is empty or unknown: check the spelling. `PrefixNotAllowed` when a prefix stands before a unit that takes no prefix, for example `kft`: remove the prefix. `NoValue` when the factor of the prefixed unit is too large.
- **Example:**

  ```perl
  use Math::RiceMath::UnitsGlue qw(find_unit);
  printf "%.10g\n", find_unit('km')->value;
  ```

  ```text
  ?
  ```

- **Method:** It looks for the whole symbol in the unit table first, and then tries each prefix before a table symbol.

### `find_prefix`
- **In plain words:** Finds an SI prefix by its symbol, for example `k` or `m`. Use it when you need the power of ten and the name of the prefix.
- **Call:** `find_prefix($symbol)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$symbol` | text | none | The prefix symbol. | It must match the whole symbol. |

- **Result:** a `Prefix` object with the methods `symbol`, `name` and `exponent` (the power of ten).
- **Errors:** `UnknownUnit` when the symbol is empty or not in the prefix table: check the spelling.
- **Example:**

  ```perl
  use Math::RiceMath::UnitsGlue qw(find_prefix);
  my $prefix = find_prefix('k');
  printf "%s %d\n", $prefix->name, $prefix->exponent;
  ```

  ```text
  ?
  ```

- **Method:** It looks for the exact symbol in the prefix table.

### `convert`
- **In plain words:** Changes a number from one unit to another unit of the same kind. Use it for a single value, for example feet to metres or Fahrenheit to Celsius.
- **Call:** `convert($value, $from, $to, $type)`. `$type` is optional: `'f64'` (default) or `'f32'`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$value` | number | `$from` | The number to convert. | Finite. |
  | `$from` | `Unit` object | none | The unit of `$value`. | Same dimension as `$to`. |
  | `$to` | `Unit` object | none | The unit of the result. | Same dimension as `$from`. |
  | `$type` | text | none | `'f64'` or `'f32'`. | Optional. |

- **Result:** a Perl number. It is the value in the unit `$to`.
- **Errors:** `InvalidInput` when `$value` is not a finite number. `DimensionMismatch` when the dimensions differ: pick units of the same kind. `NoValue` when the factor or the result is too large or too small for the type.
- **Example:**

  ```perl
  use Math::RiceMath::UnitsGlue qw(find_unit convert);
  printf "%.10g\n", convert( 30, find_unit('psi'), find_unit('Pa') );
  ```

  ```text
  ?
  ```

- **Method:** It subtracts the zero point and multiplies by the conversion factor, which the library first computes exactly.

### `convert_exact`
- **In plain words:** Changes a number from one unit to another with no rounding error. Use it when you need the exact fraction as the answer.
- **Call:** `convert_exact($value, $from, $to)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$value` | `Rational` object | `$from` | The number as an exact fraction. Make it with `Rational->new($num, $den)` or `Rational->from_int($n)`. | Magnitude of numerator and denominator at most `2**127 - 1`. Pass large integers as strings. |
  | `$from` | `Unit` object | none | The unit of `$value`. | Same dimension as `$to`; no difference in the power of pi. |
  | `$to` | `Unit` object | none | The unit of the result. | Same dimension as `$from`. |

- **Result:** a `Rational` object. Its `to_string` method gives `num/den`.
- **Errors:** `DimensionMismatch` when the dimensions differ. `NoValue` when a step needs a number that is too large, or the conversion includes pi (for example degrees to radians): use `convert` for that case.
- **Example:**

  ```perl
  use Math::RiceMath::UnitsGlue qw(find_unit convert_exact Rational);
  my $three = Rational->from_int(3);
  print convert_exact( $three, find_unit('ft'), find_unit('m') )->to_string, "\n";
  ```

  ```text
  ?
  ```

- **Method:** It subtracts the zero point and multiplies by the exact conversion factor.

### `format_base`
- **In plain words:** Writes a dimension as text in SI base units, for example `kg*m^-1*s^-2` for pressure. Use it to show a person what a unit is made of.
- **Call:** `format_base($dimension, \$buffer)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$dimension` | `Dimension` object | none | The dimension. Get it with `$unit->dimension`. | None. |
  | `$buffer` | reference to a scalar | none | A scalar that you own. The function writes the text at its start. | Long enough for the text, for example `"\0" x 64`. |

- **Result:** the text. A dimension with no exponents gives `1`. The function also writes the text into the start of the buffer and keeps the other bytes.
- **Errors:** `InvalidInput` with `name` equal to `buf` when the buffer is too short. Give a longer buffer.
- **Example:**

  ```perl
  use Math::RiceMath::UnitsGlue qw(parse_unit format_base);
  my $buffer = "\0" x 32;
  print format_base( parse_unit('Pa')->dimension, \$buffer ), "\n";
  ```

  ```text
  ?
  ```

- **Method:** It writes the SI base symbols that have an exponent, joined by `*`, with `^` and the exponent when it is not 1.

### `symbol_of`
- **In plain words:** Gives you the symbol of a unit from the table. Use it to find the name that you show for a unit that you computed.
- **Call:** `symbol_of($u)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$u` | `Unit` object | any | The unit. | It must be equal to a unit of the table. |

- **Result:** the first symbol of the table that matches, as text.
- **Errors:** `InvalidInput` when no unit in the table is equal to `$u`. Show the unit in another way, for example with `format_base`.
- **Example:**

  ```perl
  use Math::RiceMath::UnitsGlue qw(find_unit symbol_of);
  print symbol_of( find_unit('L') ), "\n";
  ```

  ```text
  ?
  ```

- **Method:** It returns the first table row that equals the unit in dimension, factor, power of pi and offset.

### `parse_unit`
- **In plain words:** Reads a unit written as text, for example `kg*m/s^2` or `lbf/in^2`, and gives you the unit. Use it when a person types the unit.
- **Call:** `parse_unit($text)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$text` | text | none | The unit text. It can use `*`, `/`, `^`, brackets and ASCII spaces. | Exponent: signed whole number, size at most 99. Brackets: at most 8 levels. Use `degC` and `degF` alone. |

- **Result:** a `Unit` object.
- **Errors:** `Syntax` when the text breaks the rules of unit text (read `position` and `reason`). `UnknownUnit` when a symbol is unknown. `PrefixNotAllowed` when a prefix is not allowed. `AffineInCompound` when `degC` or `degF` is part of a longer formula: use `delta_degC` or `delta_degF`. `NoValue` when the exact value is too large.
- **Example:**

  ```perl
  use Math::RiceMath::UnitsGlue qw(parse_unit);
  my $pressure = parse_unit('lbf/in^2');
  printf "%.10g\n", $pressure->value;
  ```

  ```text
  ?
  ```

- **Method:** It reads the text from left to right, finds each symbol with `find_unit`, and combines the units as it goes.

### `convert_text`
- **In plain words:** Changes a number from one unit text to another. Use it when both units come as text from a person, for example `"m"` and `"km"`.
- **Call:** `convert_text($value, $from, $to, $type)`. `$type` is optional: `'f64'` (default) or `'f32'`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$value` | number | `$from` | The number to convert. | Finite. |
  | `$from` | text | none | The unit text of `$value`. | As for `parse_unit`. |
  | `$to` | text | none | The unit text of the result. | As for `parse_unit`. |
  | `$type` | text | none | `'f64'` or `'f32'`. | Optional. |

- **Result:** a Perl number. It is the value in the unit `$to`.
- **Errors:** `InvalidInput` when `$value` is not finite. The errors of `parse_unit` when a text is not a valid unit. The errors of `convert` when the conversion fails.
- **Example:**

  ```perl
  use Math::RiceMath::UnitsGlue qw(convert_text);
  print convert_text( 100, 'degC', 'degF' ), "\n";
  ```

  ```text
  ?
  ```

- **Method:** It reads both texts with `parse_unit` and then calls `convert`.

### `arguments`
- **In plain words:** Lists the arguments of one function of another ricemath library, with the unit that its spec states for each. Use it to know which units that function expects.
- **Call:** `arguments($krate, $function, $variant)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$krate` | text | none | The package name of the library, for example `ricemath-psychro`. | Capital letters and spaces count. |
  | `$function` | text | none | The function name. | As above. |
  | `$variant` | text | none | The variant, for example `si` or `ip`. | As above. |

- **Result:** a reference to an array of `Argument` objects. Each one has the methods `krate`, `function`, `variant`, `role`, `name`, `stated` (the unit as the spec states it), `expression` and `unit`.
- **Errors:** `InvalidInput` when the package, the function or the variant is not in the table. Its `name` field says which one. Correct that name.
- **Example:**

  ```perl
  use Math::RiceMath::UnitsGlue qw(arguments);
  for my $arg ( @{ arguments( 'ricemath-psychro', 'calc_from_rel_hum', 'si' ) } ) {
      printf "%s %s %s\n", $arg->role->name, $arg->name, $arg->stated;
  }
  ```

  ```text
  ?
  ```

- **Method:** It looks for the package, the function and the variant in the table, in this order.

### `find_argument`
- **In plain words:** Finds one argument of a function of another ricemath library by its name. Use it when you need the unit of one input.
- **Call:** `find_argument($krate, $function, $variant, $name)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$krate`, `$function`, `$variant` | text | none | As for `arguments`. | As for `arguments`. |
  | `$name` | text | none | The argument name. | It must exist in the function. |

- **Result:** an `Argument` object, with its stated unit.
- **Errors:** `InvalidInput` when the package, the function or the variant is not in the table, or the function has no argument with that name. Its `name` field says which one.
- **Example:**

  ```perl
  use Math::RiceMath::UnitsGlue qw(find_argument);
  my $arg = find_argument( 'ricemath-psychro', 'calc_from_rel_hum', 'si', 't_dry_bulb' );
  printf "%s %s\n", $arg->name, $arg->stated;
  ```

  ```text
  ?
  ```

- **Method:** It calls `arguments` and takes the first argument with that name.

### `check_argument`
- **In plain words:** Tells you if the unit of your value fits an argument, and how to convert it. Use it before you pass a value to a function of another library.
- **Call:** `check_argument($argument, $unit)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `$argument` | `Argument` object | none | One argument from `arguments` or `find_argument`. | None. |
  | `$unit` | `Unit` object | any | The unit of your value. | Same dimension as the argument. |

- **Result:** a `Conversion` object: the exact rule to change your unit to the unit of the argument.
- **Errors:** `DimensionMismatch` when the dimensions differ: your value is of another kind. `NoValue` when a part of the rule is too large.
- **Example:**

  ```perl
  use Math::RiceMath::UnitsGlue qw(find_argument find_unit check_argument);
  my $arg  = find_argument( 'ricemath-psychro', 'calc_from_rel_hum', 'si', 't_dry_bulb' );
  my $rule = check_argument( $arg, find_unit('degF') );
  printf "ratio %s, zero %s\n", $rule->ratio->to_string, $rule->zero->to_string;
  ```

  ```text
  ?
  ```

- **Method:** It calls `conversion` from your unit to the unit of the argument.

## Errors

A failed call throws an object of a class under `Math::RiceMath::UnitsGlue::Error::`. Catch it with `eval`. Save `$@` at once, check it with `blessed` and `isa`, and then read its fields. The object turns into text (its `message`) when you print it. A field that does not apply gives `undef`.

```perl
use Scalar::Util qw(blessed);
use Math::RiceMath::UnitsGlue qw(parse_unit);

my $ok    = eval { parse_unit('furlong'); 1 };
my $error = $@;
if ( !$ok && blessed($error) && $error->isa('Math::RiceMath::UnitsGlue::Error::UnknownUnit') ) {
    printf "%s at byte %d\n", $error->kind, $error->position;
}
```

```text
?
```

| Class (after `Math::RiceMath::UnitsGlue::Error::`) | Fields | Cause |
|---|---|---|
| `InvalidInput` | `name`, `reason` | Invalid value, affine algebra, inexact root, missing signature, short buffer or unmatched symbol. |
| `Syntax` | `position`, `reason` | Invalid expression, exponent or nesting too large. |
| `UnknownUnit` | `position` | Unknown symbol or prefix. |
| `PrefixNotAllowed` | `position` | A prefix on a unit that refuses it. |
| `AffineInCompound` | `position` | An absolute temperature inside an expression. |
| `DimensionMismatch` | `from`, `to` (`Dimension` objects) | The two units have different dimensions. |
| `NoValue` | `reason` | Integer overflow, pi limit or a result that cannot be shown. |

Every error has `kind` (the class name after the prefix), `name`, `reason`, `position`, `from`, `to` and `message`. Positions are zero-based UTF-8 byte offsets (counted in bytes, not characters). The constructors of `Kind` and `Role` throw plain text exceptions for an unknown name. A failure to read a table file also throws plain text.

## Number types

Nothing is exported by default. The names below return the class name, so you can call a constructor, for example `Rational->new(3, 2)`.

| Type-name function | Arguments | Result and class interface |
|---|---|---|
| `Error` | None | Error class name; typed subclasses described above |
| `Dimension` | None | Dimension class name; seven SI exponents |
| `Rational` | None | Rational class name; reduced exact fraction |
| `Unit` | None | Unit class name; dimension, factor, pi power, offset, value |
| `Conversion` | None | Conversion class name; ratio, pi power and source zero point |
| `UnitDef` | None | UnitDef class name; symbol, name, kind, prefixable, unit |
| `Prefix` | None | Prefix class name; symbol, name, exponent |
| `Argument` | None | Argument class name; krate, function, variant, role, name, stated, expression, unit |
| `Kind` | None | Kind class name; SiBase, SiDerived, SiAccepted, Customary or Temperature |
| `Role` | None | Role class name; Input or Output |

- Precision: `'f64'` is double precision, `'f32'` is single precision. Both give Perl numbers. Inputs must be finite. A conversion factor that is not zero must be a normal number in the chosen precision.
- `Rational` is an exact fraction with a positive denominator. Its numerator and denominator are at most `2**127 - 1` in size. Pass large integers as strings, so Perl does not round them first. Methods: `numer`, `denom`, `to_string`, `is_zero`, `is_positive`, `checked_mul`, `checked_div`, `checked_sub`, `checked_powi`, `recip`, `to_f64`, `to_f32`.
- `Dimension` holds seven whole-number exponents in the order kg, m, s, A, K, mol, cd. `Dimension->new(m,l,t,i,theta,n,j)` makes one. Named dimensions: `DIMENSIONLESS`, `MASS`, `LENGTH`, `TIME`, `CURRENT`, `TEMPERATURE`, `AMOUNT`, `LUMINOUS_INTENSITY`, `AREA`, `VOLUME`, `SPEED`, `FORCE`, `PRESSURE`, `ENERGY`, `POWER`. Methods: `is_dimensionless`, `mul`, `div`, `powi`, `pow_ratio`.
- `Unit` maps a value to SI as `(v + offset) * factor * pi**pi`. Methods: `dimension`, `factor`, `pi`, `offset`, `value`, `is_affine`. An affine unit has an offset that is not zero (`degC`, `degF`).
- `Conversion` maps a source value as `(value - zero) * ratio * pi**pi`.

## Accuracy

The Perl tests replay the reference results of the Rust library. They compare each Perl result with a result that was computed with exact fractions or with high-precision numbers, and with values from `scipy.constants`. Each Perl result is inside the limit of its row. Exact functions (`product`, `quotient`, `power`, `root`, `conversion`, `convert_exact`, `format_base`, `symbol_of`) have an error of 0 in the report.

The largest error of a float result is 1.299. This number is in units of `eps * scale + tiny`, where `eps` is the rounding step of the float type. It is not a relative error.

## Release notes

Newest first. This list holds only what a user of Perl can see. The [full release notes](https://github.com/ricemath/ricemath-units-glue/blob/main/CHANGELOG.md) list all changes.

- **Not released yet.** The Perl module is in the repository, in no package registry. Use it from a checkout, as the Install section shows. It has 17 functions, the same as the Rust library.
- This page, with a plain-language section for each function.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-units-glue/issues).

## Technical notes

This section is for maintainers.

- The port is pure Perl. Exact arithmetic uses core `Math::BigInt`. Floating operations follow the Rust method, with explicit single-precision rounding for `'f32'`.
- The unit, prefix and signature tables come from `src/generated/units.rs` and `src/generated/signatures.rs` in the checkout. The dist tarball check verifies packaging only. The tarball alone does not supply those tables or the fixtures.
- The signature table holds only units that source specs state, today the `si` and `ip` rows of psychro. It checks units and does not run the named function.
- The parser accepts explicit `*`, `/`, `^` with signed integer exponents, brackets, `1` and ASCII spaces. Products and quotients are left associative. Exponent size is at most 99, nesting at most 8. Unit pi powers have magnitude at most 4, conversion pi powers at most 8. Symbols and prefixes are case sensitive; `u` and `µ` both mean micro. `K` and `degR` are linear.
- Dimension operations check the 32-bit limits.
- Run all checks from the repository root with `nice -n 10 tools/gate.sh`. The Perl steps are: `perl -c` for each file, `podchecker`, `perlcritic --profile perl/.perlcriticrc --severity 3`, `perltidy` compared with each source, and `prove -I perl/lib -r perl/t`. The gate reports a step as skipped when its tool is missing.
- A lint exception is written `## no critic (Policy::Name) -- reason`. No runtime dependency outside the Perl core is added.
- `perl/t/20-docs.t` compares the first program with `perl/examples/example.pl`, checks that each exported name has a row, and compares each output line. `perl/t/22-functions.t` runs each example of this page and compares its printed result with the block that follows it. `perl/t/21-dist.t` builds the dist from the MANIFEST in a temporary folder.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
