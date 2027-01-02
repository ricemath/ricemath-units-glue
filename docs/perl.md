# Perl guide for ricemath-units-glue

**Languages:** [Rust](https://github.com/ricemath/ricemath-units-glue/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-units-glue/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-units-glue/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-units-glue/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-units-glue/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-units-glue/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-units-glue/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-units-glue/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-units-glue/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-units-glue/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-units-glue/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-units-glue/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-units-glue/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-units-glue/blob/main/blood/README.md)

Numbers in engineering have units: metres, feet, pounds, pascals, degrees. A mistake with a unit can ruin a result. This library helps you to avoid that mistake.
It knows many units and how they relate to each other. You give it a number and two units, and it gives you the number in the second unit.
It also refuses a conversion that makes no sense, for example feet into kilograms.
Programmers use it in their own tools, for example in a calculator for roof frames or for air conditioning.
Example: you have a pressure of 30 psi (pounds of force on each square inch). The library tells you that this is about 206 843 pascals. It will not turn 30 psi into metres.

This page is for the Perl package `Math::RiceMath::UnitsGlue`. It is pure Perl. It needs no compiler.

## Install

Run this command:

```sh
cpanm Math::RiceMath::UnitsGlue
```

See the [MetaCPAN package page](https://metacpan.org/pod/Math::RiceMath::UnitsGlue). The package needs Perl 5.20 or later. It runs on every platform that has Perl. It uses only core Perl modules. Tests also need `Test2::V0`.

To use a source checkout, run this command from the repository root:

```sh
perl -Iperl/lib perl/examples/example.pl
```

For your own program, add `perl/lib` to the module search path (`-Iperl/lib` or `PERL5LIB=perl/lib`).

Then add this line to your program. Import only the functions that you need. The module exports nothing by default.

```perl
use Math::RiceMath::UnitsGlue qw(convert_text);
```

The version is in `$Math::RiceMath::UnitsGlue::VERSION`.

## Quick start

This program shows a lookup, unit algebra, an exact conversion, a temperature conversion and a base-unit text. It then catches an error. The output is below the program.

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

This short program catches an error. Save the error at once, then test its class:

```perl
use strict;
use warnings;
use Scalar::Util qw(blessed);
use Math::RiceMath::UnitsGlue qw(convert_text);

my $ok    = eval { convert_text( 1, 'm', 's' ); 1 };
my $error = $@;
if ( !$ok && blessed($error) && $error->isa('Math::RiceMath::UnitsGlue::Error::DimensionMismatch') ) {
    print 'cannot convert: ', $error->kind, "\n";
}
```

The program prints this output:

```text
cannot convert: DimensionMismatch
```

## Functions

Nothing is exported by default. The type argument is the optional word `'f64'` (default) or `'f32'`. There are no separate `_f32` function names.

| Function | What it does |
|---|---|
| [`product`](#product) | Tells you the unit that you get when you multiply two units |
| [`quotient`](#quotient) | Tells you the unit that you get when you divide one unit by another |
| [`power`](#power) | Tells you the unit that you get when you multiply a unit by itself several times |
| [`root`](#root) | Tells you the unit whose power is the unit that you give |
| [`find_unit`](#find_unit) | Finds the unit for one symbol, for example `km` or `psi` |
| [`find_prefix`](#find_prefix) | Finds an SI prefix by its symbol, for example `k` or `m` |
| [`parse_unit`](#parse_unit) | Reads a unit written as text, for example `kg*m/s^2` or `lbf/in^2`, and gives you the unit |
| [`convert`](#convert) | Changes a number from one unit to another unit of the same kind |
| [`convert_exact`](#convert_exact) | Changes a number from one unit to another with no rounding error |
| [`convert_text`](#convert_text) | Changes a number from one unit text to another |
| [`factor_value`](#factor_value) | Gives you the number that you multiply by to change a unit to its SI unit |
| [`conversion`](#conversion) | Tells you the exact rule to change one unit to another |
| [`format_base`](#format_base) | Writes a dimension as text in SI base units, for example `kg*m^-1*s^-2` for pressure |
| [`symbol_of`](#symbol_of) | Gives you the symbol of a unit from the table |
| [`arguments`](#arguments) | Lists the arguments of one function of another ricemath library, with the unit that its spec states for each |
| [`find_argument`](#find_argument) | Finds one argument of a function of another ricemath library by its name |
| [`check_argument`](#check_argument) | Tells you if the unit of your value fits an argument, and how to convert it |
| [`bulk_find`](#bulk_find) | Finds a bulk function id by its exact name. |
| [`bulk_shape`](#bulk_shape) | Gives the input and output counts of a bulk function. |
| [`call_batch`](#call_batch) | Runs one formula on columns of values. |
| [`call_batch_stats`](#call_batch_stats) | Runs columns and records statistics of the results in the same pass. |
| [`convert_table`](#convert_table) | Converts values with different source unit texts to one target unit. |
| [`summary_init`](#summary_init) | Makes an empty running summary. |
| [`summary_merge`](#summary_merge) | Adds one running summary to another. |
| [`stats_merge`](#stats_merge) | Adds matching sets of column statistics. |
| [`summary_count`](#summary_count) | Reads the number of good rows of a summary. |
| [`summary_failed`](#summary_failed) | Reads the number of failed rows of a summary. |
| [`summary_mean`](#summary_mean) | Reads the arithmetic mean of a summary. |
| [`summary_std_dev`](#summary_std_dev) | Reads the sample standard deviation of a summary. |
| [`summary_min`](#summary_min) | Reads the smallest result and its global row of a summary. |
| [`summary_max`](#summary_max) | Reads the largest result and its global row of a summary. |

### `product`

- **In plain words:** Tells you the unit that you get when you multiply two units. Use it to build a new unit, for example force times length gives energy.
- **Call:** `product($a, $b)`. Returns a new Unit.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| a | object | - | First unit. | Linear unit. |
| b | Unit | - | Second unit. | Linear unit. |

- **Result:** A Unit object. Its dimension is the sum of the two dimensions. Its factor is the product of the two factors.
- **Errors:**

| Error class (suffix) | Cause | How to fix |
|---|---|---|
| `InvalidInput` | A unit has a zero point (for example `degC`). | Use a linear unit, or `delta_degC`. |
| `NoValue` | An exponent or the factor is too large. | Use smaller units. |

- **Example:**

```perl
use Math::RiceMath::UnitsGlue qw(find_unit format_base product);
my $unit = product(find_unit('N'), find_unit('m'));
my $buffer = "\0" x 32;
print format_base($unit->dimension, \$buffer), "\n";
```

  It prints this output:

```text
kg*m^2*s^-2
```

- **Method:** The method adds the dimension exponents and multiplies the exact factors.

### `quotient`

- **In plain words:** Tells you the unit that you get when you divide one unit by another. Use it for rates, for example metres divided by seconds gives a speed.
- **Call:** `quotient($a, $b)`. Returns a new Unit.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| a | Unit | - | Unit on top. | Linear unit. |
| b | Unit | - | Unit below. | Linear unit. |

- **Result:** A Unit object. Its dimension is the first dimension minus the second.
- **Errors:**

| Error class (suffix) | Cause | How to fix |
|---|---|---|
| `InvalidInput` | A unit has a zero point. | Use a linear unit. |
| `NoValue` | An exponent or the factor is too large. | Use smaller units. |

- **Example:**

```perl
use Math::RiceMath::UnitsGlue qw(find_unit format_base quotient);
my $unit = quotient(find_unit('m'), find_unit('s'));
my $buffer = "\0" x 32;
print format_base($unit->dimension, \$buffer), "\n";
```

  It prints this output:

```text
m*s^-1
```

- **Method:** The method subtracts the dimension exponents and divides the exact factors.

### `power`

- **In plain words:** Tells you the unit that you get when you multiply a unit by itself several times. Use it for area (length squared) or volume (length cubed).
- **Call:** `power($u, $k)`. Returns a new Unit.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| u | Unit | - | The unit to raise. | Linear unit. |
| k | integer | - | The exponent. | A whole number. The result must fit the integer limits. |

- **Result:** A Unit object that is `$u` raised to `$k`.
- **Errors:**

| Error class (suffix) | Cause | How to fix |
|---|---|---|
| `InvalidInput` | `$u` has a zero point, or `$k` is not an integer. | Use a linear unit and a whole number. |
| `NoValue` | The result is too large. | Use a smaller exponent. |

- **Example:**

```perl
use Math::RiceMath::UnitsGlue qw(find_unit power);
printf "%.8g\n", power(find_unit('ft'), 2)->value;
```

  It prints this output:

```text
0.09290304
```

- **Method:** The method multiplies each dimension exponent by `k` and raises the exact factor to the power `k`.

### `root`

- **In plain words:** Tells you the unit whose power is the unit that you give. Use it to go back from an area unit to a length unit.
- **Call:** `root($u, $n)`. Returns a new Unit.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| u | Unit | - | The unit to take the root of. | Linear unit. |
| n | integer | - | The degree of the root. | At least 1. |

- **Result:** A Unit object whose `$n`-th power is `$u`.
- **Errors:**

| Error class (suffix) | Cause | How to fix |
|---|---|---|
| `InvalidInput` | `$n` is less than 1, the root is not exact, or `$u` has a zero point. | Use a degree of 1 or more, and a unit that has an exact root. |

- **Example:**

```perl
use Math::RiceMath::UnitsGlue qw(find_unit power root);
printf "%.8g\n", root(power(find_unit('ft'), 2), 2)->value;
```

  It prints this output:

```text
0.3048
```

- **Method:** The method divides each dimension exponent by `n` and takes the exact root of the factor. It fails if a root is not exact.

### `find_unit`

- **In plain words:** Finds the unit for one symbol, for example `km` or `psi`. Use it when you have a name from the user and you need the unit.
- **Call:** `find_unit($symbol)`. Returns a Unit.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| symbol | string | - | The unit symbol, with an optional prefix. | Case sensitive. Must be in the unit table. |

- **Result:** A Unit object. `->value` is the factor to SI.
- **Errors:**

| Error class (suffix) | Cause | How to fix |
|---|---|---|
| `UnknownUnit` | No unit has this symbol. | Check the spelling and the case. |
| `PrefixNotAllowed` | The unit does not take the prefix, for example `mkg`. | Remove the prefix. |

- **Example:**

```perl
use Math::RiceMath::UnitsGlue qw(find_unit);
printf "%.8g\n", find_unit('km')->value;
```

  It prints this output:

```text
1000
```

- **Method:** The method looks up the symbol in the unit table and then in the prefix table.

### `find_prefix`

- **In plain words:** Finds an SI prefix by its symbol, for example `k` or `m`. Use it when you need the power of ten and the name of the prefix.
- **Call:** `find_prefix($symbol)`. Returns a Prefix object.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| symbol | string | - | The prefix symbol, for example `k`. | Case sensitive. |

- **Result:** A Prefix object. Its fields are `symbol`, `name` and `exponent` (a power of ten).
- **Errors:**

| Error class (suffix) | Cause | How to fix |
|---|---|---|
| `UnknownUnit` | No prefix has this symbol. | Check the symbol. |

- **Example:**

```perl
use Math::RiceMath::UnitsGlue qw(find_prefix);
my $prefix = find_prefix('k');
print $prefix->name, ' ', $prefix->exponent, "\n";
```

  It prints this output:

```text
kilo 3
```

- **Method:** The method looks up the symbol in the prefix table.

### `parse_unit`

- **In plain words:** Reads a unit written as text, for example `kg*m/s^2` or `lbf/in^2`, and gives you the unit. Use it when a person types the unit.
- **Call:** `parse_unit($text)`. Returns a Unit.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| text | string | - | The unit text, for example `kg*m/s^2`. | Operators `*`, `/`, `^`, brackets and `1`. Exponent size at most 99. Nesting at most 8. |

- **Result:** A Unit object.
- **Errors:**

| Error class (suffix) | Cause | How to fix |
|---|---|---|
| `Syntax` | The text breaks the grammar or a limit. | Fix the text at `position`. |
| `UnknownUnit` | A symbol is not known. | Fix the symbol at `position`. |
| `PrefixNotAllowed` | A prefix is on a unit that refuses it. | Remove the prefix. |
| `AffineInCompound` | `degC` or `degF` is inside a compound. | Use `delta_degC` or `delta_degF`. |

- **Example:**

```perl
use Math::RiceMath::UnitsGlue qw(format_base parse_unit);
my $unit = parse_unit('lbf/in^2');
my $buffer = "\0" x 32;
print format_base($unit->dimension, \$buffer), "\n";
```

  It prints this output:

```text
kg*m^-1*s^-2
```

- **Method:** The method reads the text with a left-to-right grammar and combines the units with exact arithmetic.

### `convert`

- **In plain words:** Changes a number from one unit to another unit of the same kind. Use it for a single value, for example feet to metres or Fahrenheit to Celsius.
- **Call:** `convert($value, $from, $to, $type)`. Returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| value | number | `from` | The number to convert. | Finite. |
| from | Unit | - | Unit of the value. | Same dimension as `to`. |
| to | Unit | - | Unit of the result. | Same dimension as `from`. |
| type | string | - | Optional: `f64` (default) or `f32`. | Only these two words. |

- **Result:** A Perl number in the unit `to`.
- **Errors:**

| Error class (suffix) | Cause | How to fix |
|---|---|---|
| `InvalidInput` | The value is NaN or infinite. | Give a finite number. |
| `DimensionMismatch` | The units measure different things. | Use units of the same kind. Read `from` and `to`. |
| `NoValue` | The result does not fit. | Use a smaller value. |

- **Example:**

```perl
use Math::RiceMath::UnitsGlue qw(convert find_unit);
printf "%.8g\n", convert(30, find_unit('psi'), find_unit('Pa'));
```

  It prints this output:

```text
206842.72
```

- **Method:** The method computes `(value - zero) * ratio * pi**k` with the exact ratio from `conversion`.

### `convert_exact`

- **In plain words:** Changes a number from one unit to another with no rounding error. Use it when you need the exact fraction as the answer.
- **Call:** `convert_exact($value, $from, $to)`. Returns a Rational.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| value | Rational | `from` | The number to convert. | Numerator and denominator within 2**127 - 1. |
| from | Unit | - | Unit of the value. | Same dimension as `to`. |
| to | Unit | - | Unit of the result. | Same dimension as `from`. |

- **Result:** A Rational object. Use `to_string`, `numer` and `denom`.
- **Errors:**

| Error class (suffix) | Cause | How to fix |
|---|---|---|
| `NoValue` | The rule needs a power of pi, or a number is too large. | Use `convert`. |
| `DimensionMismatch` | The units measure different things. | Use units of the same kind. |

- **Example:**

```perl
use Math::RiceMath::UnitsGlue qw(Rational convert_exact find_unit);
my $result = convert_exact(Rational->new(5, 1), find_unit('in'), find_unit('mm'));
print $result->to_string, "\n";
```

  It prints this output:

```text
127/1
```

- **Method:** The method uses exact fractions with no rounding.

### `convert_text`

- **In plain words:** Changes a number from one unit text to another. Use it when both units come as text from a person, for example `"m"` and `"km"`.
- **Call:** `convert_text($value, $from, $to, $type)`. Returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| value | number | `from` | The number to convert. | Finite. |
| from | string | - | Unit text of the value. | Valid unit text. |
| to | string | - | Unit text of the result. | Valid unit text. |
| type | string | - | Optional: `f64` (default) or `f32`. | Only these two words. |

- **Result:** A Perl number in the unit `to`.
- **Errors:**

| Error class (suffix) | Cause | How to fix |
|---|---|---|
| `Syntax` | A unit text is not valid. | Fix the text. |
| `UnknownUnit` | A symbol is not known. | Fix the symbol. |
| `DimensionMismatch` | The units measure different things. | Use units of the same kind. |
| `InvalidInput` | The value is not finite. | Give a finite number. |

- **Example:**

```perl
use Math::RiceMath::UnitsGlue qw(convert_text);
printf "%.8g\n", convert_text(2.5, 'km', 'm');
```

  It prints this output:

```text
2500
```

- **Method:** The method parses both texts and then runs `convert`.

### `factor_value`

- **In plain words:** Gives you the number that you multiply by to change a unit to its SI unit. Use it when you want to show the scale of a unit, for example 0.0254 for the inch.
- **Call:** `factor_value($u, $type)`. Returns a number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| u | Unit | - | The unit. | Any unit. |
| type | string | - | Optional: `f64` (default) or `f32`. | Only these two words. |

- **Result:** A Perl number: the factor that changes the unit to SI.
- **Errors:**

| Error class (suffix) | Cause | How to fix |
|---|---|---|
| `InvalidInput` | The factor is not normal in the chosen precision. | Use `f64`. |

- **Example:**

```perl
use Math::RiceMath::UnitsGlue qw(factor_value find_unit);
printf "%.8g\n", factor_value(find_unit('in'));
```

  It prints this output:

```text
0.0254
```

- **Method:** The method rounds the exact factor to the chosen precision.

### `conversion`

- **In plain words:** Tells you the exact rule to change one unit to another. Use it when you want to see the factor and the zero point, and not change a value yet.
- **Call:** `conversion($from, $to)`. Returns a Conversion.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| from | Unit | - | Source unit. | Same dimension as `to`. |
| to | Unit | - | Target unit. | Same dimension as `from`. |

- **Result:** A Conversion object with `ratio` (Rational), `pi` (integer) and `zero` (Rational).
- **Errors:**

| Error class (suffix) | Cause | How to fix |
|---|---|---|
| `DimensionMismatch` | The units measure different things. | Use units of the same kind. |
| `NoValue` | A number is too large. | Use other units. |

- **Example:**

```perl
use Math::RiceMath::UnitsGlue qw(conversion find_unit);
my $rule = conversion(find_unit('degF'), find_unit('degC'));
print join(' ', $rule->ratio->to_string, $rule->pi, $rule->zero->to_string), "\n";
```

  It prints this output:

```text
5/9 0 32/1
```

- **Method:** The method divides the factors exactly and keeps the zero point of the source unit.

### `format_base`

- **In plain words:** Writes a dimension as text in SI base units, for example `kg*m^-1*s^-2` for pressure. Use it to show a person what a unit is made of.
- **Call:** `format_base($dimension, \$buffer)`. Returns text.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| dimension | Dimension | - | The dimension to write. | Any dimension. |
| buffer | scalar reference | bytes | A scalar with room for the text. | For example `"\0" x 64`. |

- **Result:** A string such as `kg*m^-1*s^-2`. The function also writes its prefix into the buffer.
- **Errors:**

| Error class (suffix) | Cause | How to fix |
|---|---|---|
| `InvalidInput` | The buffer is too short. | Use a longer buffer. |

- **Example:**

```perl
use Math::RiceMath::UnitsGlue qw(format_base parse_unit);
my $buffer = "\0" x 64;
print format_base(parse_unit('Pa')->dimension, \$buffer), "\n";
```

  It prints this output:

```text
kg*m^-1*s^-2
```

- **Method:** The method writes each non-zero SI base exponent in the order kg, m, s, A, K, mol, cd.

### `symbol_of`

- **In plain words:** Gives you the symbol of a unit from the table. Use it to find the name that you show for a unit that you computed.
- **Call:** `symbol_of($u)`. Returns text.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| u | Unit | - | A unit equal to a row of the table. | Must match a row exactly. |

- **Result:** The first matching symbol, as a string.
- **Errors:**

| Error class (suffix) | Cause | How to fix |
|---|---|---|
| `InvalidInput` | No row of the table equals the unit. | Use a unit from `find_unit`. |

- **Example:**

```perl
use Math::RiceMath::UnitsGlue qw(find_unit symbol_of);
print symbol_of(find_unit('ft')), "\n";
```

  It prints this output:

```text
ft
```

- **Method:** The method compares the unit with each row of the table.

### `arguments`

- **In plain words:** Lists the arguments of one function of another ricemath library, with the unit that its spec states for each. Use it to know which units that function expects.
- **Call:** `arguments($krate, $function, $variant)`. Returns an array reference.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| krate | string | - | Crate name, for example `ricemath-psychro`. | Exact name. |
| function | string | - | Function name. | Exact name. |
| variant | string | - | Variant, for example `si`. | Exact name. |

- **Result:** An array reference of Argument objects. Each has `name`, `role`, `stated`, `expression` and `unit`.
- **Errors:**

| Error class (suffix) | Cause | How to fix |
|---|---|---|
| `InvalidInput` | The names are not in the signature table. | Check the names. |

- **Example:**

```perl
use Math::RiceMath::UnitsGlue qw(arguments);
my $list = arguments('ricemath-psychro', 'calc_from_rel_hum', 'si');
print scalar(@{$list}), ' ', $list->[0]->name, "\n";
```

  It prints this output:

```text
10 t_dry_bulb
```

- **Method:** The method reads the signature table. It does not run the other function.

### `find_argument`

- **In plain words:** Finds one argument of a function of another ricemath library by its name. Use it when you need the unit of one input.
- **Call:** `find_argument($krate, $function, $variant, $name)`. Returns an Argument.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| krate | string | - | Crate name. | Exact name. |
| function | string | - | Function name. | Exact name. |
| variant | string | - | Variant. | Exact name. |
| name | string | - | Argument name. | Exact name. |

- **Result:** An Argument object.
- **Errors:**

| Error class (suffix) | Cause | How to fix |
|---|---|---|
| `InvalidInput` | The names are not in the signature table. | Check the names. |

- **Example:**

```perl
use Math::RiceMath::UnitsGlue qw(find_argument);
my $arg = find_argument('ricemath-psychro', 'calc_from_rel_hum', 'si', 't_dry_bulb');
print join(' ', $arg->name, $arg->role->name, $arg->stated), "\n";
```

  It prints this output:

```text
t_dry_bulb Input degC
```

- **Method:** The method finds one row in the signature table.

### `check_argument`

- **In plain words:** Tells you if the unit of your value fits an argument, and how to convert it. Use it before you pass a value to a function of another library.
- **Call:** `check_argument($argument, $unit)`. Returns a Conversion.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| argument | Argument | - | A row from `find_argument`. | - |
| unit | Unit | - | The unit of your value. | Same dimension as the stated unit. |

- **Result:** A Conversion object from your unit to the stated unit.
- **Errors:**

| Error class (suffix) | Cause | How to fix |
|---|---|---|
| `DimensionMismatch` | Your unit does not fit the argument. | Use a unit of the right kind. |

- **Example:**

```perl
use Math::RiceMath::UnitsGlue qw(check_argument find_argument find_unit);
my $arg  = find_argument('ricemath-psychro', 'calc_from_rel_hum', 'si', 't_dry_bulb');
my $rule = check_argument($arg, find_unit('degF'));
print join(' ', $rule->ratio->to_string, $rule->zero->to_string), "\n";
```

  It prints this output:

```text
5/9 32/1
```

- **Method:** The method calls `conversion` from your unit to the stated unit.

Not in this language: converter, convert_slice

### `bulk_find`

- **In plain words:** Finds a bulk function id by its exact name.
- **Call:** `bulk_find($name)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| name | string | - | Function name. | convert, convert_u or factor_value. |

- **Result:** The id 0, 1 or 2; -1 for an unknown name.
- **Errors:** No exception; an unknown name returns -1.
- **Example:** `bulk_find('convert')`.
- **Method:** Looks up the three bulk table names.

### `bulk_shape`

- **In plain words:** Gives the input and output counts of a bulk function.
- **Call:** `bulk_shape($id)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| id | integer | - | Bulk function id. | 0, 1 or 2. |

- **Result:** The input count plus 256 times the output count; -1 for an unknown id.
- **Errors:** No exception; an unknown id returns -1.
- **Example:** `bulk_shape(0)`.
- **Method:** Reads the bulk table shape. Shapes are 259, 516 and 257.

### `call_batch`

- **In plain words:** Runs one formula on columns of values.
- **Call:** `call_batch($id, $inputs, $outputs, $status)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| id | integer | - | Function id. | 0 to 2. |
| inputs | array reference | - | Input columns. | Each column has one element or the row count. |
| outputs | array reference | - | Result columns. | Each column has the row count. |
| status | array reference | - | One code per row. | Its length determines the row count. |

- **Result:** Writes output columns and row statuses; returns no value. Failed rows have NaN results.
- **Errors:** InvalidInput for a bad call, before anything is written. Row status: 0 success, 1 invalid input, 2 dimension mismatch, 3 no value, 4 unknown unit index, 5 other.
- **Example:** `call_batch(2, [[0,1]], [[0,0]], [0,0])`.
- **Method:** Calls the existing scalar functions in row order. Unit inputs are zero-based indices of Math::RiceMath::UnitsGlue::Lookup::units(). Input order is value/from/to, value/std_dev/from/to, or unit; output order is result, value/std_dev, or value.

### `call_batch_stats`

- **In plain words:** Converts a whole column and gives a summary of the results, for example the mean, the smallest and the largest value with their rows, the rows below and above limits, a histogram and a summary for each group. The result column need not be stored.
- **Call:** `call_batch_stats($id, $inputs, $outputs, $status, $options)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| id | integer | - | Function id. | 0 to 2. |
| inputs | array reference | - | Input columns. | As for call_batch. |
| outputs | array reference or undef | - | Result columns. | As for call_batch; undef omits values. |
| status | array reference or undef | - | Row codes. | As for call_batch; undef omits codes. |
| options | hash reference | - | rows, first_row and statistics. | rows is required if status is undef; first_row defaults to 0. |

- **Result:** Updates each requested statistics record and optional output arrays; returns no value. statistics is an array with one hash or undef per result column.
- **Errors:** InvalidInput for a bad shape, histogram or group number, before anything is written.
- **Example:** `call_batch_stats(2, [[0,1]], undef, undef, {rows=>2, statistics=>[{summary=>summary_init()}]})`.
- **Method:** Runs the scalar functions and updates statistics in row order. A failed row counts in summary and group failed counts and contributes to no other statistic. Chunked calls retain equal bits when they reuse the records and advance first_row.

### `convert_table`

- **In plain words:** Changes a table of values, each with its own unit text, to one target unit in one call.
- **Call:** `convert_table($values, $from_units, $to_unit)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| values | array reference | - | Values to convert. | Finite real numbers. |
| from_units | array reference | - | Source unit texts. | One per value. |
| to_unit | string | - | Target unit expression. | Accepted by parse_unit. |

- **Result:** A hash with values, errors, status, converted, failed, first_failed and dimension. Failed rows have NaN, an Error object and the C error kind. first_failed is undef when every row succeeds.
- **Errors:** InvalidInput for a length mismatch; target parser errors before any row runs. A source or value error is recorded per row.
- **Example:** `convert_table([3], ['ft'], 'm')`.
- **Method:** Parses the target once and calls the existing converter for each source text. The dimension is a Dimension object.

### `summary_init`

- **In plain words:** Makes an empty running summary.
- **Call:** `summary_init()`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| - | - | - | No inputs. | - |

- **Result:** A new hash reference for counts, mean, sum of squares and extrema.
- **Errors:** None.
- **Example:** `summary_init()`.
- **Method:** Initializes all counts and sums to zero and leaves extrema absent.

### `summary_merge`

- **In plain words:** Adds one running summary to another.
- **Call:** `summary_merge($into, $other)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| into | hash reference | - | Destination summary. | Made by summary_init. |
| other | hash reference | - | Source summary. | Made by summary_init. |

- **Result:** The destination hash, updated in place. The source stays unchanged unless it is also the destination.
- **Errors:** None for valid summary records.
- **Example:** `summary_merge(summary_init(), summary_init())`.
- **Method:** Uses the pairwise count, mean and sum-of-squares update of the shared number crate. Counts and extrema agree with an ordered pass; final mean and deviation bits may differ. Extreme ties choose the smaller row number.

### `stats_merge`

- **In plain words:** Adds matching sets of column statistics.
- **Call:** `stats_merge($into, $other)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| into | hash reference | - | Destination statistics. | Same parts as source. |
| other | hash reference | - | Source statistics. | Same limits, histogram edges and bins, and group count. |

- **Result:** The destination statistics hash, updated in place; source is unchanged.
- **Errors:** InvalidInput if parts differ, before any part changes.
- **Example:** `stats_merge({summary=>summary_init()}, {summary=>summary_init()})`.
- **Method:** Merges summaries with summary_merge and adds limit and histogram counts. Group ids need not match; each group summary is merged by its group index.

### `summary_count`

- **In plain words:** Reads the number of good rows of a summary.
- **Call:** `summary_count($summary)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| summary | hash reference | - | Running summary. | Made by summary_init. |

- **Result:** A nonnegative integer.
- **Errors:** None for a valid summary record.
- **Example:** `summary_count(summary_init())`.
- **Method:** Reads the stored count.

### `summary_failed`

- **In plain words:** Reads the number of failed rows of a summary.
- **Call:** `summary_failed($summary)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| summary | hash reference | - | Running summary. | Made by summary_init. |

- **Result:** A nonnegative integer.
- **Errors:** None for a valid summary record.
- **Example:** `summary_failed(summary_init())`.
- **Method:** Reads the stored count.

### `summary_mean`

- **In plain words:** Reads the arithmetic mean of a summary.
- **Call:** `summary_mean($summary)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| summary | hash reference | - | Running summary. | Made by summary_init. |

- **Result:** A number, or undef when there are no good rows.
- **Errors:** None for a valid summary record.
- **Example:** `summary_mean(summary_init())`.
- **Method:** Reads the running mean.

### `summary_std_dev`

- **In plain words:** Reads the sample standard deviation of a summary.
- **Call:** `summary_std_dev($summary)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| summary | hash reference | - | Running summary. | Made by summary_init. |

- **Result:** A number, or undef when fewer than two good rows exist.
- **Errors:** None for a valid summary record.
- **Example:** `summary_std_dev(summary_init())`.
- **Method:** Takes the square root of the sum of squared deviations divided by count minus one.

### `summary_min`

- **In plain words:** Reads the smallest result and its global row of a summary.
- **Call:** `summary_min($summary)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| summary | hash reference | - | Running summary. | Made by summary_init. |

- **Result:** A new array reference [row, value], or undef when there are no good rows. Changing that array does not change the summary.
- **Errors:** None for a valid summary record.
- **Example:** `summary_min(summary_init())`.
- **Method:** Reads the stored extreme. In an ordered pass the first row wins a tie; a merge chooses the smaller row number.

### `summary_max`

- **In plain words:** Reads the largest result and its global row of a summary.
- **Call:** `summary_max($summary)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| summary | hash reference | - | Running summary. | Made by summary_init. |

- **Result:** A new array reference [row, value], or undef when there are no good rows. Changing that array does not change the summary.
- **Errors:** None for a valid summary record.
- **Example:** `summary_max(summary_init())`.
- **Method:** Reads the stored extreme. In an ordered pass the first row wins a tie; a merge chooses the smaller row number.


## Errors

Every error is an object of a class under `Math::RiceMath::UnitsGlue::Error::`. Catch it with `eval`. Save `$@` at once. Check it with `blessed` and `isa`. Then read the fields. Printing an error shows its `message`.

| Class suffix | Fields | Cause |
|---|---|---|
| `InvalidInput` | `name`, `reason` | A value is not valid, a root is not exact, a name is missing, or a buffer is short. |
| `Syntax` | `position`, `reason` | The unit text breaks the grammar or a limit. |
| `UnknownUnit` | `position` | A symbol or prefix is not known. |
| `PrefixNotAllowed` | `position` | A prefix is on a unit that refuses it. |
| `AffineInCompound` | `position` | `degC` or `degF` is inside a compound unit. |
| `DimensionMismatch` | `from`, `to` | The two units measure different things. `from` and `to` are Dimension objects. |
| `NoValue` | `reason` | The result does not fit, or the rule needs a power of pi. |

Every error has `kind`, the class suffix. A `position` is a zero-based byte offset in the UTF-8 text. A missing field gives `undef`. The `Kind` and `Role` constructors give a plain string error for an unknown name.

## Number types

- A value to convert is a Perl number. The result is a Perl number. With `'f32'`, the result is rounded to single precision.
- `convert_exact` takes and gives a `Rational`. Its numerator and denominator are at most 2**127 - 1 in size. Give large integers as strings.
- The exponent of `power` and the degree of `root` are integers.
- The functions `Error`, `Dimension`, `Rational`, `Unit`, `Conversion`, `UnitDef`, `Prefix`, `Argument`, `Kind` and `Role` take no argument. Each gives the class name, for example `Rational->new(3, 2)`.
- A Conversion has `ratio`, `pi` and `zero`. A Unit maps `v` to SI as `(v + offset) * factor * pi**pi`.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/validation-report.json) records checks of the Rust core against values that were computed in a separate way. The Perl package follows the same method. It uses exact arithmetic (core `Math::BigInt`) and rounds to single precision on request for `f32`.

## Release notes

Newest first. Read the [full list of changes](https://github.com/ricemath/ricemath-units-glue/blob/main/perl/Changes).

- **Docs:** This page explains each function.
- **0.1.1 (2026-12-14):** Complete package data and tests of the unpacked package.

## Help

Do you have a question, or did you find a fault? Open an [issue](https://github.com/ricemath/ricemath-units-glue/issues).

## Technical notes

**Item units checklist**
Each row names one scalar operation. Dimension exponents use kg, m, s, A, K, mol, cd.
Control names, counts, roles and byte capacities are dimensionless metadata.

| Item | Units and dimension meaning |
|---|---|
| **`product`** | Linear units in; unit out with added dimension exponents and multiplied scales. |
| **`quotient`** | Linear units in; unit out with subtracted dimension exponents and divided scales. |
| **`power`** | Linear unit and dimensionless integer exponent; unit out with scaled exponents. |
| **`root`** | Linear unit and positive dimensionless integer degree; exact unit root out. |
| **`factor_value`** | Unit in; linear scale to coherent SI base units out, excluding the offset. |
| **`conversion`** | Matching source and target dimensions; exact ratio, pi power and source-unit zero out. |
| **`convert`** | Value in source units; value in target units out; dimensions must match. |
| **`convert_exact`** | Exact rational in source units; exact rational in target units out. |
| **`format_base`** | Seven dimension exponents in SI order and byte capacity; base-unit text out. |
| **`symbol_of`** | Unit in; first equal table symbol out; text carries no numeric dimension. |
| **`find_unit`** | Case-sensitive symbol in; unit with seven SI dimension exponents out. |
| **`find_prefix`** | Prefix symbol in; symbol, name and dimensionless decimal exponent out. |
| **`parse_unit`** | Unit expression in; unit with dimensions, scale and offset out. |
| **`convert_text`** | Value and source/target unit text in; value in target units out. |
| **`arguments`** | Crate, function and variant names in; stated SI/IP argument-unit metadata out. |
| **`find_argument`** | Signature keys and argument name in; one stated argument-unit record out. |
| **`check_argument`** | Argument record and caller unit in; exact caller-to-stated-unit map out. |

The exported class selectors have these meanings: `Dimension` stores seven SI integer
exponents; `Rational` is an exact fraction without an inherent physical unit; `Unit`
combines dimensions, factor, pi power and offset; `Conversion` stores the exact map with
its zero in source units; `UnitDef` is a named unit row; `Prefix` is decimal scale metadata;
`Argument` carries stated input/output units. `Kind` classifies units and `Role` classifies
input/output rows. `Error` and its subclasses carry dimensionless error metadata, except
that dimension mismatches carry the two dimension records. `$VERSION` is version text.
The optional `f32`/`f64` selector changes arithmetic precision, never physical dimensions.


- The package is pure Perl. It has no compiler step, no shared library and no XS code.
- The package has copies of the generated unit, prefix and signature tables.
- A Rational with a zero denominator is not allowed. Exponent size in unit text is at most 99. Nesting is at most 8. Pi powers are at most 4 in a unit and 8 in a conversion.
- Use `degC` and `degF` alone. Use `delta_degC` and `delta_degF` in compounds. `K` and `degR` are linear. `u` and `µ` both mean micro.
- The signature table has only units that other ricemath specs state. `find_argument` checks units. It does not run the named function.
- Run all checks from the repository root with `tools/gate.sh`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
