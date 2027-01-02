# ricemath-units-glue, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-units-glue/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-units-glue/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-units-glue/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-units-glue/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-units-glue/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-units-glue/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-units-glue/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-units-glue/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-units-glue/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-units-glue/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-units-glue/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-units-glue/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-units-glue/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-units-glue/blob/main/blood/README.md)

Numbers in engineering have units: metres, feet, pounds, pascals, degrees. A mistake with a unit can ruin a result. This library helps you to avoid that mistake.
It knows many units and how they relate to each other. You give it a number and two units, and it gives you the number in the second unit.
It also refuses a conversion that makes no sense, for example feet into kilograms.
Programmers use it in their own tools, for example in a calculator for roof frames or for air conditioning.
Example: you have a pressure of 30 psi (pounds of force on each square inch). The library tells you that this is about 206 843 pascals. It will not turn 30 psi into metres.

The C library is a thin C interface over the Rust core. It has no formula of its own. It has 37 exported functions: 17 operations with a `double` entry point and a `float` twin (the name ends in `_f32`), and three fixed helpers. The header `ricemath_unitsglue.h` also works in C++ (C++11, with `extern "C"` declarations).

## Number types

**In plain words:** The plain form uses `double`. The `_f32` form uses `float`
for its values and float unit records. The `_ratio` form takes `rm_ratio`, a pair
of `int64_t` fields named `num` and `den`. Its denominator must not be zero.
The `_i64` form takes `int64_t`; an `int32_t` fits without loss.
C silently changes an `int64_t` to `double`, even above 2^53. Use `_i64` to get
an error when that change would lose a bit. A ratio is reduced first; a whole
value that double cannot hold exactly also gives an error. Other ratios round
once, then use the plain calculation. These conversion results are `double`,
as specified by the number-form list; they are not exact ratios.

For example, with `double d; float f;` and a null optional error detail:

```c
double d;
float f;
rm_unitsglue_convert_text(1000.0, (const uint8_t *)"m", 1,
                         (const uint8_t *)"km", 2, &d, NULL); /* d = 1 */
rm_unitsglue_convert_text_f32(1000.0f, (const uint8_t *)"m", 1,
                             (const uint8_t *)"km", 2, &f, NULL); /* f = 1 */
rm_ratio r = {1000, 1};
rm_unitsglue_convert_text_ratio(r, (const uint8_t *)"m", 1,
                               (const uint8_t *)"km", 2, &d, NULL); /* d = 1 */
rm_unitsglue_convert_text_i64(INT64_C(1000), (const uint8_t *)"m", 1,
                             (const uint8_t *)"km", 2, &d, NULL); /* d = 1 */
printf("%.0f %.0f\n", d, (double)f);
```

```text
1 1
```

`convert` and `convert_text` have ratio and integer forms. Functions with no
real input have no new ratio or integer form. `convert_exact` keeps its existing
128-bit fraction input and result. Table and bulk calls keep their existing
forms: their nested lists and records cannot use scalar ratios without extra
caller storage. All existing float forms keep their names and results.
A float overflow is an error; output is written only on success.

Unavailable: `rm_unitsglue_converter_f32` — C uses scalar conversions or the table API; it has no Rust Converter record.

Unavailable: `rm_unitsglue_convert_slice_f32` — C uses convert_table with caller buffers; it has no Rust Converter record.


## Install

Build the C library from a checkout (you need a Rust toolchain and a C compiler):

```sh
cargo build --release -p ricemath-units-glue-capi
```

The build makes `target/release/libricemath_units_glue_capi.a` (static) and `libricemath_units_glue_capi.so` (shared). The headers are in `capi/include/`: `ricemath_unitsglue.h` and `ricemath_unitsglue_uncertain.h`. Use it with C99 or later. The import line is:

```c
#include "ricemath_unitsglue.h"
```

On Linux, link a program with the static archive and the system libraries that the Rust runtime needs:

```sh
mkdir -p target/capi
cc -std=c99 -I capi/include capi/examples/example.c \
  target/release/libricemath_units_glue_capi.a -ldl -lpthread -lm \
  -o target/capi/example-static
target/capi/example-static
```

For the shared library, the runtime search path below is relative to the executable, so it finds `target/release/libricemath_units_glue_capi.so`:

```sh
cc -std=c99 -I capi/include capi/examples/example.c \
  -L target/release -lricemath_units_glue_capi \
  -Wl,-rpath,'$ORIGIN/../release' -o target/capi/example-shared
target/capi/example-shared
```

These link commands are for Linux. Other platforms use their own shared library suffixes, runtime search paths and system link flags.

The shared library has the name `libricemath_units_glue_capi.so` (Linux) or `@rpath/libricemath_units_glue_capi.dylib` (macOS), not the path of the build folder, so a program finds it through its runtime search path (an rpath or a standard folder), not through the build folder.

## Quick start

A program that gets a result. Put it in `main` after the `#include` lines `stdint.h`, `stdio.h` and `string.h`:

```c
    RmUnitsglueUnit ft, m;
    double out;
    rm_unitsglue_find_unit((const uint8_t *)"ft", 2, &ft, NULL);
    rm_unitsglue_find_unit((const uint8_t *)"m", 1, &m, NULL);
    rm_unitsglue_convert(3.0, &ft, &m, &out, NULL);
    printf("%.4f\n", out);
```

```text
0.9144
```

A program that shows an error:

```c
    RmUnitsglueUnit ft, out;
    RmUnitsglueErrorDetail detail;
    int32_t code;
    rm_unitsglue_find_unit((const uint8_t *)"ft", 2, &ft, NULL);
    code = rm_unitsglue_root(&ft, 0, &out, &detail);
    printf("%d %s %s %s\n", code, rm_unitsglue_error_kind_name(rm_unitsglue_error_kind(code)), detail.field, detail.reason);
```

```text
513 invalid_input n must be 1 or greater
```

The full program [capi/examples/example.c](https://github.com/ricemath/ricemath-units-glue/blob/main/capi/examples/example.c) prints five typical results and one failed call. Its output is:

<!-- expected output of capi/examples/example.c -->
```text
foot factor: 0.3048
force factor: 1
square foot factor: 0.09290304
3 ft in m: 0.9144
32 degF in degC (f32): 0
root error: code=513 kind=1 name=invalid_input position=1 field=n reason=must be 1 or greater
```

## Functions

Names start with `rm_unitsglue_`, followed by the function name in snake case. Every function below has a `_f32` twin. The sections show the `double` form. In the examples, `NULL` for `detail` means that you want no error detail.

| Function | What it does |
| --- | --- |
| [`rm_unitsglue_product`](#product-rm_unitsglue_product) | Tells you the unit that you get when you multiply two units. |
| [`rm_unitsglue_quotient`](#quotient-rm_unitsglue_quotient) | Tells you the unit that you get when you divide one unit by another. |
| [`rm_unitsglue_power`](#power-rm_unitsglue_power) | Tells you the unit that you get when you multiply a unit by itself several times. |
| [`rm_unitsglue_root`](#root-rm_unitsglue_root) | Tells you the unit whose power is the unit that you give. |
| [`rm_unitsglue_find_unit`](#find_unit-rm_unitsglue_find_unit) | Finds the unit for one symbol, for example `km` or `psi`. |
| [`rm_unitsglue_find_prefix`](#find_prefix-rm_unitsglue_find_prefix) | Finds an SI prefix by its symbol, for example `k` or `m`. |
| [`rm_unitsglue_parse_unit`](#parse_unit-rm_unitsglue_parse_unit) | Reads a unit written as text, for example `kg*m/s^2` or `lbf/in^2`, and gives you the unit. |
| [`rm_unitsglue_convert`](#convert-rm_unitsglue_convert) | Changes a number from one unit to another unit of the same kind. |
| [`rm_unitsglue_convert_exact`](#convert_exact-rm_unitsglue_convert_exact) | Changes a number from one unit to another with no rounding error. |
| [`rm_unitsglue_convert_text`](#convert_text-rm_unitsglue_convert_text) | Changes a number from one unit text to another. |
| [`rm_unitsglue_convert_table`](#convert_table-rm_unitsglue_convert_table) | Changes a table of values, each with its own unit text, to one unit. |
| [`rm_unitsglue_factor_value`](#factor_value-rm_unitsglue_factor_value) | Gives you the number that you multiply by to change a unit to its SI unit. |
| [`rm_unitsglue_conversion`](#conversion-rm_unitsglue_conversion) | Tells you the exact rule to change one unit to another. |
| [`rm_unitsglue_format_base`](#format_base-rm_unitsglue_format_base) | Writes a dimension as text in SI base units, for example `kg*m^-1*s^-2` for pressure. |
| [`rm_unitsglue_symbol_of`](#symbol_of-rm_unitsglue_symbol_of) | Gives you the symbol of a unit from the table. |
| [`rm_unitsglue_arguments`](#arguments-rm_unitsglue_arguments) | Lists the arguments of one function of another ricemath library, with the unit that its spec states for each. |
| [`rm_unitsglue_find_argument`](#find_argument-rm_unitsglue_find_argument) | Finds one argument of a function of another ricemath library by its name. |
| [`rm_unitsglue_check_argument`](#check_argument-rm_unitsglue_check_argument) | Tells you if the unit of your value fits an argument, and how to convert it. |

The three fixed helpers are `rm_unitsglue_error_kind`, `rm_unitsglue_error_kind_name` and `rm_unitsglue_version`. They have no detail argument. `rm_unitsglue_version` returns the package version as a static text with a trailing zero.

Not in this language: converter, ratio, zero, apply, convert_slice

### `product` (`rm_unitsglue_product`)

- **In plain words:** Tells you the unit that you get when you multiply two units. Use it to build a new unit, for example force times length gives energy.
- **Call:** `int32_t rm_unitsglue_product(const RmUnitsglueUnit *a, const RmUnitsglueUnit *b, RmUnitsglueUnit *out, RmUnitsglueErrorDetail *detail);` The twin `rm_unitsglue_product_f32` has the same call with `float` and the `_f32` struct types (single precision, binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `const RmUnitsglueUnit *` | none | First unit. | Not null; zero offset. |
  | `b` | `const RmUnitsglueUnit *` | none | Second unit. | Not null; zero offset. |

- **Result:** `out` (`RmUnitsglueUnit *`, writable, not null): the unit. The fields are `exponents[7]`, `pi`, `factor_num`, `factor_den`, `offset_num`, `offset_den` and `value`.
- **Errors:** Returns a status code that is not 0 when `a` or `b` is an affine unit, a dimension exponent does not fit a 32-bit whole number, the factor is too large, or the power of pi is outside -4 to 4. Correct the input that the error names.
- **Example:**

```c
    RmUnitsglueUnit n, m, out;
    rm_unitsglue_find_unit((const uint8_t *)"N", 1, &n, NULL);
    rm_unitsglue_find_unit((const uint8_t *)"m", 1, &m, NULL);
    rm_unitsglue_product(&n, &m, &out, NULL);
    printf("%d %d %d\n", out.exponents[0], out.exponents[1], out.exponents[2]);
```

```text
1 2 -2
```

- **Method:** It adds the exponents of the dimensions and multiplies the factors, with exact fractions.

### `quotient` (`rm_unitsglue_quotient`)

- **In plain words:** Tells you the unit that you get when you divide one unit by another. Use it for rates, for example metres divided by seconds gives a speed.
- **Call:** `int32_t rm_unitsglue_quotient(const RmUnitsglueUnit *a, const RmUnitsglueUnit *b, RmUnitsglueUnit *out, RmUnitsglueErrorDetail *detail);` The twin `rm_unitsglue_quotient_f32` has the same call with `float` and the `_f32` struct types (single precision, binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `const RmUnitsglueUnit *` | none | Dividend unit. | Not null; zero offset. |
  | `b` | `const RmUnitsglueUnit *` | none | Divisor unit. | Not null; zero offset. |

- **Result:** `out`: the unit, as for `product`.
- **Errors:** Returns a status code that is not 0 when `a` or `b` is an affine unit, a dimension exponent does not fit a 32-bit whole number, the factor is too large, or the power of pi is outside -4 to 4. Correct the input that the error names.
- **Example:**

```c
    RmUnitsglueUnit m, s, out;
    rm_unitsglue_find_unit((const uint8_t *)"m", 1, &m, NULL);
    rm_unitsglue_find_unit((const uint8_t *)"s", 1, &s, NULL);
    rm_unitsglue_quotient(&m, &s, &out, NULL);
    printf("%d %d %d\n", out.exponents[0], out.exponents[1], out.exponents[2]);
```

```text
0 1 -1
```

- **Method:** It subtracts the exponents of the dimensions and divides the factors, with exact fractions.

### `power` (`rm_unitsglue_power`)

- **In plain words:** Tells you the unit that you get when you multiply a unit by itself several times. Use it for area (length squared) or volume (length cubed).
- **Call:** `int32_t rm_unitsglue_power(const RmUnitsglueUnit *u, int32_t k, RmUnitsglueUnit *out, RmUnitsglueErrorDetail *detail);` The twin `rm_unitsglue_power_f32` has the same call with `float` and the `_f32` struct types (single precision, binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | `const RmUnitsglueUnit *` | none | The unit. | Not null; zero offset. |
  | `k` | `int32_t` | none | The integer power. | The result must fit the limits. |

- **Result:** `out`: the unit.
- **Errors:** Returns a status code that is not 0 when `u` is an affine unit, the exponent of a dimension does not fit a 32-bit whole number, the factor is too large, or the power of pi is outside -4 to 4. Correct the input that the error names.
- **Example:**

```c
    RmUnitsglueUnit ft, out;
    rm_unitsglue_find_unit((const uint8_t *)"ft", 2, &ft, NULL);
    rm_unitsglue_power(&ft, 2, &out, NULL);
    printf("%.8g\n", out.value);
```

```text
0.09290304
```

- **Method:** It multiplies the exponents of the dimension by `k` and raises the factor to the power `k`, with exact fractions.

### `root` (`rm_unitsglue_root`)

- **In plain words:** Tells you the unit whose power is the unit that you give. Use it to go back from an area unit to a length unit.
- **Call:** `int32_t rm_unitsglue_root(const RmUnitsglueUnit *u, int32_t n, RmUnitsglueUnit *out, RmUnitsglueErrorDetail *detail);` The twin `rm_unitsglue_root_f32` has the same call with `float` and the `_f32` struct types (single precision, binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | `const RmUnitsglueUnit *` | none | The unit. | Not null; zero offset. |
  | `n` | `int32_t` | none | The order of the root. | 1 or more. |

- **Result:** `out`: the unit.
- **Errors:** Returns a status code that is not 0 when `u` is an affine unit, `n` is less than 1, or the root is not exact: an exponent or the power of pi is not a multiple of `n`, or the factor has no exact root. Correct the input that the error names.
- **Example:**

```c
    RmUnitsglueUnit ft, sq, out;
    rm_unitsglue_find_unit((const uint8_t *)"ft", 2, &ft, NULL);
    rm_unitsglue_power(&ft, 2, &sq, NULL);
    rm_unitsglue_root(&sq, 2, &out, NULL);
    printf("%.8g\n", out.value);
```

```text
0.3048
```

- **Method:** It divides the exponents by `n` and takes the exact root of the factor.

### `find_unit` (`rm_unitsglue_find_unit`)

- **In plain words:** Finds the unit for one symbol, for example `km` or `psi`. Use it when you have a name from the user and you need the unit.
- **Call:** `int32_t rm_unitsglue_find_unit(const uint8_t *symbol, size_t symbol_len, RmUnitsglueUnit *out, RmUnitsglueErrorDetail *detail);` The twin `rm_unitsglue_find_unit_f32` has the same call with `float` and the `_f32` struct types (single precision, binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `symbol` | `const uint8_t *` | none | UTF-8 bytes of one symbol. Not null, even for length 0. | Capital letters count. |
  | `symbol_len` | `size_t` | bytes | Length of `symbol`. | No trailing zero is counted. |

- **Result:** `out`: the unit.
- **Errors:** Returns a status code that is not 0 when the symbol is empty or unknown, a prefix stands before a unit that takes no prefix (for example `kft`), or the factor of the prefixed unit is too large. Correct the input that the error names.
- **Example:**

```c
    RmUnitsglueUnit km;
    rm_unitsglue_find_unit((const uint8_t *)"km", 2, &km, NULL);
    printf("%g\n", km.value);
```

```text
1000
```

- **Method:** It looks for the whole symbol in the unit table first, and then tries each prefix before a table symbol.

### `find_prefix` (`rm_unitsglue_find_prefix`)

- **In plain words:** Finds an SI prefix by its symbol, for example `k` or `m`. Use it when you need the power of ten and the name of the prefix.
- **Call:** `int32_t rm_unitsglue_find_prefix(const uint8_t *symbol, size_t symbol_len, RmUnitsgluePrefix *out, RmUnitsglueErrorDetail *detail);` The twin `rm_unitsglue_find_prefix_f32` has the same call with `float` and the `_f32` struct types (single precision, binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `symbol` | `const uint8_t *` | none | UTF-8 bytes of one prefix symbol. | Not null; whole symbol. |
  | `symbol_len` | `size_t` | bytes | Length of `symbol`. | None. |

- **Result:** `out` (`RmUnitsgluePrefix *`): `symbol` and `name` (`RmUnitsglueText`, static text) and `exponent` (`int32_t`, power of ten).
- **Errors:** Returns a status code that is not 0 when the symbol is not in the prefix table, or it is empty. Correct the input that the error names.
- **Example:**

```c
    RmUnitsgluePrefix k;
    rm_unitsglue_find_prefix((const uint8_t *)"k", 1, &k, NULL);
    printf("%.*s %d\n", (int)k.name.len, (const char *)k.name.ptr, k.exponent);
```

```text
kilo 3
```

- **Method:** It looks for the exact symbol in the prefix table.

### `parse_unit` (`rm_unitsglue_parse_unit`)

- **In plain words:** Reads a unit written as text, for example `kg*m/s^2` or `lbf/in^2`, and gives you the unit. Use it when a person types the unit.
- **Call:** `int32_t rm_unitsglue_parse_unit(const uint8_t *text, size_t text_len, RmUnitsglueUnit *out, RmUnitsglueErrorDetail *detail);` The twin `rm_unitsglue_parse_unit_f32` has the same call with `float` and the `_f32` struct types (single precision, binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `text` | `const uint8_t *` | none | UTF-8 bytes of unit text. | Not null; uses `*`, `/`, `^` with an exponent up to 99, spaces and up to 8 levels of brackets. |
  | `text_len` | `size_t` | bytes | Length of `text`. | None. |

- **Result:** `out`: the unit.
- **Errors:** Returns a status code that is not 0 when the text breaks the rules of unit text, a symbol is unknown, a prefix is not allowed, `degC` or `degF` is part of a longer formula, or the exact value is too large. Correct the input that the error names.
- **Example:**

```c
    RmUnitsglueUnit f;
    rm_unitsglue_parse_unit((const uint8_t *)"kg*m/s^2", 8, &f, NULL);
    printf("%d %d %d\n", f.exponents[0], f.exponents[1], f.exponents[2]);
```

```text
1 1 -2
```

- **Method:** It reads the text from left to right, finds each symbol with `find_unit`, and combines the units as it goes.

### `convert` (`rm_unitsglue_convert`)

- **In plain words:** Changes a number from one unit to another unit of the same kind. Use it for a single value, for example feet to metres or Fahrenheit to Celsius.
- **Call:** `int32_t rm_unitsglue_convert(double value, const RmUnitsglueUnit *from, const RmUnitsglueUnit *to, double *out, RmUnitsglueErrorDetail *detail);` The twin `rm_unitsglue_convert_f32` has the same call with `float` and the `_f32` struct types (single precision, binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `value` | `double` | unit `from` | The value. | Finite. |
  | `from` | `const RmUnitsglueUnit *` | none | Unit of the value. | Not null; zero offset. |
  | `to` | `const RmUnitsglueUnit *` | none | Unit of the result. | Not null; same dimension as `from`. |

- **Result:** `out` (`double *`): the value in the unit `to`.
- **Errors:** Returns a status code that is not 0 when `value` is not a finite number, the dimensions of `from` and `to` differ, or the factor or the result is too large or too small for the number type. Correct the input that the error names.
- **Example:**

```c
    RmUnitsglueUnit psi, pa;
    double out;
    rm_unitsglue_find_unit((const uint8_t *)"psi", 3, &psi, NULL);
    rm_unitsglue_find_unit((const uint8_t *)"Pa", 2, &pa, NULL);
    rm_unitsglue_convert(30.0, &psi, &pa, &out, NULL);
    printf("%.1f\n", out);
```

```text
206842.7
```

- **Method:** It subtracts the zero point and multiplies by the conversion factor, which the library first computes exactly.

### `convert_exact` (`rm_unitsglue_convert_exact`)

- **In plain words:** Changes a number from one unit to another with no rounding error. Use it when you need the exact fraction as the answer.
- **Call:** `int32_t rm_unitsglue_convert_exact(const RmUnitsglueRational *value, const RmUnitsglueUnit *from, const RmUnitsglueUnit *to, RmUnitsglueRational *out, RmUnitsglueErrorDetail *detail);` The twin `rm_unitsglue_convert_exact_f32` has the same call with `float` and the `_f32` struct types (single precision, binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `value` | `const RmUnitsglueRational *` | unit `from` | An exact fraction. Each part is an `RmUnitsglueI128` (`hi * 2^64 + lo`). | Not null; denominator not zero. |
  | `from` | `const RmUnitsglueUnit *` | none | Unit of the value. | Not null; zero offset. |
  | `to` | `const RmUnitsglueUnit *` | none | Unit of the result. | Not null; same dimension; no pi. |

- **Result:** `out` (`RmUnitsglueRational *`): `num` and `den`.
- **Errors:** Returns a status code that is not 0 when the dimensions differ, a step needs a number that is too large, or the conversion includes pi (for example from degrees to radians), which is not a fraction. Correct the input that the error names.
- **Example:**

```c
    RmUnitsglueUnit ft, in;
    RmUnitsglueRational half = {{1, 0}, {2, 0}}, out;
    rm_unitsglue_find_unit((const uint8_t *)"ft", 2, &ft, NULL);
    rm_unitsglue_find_unit((const uint8_t *)"in", 2, &in, NULL);
    rm_unitsglue_convert_exact(&half, &ft, &in, &out, NULL);
    printf("%llu/%llu\n", (unsigned long long)out.num.lo, (unsigned long long)out.den.lo);
```

```text
6/1
```

- **Method:** It subtracts the zero point and multiplies by the exact conversion factor.

### `convert_table` (`rm_unitsglue_convert_table`)

- **In plain words:** Changes a table of values, each with its own unit text, to one target unit in one call. A bad row does not stop the table. This call takes plain numbers; a caller with measured inputs uses `convert_text_u`, one call for each value.
- **Call:** `int32_t rm_unitsglue_convert_table(const double *values, size_t rows, const uint8_t *const *from_units, const size_t *from_lens, const uint8_t *to, size_t to_len, double *out, int32_t *row_status, RmUnitsglueTableSummary *summary, RmUnitsglueErrorDetail *detail);` The twin `rm_unitsglue_convert_table_f32` has the same call with `float` values.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `values` | `const double *` | the unit of its row text | The values. | Not null; `rows` entries. |
  | `rows` | `size_t` | rows | The number of rows. | 0 is correct. |
  | `from_units` | `const uint8_t *const *` | none | One pointer to UTF-8 unit text for each row. | Not null; no null entry. |
  | `from_lens` | `const size_t *` | bytes | The length of each row text. | Not null; `rows` entries. |
  | `to` | `const uint8_t *` | none | UTF-8 bytes of the target unit text. | Not null. |
  | `to_len` | `size_t` | bytes | Length of `to`. | None. |

- **Result:** `out` (`double *`, `rows` entries): the values in the unit `to`; a bad row has NaN. `row_status` (`int32_t *`, `rows` entries): 0, or the error kind of the row. `summary`: `converted`, `failed`, `first_failed` with the flag `has_first_failed`, and `dimension` (7 exponents of the unit `to`).
- **Errors:** Returns a status code that is not 0 when a pointer is null (the code names its position), `to` is not a valid unit, or a text is not UTF-8. Then no output changes. A bad row (a value that is not finite, a bad unit text, other dimension) has its status in `row_status` and the call returns 0.
- **Example:**

```c
    double values[2] = {12.0, 3.0};
    const uint8_t *units[2] = {(const uint8_t *)"in", (const uint8_t *)"ft"};
    size_t lens[2] = {2, 2};
    double out[2];
    int32_t status[2];
    RmUnitsglueTableSummary summary;
    rm_unitsglue_convert_table(values, 2, units, lens, (const uint8_t *)"m", 1, out, status, &summary, NULL);
    printf("%g %g %zu\n", out[0], out[1], summary.converted);
```

```text
0.3048 0.9144 2
```

### `convert_text` (`rm_unitsglue_convert_text`)

- **In plain words:** Changes a number from one unit text to another. Use it when both units come as text from a person, for example `"m"` and `"km"`.
- **Call:** `int32_t rm_unitsglue_convert_text(double value, const uint8_t *from, size_t from_len, const uint8_t *to, size_t to_len, double *out, RmUnitsglueErrorDetail *detail);` The twin `rm_unitsglue_convert_text_f32` has the same call with `float` and the `_f32` struct types (single precision, binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `value` | `double` | unit `from` | The value. | Finite. |
  | `from` | `const uint8_t *` | none | UTF-8 bytes of unit text. | Not null. |
  | `from_len` | `size_t` | bytes | Length of `from`. | None. |
  | `to` | `const uint8_t *` | none | UTF-8 bytes of unit text. | Not null. |
  | `to_len` | `size_t` | bytes | Length of `to`. | None. |

- **Result:** `out` (`double *`): the value in the unit `to`.
- **Errors:** Returns a status code that is not 0 when `value` is not finite, either text is not a valid unit, or the conversion fails as for `convert`. Correct the input that the error names.
- **Example:**

```c
    double out;
    rm_unitsglue_convert_text(212.0, (const uint8_t *)"degF", 4, (const uint8_t *)"degC", 4, &out, NULL);
    printf("%g\n", out);
```

```text
100
```

- **Method:** It reads both texts with `parse_unit` and then calls `convert`.

### `factor_value` (`rm_unitsglue_factor_value`)

- **In plain words:** Gives you the number that you multiply by to change a unit to its SI unit. Use it when you want to show the scale of a unit, for example 0.0254 for the inch.
- **Call:** `int32_t rm_unitsglue_factor_value(const RmUnitsglueUnit *u, double *out, RmUnitsglueErrorDetail *detail);` The twin `rm_unitsglue_factor_value_f32` has the same call with `float` and the `_f32` struct types (single precision, binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | `const RmUnitsglueUnit *` | none | The unit. | Not null. |

- **Result:** `out` (`double *`): the factor to the SI unit.
- **Errors:** Returns a status code that is not 0 when the factor or the power of pi is outside the range of the number type, or too small to be a normal number (for `f32`, below about 1.18e-38). Correct the input that the error names.
- **Example:**

```c
    RmUnitsglueUnit in;
    double out;
    rm_unitsglue_find_unit((const uint8_t *)"in", 2, &in, NULL);
    rm_unitsglue_factor_value(&in, &out, NULL);
    printf("%g\n", out);
```

```text
0.0254
```

- **Method:** It rounds the exact fraction once to the number type.

### `conversion` (`rm_unitsglue_conversion`)

- **In plain words:** Tells you the exact rule to change one unit to another. Use it when you want to see the factor and the zero point, and not change a value yet.
- **Call:** `int32_t rm_unitsglue_conversion(const RmUnitsglueUnit *from, const RmUnitsglueUnit *to, RmUnitsglueConversion *out, RmUnitsglueErrorDetail *detail);` The twin `rm_unitsglue_conversion_f32` has the same call with `float` and the `_f32` struct types (single precision, binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `from` | `const RmUnitsglueUnit *` | none | Start unit. | Not null; affine units are allowed. |
  | `to` | `const RmUnitsglueUnit *` | none | Target unit. | Not null; same dimension. |

- **Result:** `out` (`RmUnitsglueConversion *`): `ratio` and `zero` (`RmUnitsglueRational`) and `pi` (`int32_t`, power of pi).
- **Errors:** Returns a status code that is not 0 when the dimensions differ, a part is too large, or the powers of pi differ and one unit is affine. Correct the input that the error names.
- **Example:**

```c
    RmUnitsglueUnit ft, m;
    RmUnitsglueConversion out;
    rm_unitsglue_find_unit((const uint8_t *)"ft", 2, &ft, NULL);
    rm_unitsglue_find_unit((const uint8_t *)"m", 1, &m, NULL);
    rm_unitsglue_conversion(&ft, &m, &out, NULL);
    printf("%llu/%llu %d\n", (unsigned long long)out.ratio.num.lo, (unsigned long long)out.ratio.den.lo, out.pi);
```

```text
381/1250 0
```

- **Method:** It divides the factors of the two units and finds the zero point with exact fractions.

### `format_base` (`rm_unitsglue_format_base`)

- **In plain words:** Writes a dimension as text in SI base units, for example `kg*m^-1*s^-2` for pressure. Use it to show a person what a unit is made of.
- **Call:** `int32_t rm_unitsglue_format_base(const int32_t (*d)[7], uint8_t *buf, size_t buf_len, size_t *out, RmUnitsglueErrorDetail *detail);` The twin `rm_unitsglue_format_base_f32` has the same call with `float` and the `_f32` struct types (single precision, binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `const int32_t (*)[7]` | none | Seven exponents in the order kg, m, s, A, K, mol, cd. | Not null. |
  | `buf` | `uint8_t *` | none | Your output buffer. | Not null; writable. |
  | `buf_len` | `size_t` | bytes | Size of `buf`. | Large enough for the text. |

- **Result:** `buf` holds the text, without a trailing zero. `out` (`size_t *`) is the byte count.
- **Errors:** Returns a status code that is not 0 when `buf` is too short for the text. Correct the input that the error names.
- **Example:**

```c
    const int32_t d[7] ={1, -1, -2, 0, 0, 0, 0};
    uint8_t buf[32];
    size_t n;
    rm_unitsglue_format_base(&d, buf, sizeof buf, &n, NULL);
    printf("%.*s\n", (int)n, (const char *)buf);
```

```text
kg*m^-1*s^-2
```

- **Method:** It writes the SI base symbols that have an exponent, joined by `*`, with `^` and the exponent when it is not 1.

### `symbol_of` (`rm_unitsglue_symbol_of`)

- **In plain words:** Gives you the symbol of a unit from the table. Use it to find the name that you show for a unit that you computed.
- **Call:** `int32_t rm_unitsglue_symbol_of(const RmUnitsglueUnit *u, RmUnitsglueText *out, RmUnitsglueErrorDetail *detail);` The twin `rm_unitsglue_symbol_of_f32` has the same call with `float` and the `_f32` struct types (single precision, binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | `const RmUnitsglueUnit *` | none | A unit that is in the unit table. | Not null. |

- **Result:** `out` (`RmUnitsglueText *`): `ptr` and `len`. The text is static and read-only; do not free it.
- **Errors:** Returns a status code that is not 0 when no unit in the table is equal to `u`. Correct the input that the error names.
- **Example:**

```c
    RmUnitsglueUnit l;
    RmUnitsglueText t;
    rm_unitsglue_find_unit((const uint8_t *)"L", 1, &l, NULL);
    rm_unitsglue_symbol_of(&l, &t, NULL);
    printf("%.*s\n", (int)t.len, (const char *)t.ptr);
```

```text
L
```

- **Method:** It returns the first table row that equals the unit in dimension, factor, power of pi and offset.

### `arguments` (`rm_unitsglue_arguments`)

- **In plain words:** Lists the arguments of one function of another ricemath library, with the unit that its spec states for each. Use it to know which units that function expects.
- **Call:** `int32_t rm_unitsglue_arguments(const uint8_t *krate, size_t krate_len, const uint8_t *function, size_t function_len, const uint8_t *variant, size_t variant_len, RmUnitsglueArgument *buf, size_t buf_cap, size_t *count, RmUnitsglueErrorDetail *detail);` The twin `rm_unitsglue_arguments_f32` has the same call with `float` and the `_f32` struct types (single precision, binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `krate` | `const uint8_t *` | none | UTF-8 bytes of the package name. | Not null. |
  | `krate_len` | `size_t` | bytes | Length of `krate`. | None. |
  | `function` | `const uint8_t *` | none | UTF-8 bytes of the function name. | Not null. |
  | `function_len` | `size_t` | bytes | Length. | None. |
  | `variant` | `const uint8_t *` | none | UTF-8 bytes of the variant. | Not null. |
  | `variant_len` | `size_t` | bytes | Length. | None. |
  | `buf` | `RmUnitsglueArgument *` | none | Your array for the rows. | Not null; writable. |
  | `buf_cap` | `size_t` | rows | Number of rows that `buf` holds. | Must hold all rows. |

- **Result:** `buf` holds the rows. `count` (`size_t *`) is the number of rows written. Each row has `krate`, `function`, `variant`, `name`, `stated`, `expression` (`RmUnitsglueText`), `role` (0 input, 1 output) and `unit`.
- **Errors:** Returns a status code that is not 0 when the package, the function or the variant is not in the table. The error names which one. Correct the input that the error names.
- **Example:**

```c
    RmUnitsglueArgument rows[32];
    size_t count;
    rm_unitsglue_arguments((const uint8_t *)"ricemath-psychro", 16, (const uint8_t *)"calc_from_rel_hum", 17,
                           (const uint8_t *)"si", 2, rows, 32, &count, NULL);
    printf("%zu %.*s\n", count, (int)rows[0].name.len, (const char *)rows[0].name.ptr);
```

```text
10 t_dry_bulb
```

- **Method:** It looks for the package, the function and the variant in the table, in this order.

### `find_argument` (`rm_unitsglue_find_argument`)

- **In plain words:** Finds one argument of a function of another ricemath library by its name. Use it when you need the unit of one input.
- **Call:** `int32_t rm_unitsglue_find_argument(const uint8_t *krate, size_t krate_len, const uint8_t *function, size_t function_len, const uint8_t *variant, size_t variant_len, const uint8_t *name, size_t name_len, RmUnitsglueArgument *out, RmUnitsglueErrorDetail *detail);` The twin `rm_unitsglue_find_argument_f32` has the same call with `float` and the `_f32` struct types (single precision, binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `krate, function, variant` | `const uint8_t *` | none | As for `arguments`. | As for `arguments`. |
  | `krate_len, function_len, variant_len` | `size_t` | bytes | Lengths. | None. |
  | `name` | `const uint8_t *` | none | UTF-8 bytes of the argument name. | Not null. |
  | `name_len` | `size_t` | bytes | Length of `name`. | None. |

- **Result:** `out` (`RmUnitsglueArgument *`): one row.
- **Errors:** Returns a status code that is not 0 when the package, the function or the variant is not in the table, or the function has no argument with that name. Correct the input that the error names.
- **Example:**

```c
    RmUnitsglueArgument a;
    rm_unitsglue_find_argument((const uint8_t *)"ricemath-psychro", 16, (const uint8_t *)"calc_from_rel_hum", 17,
                               (const uint8_t *)"si", 2, (const uint8_t *)"pressure", 8, &a, NULL);
    printf("%.*s %.*s %d\n", (int)a.name.len, (const char *)a.name.ptr, (int)a.stated.len, (const char *)a.stated.ptr, a.role);
```

```text
pressure Pa 0
```

- **Method:** It calls `arguments` and takes the first argument with that name.

### `check_argument` (`rm_unitsglue_check_argument`)

- **In plain words:** Tells you if the unit of your value fits an argument, and how to convert it. Use it before you pass a value to a function of another library.
- **Call:** `int32_t rm_unitsglue_check_argument(const RmUnitsglueArgument *argument, const RmUnitsglueUnit *unit, RmUnitsglueConversion *out, RmUnitsglueErrorDetail *detail);` The twin `rm_unitsglue_check_argument_f32` has the same call with `float` and the `_f32` struct types (single precision, binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `argument` | `const RmUnitsglueArgument *` | none | A row from `arguments` or `find_argument`. | Not null. |
  | `unit` | `const RmUnitsglueUnit *` | none | The unit of your value. | Not null; same dimension as the argument. |

- **Result:** `out` (`RmUnitsglueConversion *`): as for `conversion`.
- **Errors:** Returns a status code that is not 0 when the dimensions differ, or a part of the rule is too large. Correct the input that the error names.
- **Example:**

```c
    RmUnitsglueArgument a;
    RmUnitsglueUnit psi;
    RmUnitsglueConversion out;
    rm_unitsglue_find_argument((const uint8_t *)"ricemath-psychro", 16, (const uint8_t *)"calc_from_rel_hum", 17,
                               (const uint8_t *)"si", 2, (const uint8_t *)"pressure", 8, &a, NULL);
    rm_unitsglue_find_unit((const uint8_t *)"psi", 3, &psi, NULL);
    rm_unitsglue_check_argument(&a, &psi, &out, NULL);
    printf("%llu/%llu\n", (unsigned long long)out.ratio.num.lo, (unsigned long long)out.ratio.den.lo);
```

```text
8896443230521/1290320000
```

- **Method:** It calls `conversion` from your unit to the unit of the argument.

## Values with a standard deviation

The header `ricemath_unitsglue_uncertain.h` adds four calls. The plain header does not change. The header declares the types `rm_measured` and `rm_measured_out` (guarded by `RM_MEASURED_DEFINED`) and the `float` types `rm_measured_f32` and `rm_measured_f32_out`.

- **Calls:** `int32_t rm_unitsglue_convert_u(double value, double std_dev, const RmUnitsglueUnit *from, const RmUnitsglueUnit *to, rm_measured_out *out, RmUnitsglueErrorDetail *detail);` and `int32_t rm_unitsglue_convert_text_u(double value, double std_dev, const uint8_t *from, size_t from_len, const uint8_t *to, size_t to_len, rm_measured_out *out, RmUnitsglueErrorDetail *detail);`. The twins `rm_unitsglue_convert_u_f32` and `rm_unitsglue_convert_text_u_f32` use `float`.
- **Result:** `out->value` has the same bits as the plain call. `out->std_dev` is `std_dev` times the size of the factor. The offset of a temperature unit is never added, because a standard deviation is a difference. A `std_dev` of 0 means an exact value.
- **Errors:** A `std_dev` that is negative, infinite or NaN returns the kind `INVALID_INPUT` at the parameter `std_dev`, and the detail field is `std_dev`. A converted `std_dev` that is too large to hold gives the same error, not infinity. `out` is not changed on an error.
- **Example:** 68 degF with `std_dev` 1.8 converted to degC gives `value` 20 and `std_dev` 1.

## Bulk calls

`rm_unitsglue_call_batch` runs one function on many rows: you give the function id, the number of rows, an array of input pointers, an array of output pointers and the status array. `rm_unitsglue_bulk_find` gives the id of a function from its name. A bad row has NaN and a status that is not 0. An input of length 1 is used for every row. A bulk call has no formula of its own: each row uses the plain function, and its sources are in [the function list](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/functions.md). See [the bulk guide](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/guide/bulk-data.md).

`rm_unitsglue_call_batch_stats` is the same call with statistics: it takes `first_row` and an array with one pointer to an `RmUnitsglueStats` for each result column (NULL means none; the first field of the structure is its own size, so that it can grow; a size that is not valid gives -6, a wrong part gives -7). The structure gives a summary (made with `rm_unitsglue_summary_init`, read with the `rm_unitsglue_summary_*` functions), limits, a histogram and a summary for each group. The result column can be NULL when only the statistics are wanted. `rm_unitsglue_stats_merge` joins the structures of separate threads. The statistics describe the results of the formula, not the uncertainty of the inputs; a failed row is counted and left out; a percentile from a histogram is a range between two bin edges. See the [function page](pages/functions.md) for the sources.

## Errors

Every operation returns an `int32_t` status. Success is code 0. A failure is either the kind alone or `kind + 256 * (position + 1)`. Use `rm_unitsglue_error_kind(code)` (equal to `code & 255`) to read the kind. Use `rm_unitsglue_error_kind_name(code)` to read a static name with a trailing zero. For a nonzero code, `code / 256 - 1` is the zero-based position of the C argument, or -1 when no argument matched. It is not a byte offset in the text.

| Kind constant (`RM_UNITSGLUE_` prefix) | Value | Name | Meaning |
|---|---|---|---|
| `OK` | 0 | `ok` | Success |
| `INVALID_INPUT` | 1 | `invalid_input` | Invalid value, unit, name or buffer capacity |
| `SYNTAX` | 2 | `syntax` | Invalid unit expression |
| `UNKNOWN_UNIT` | 3 | `unknown_unit` | Unknown unit or prefix |
| `PREFIX_NOT_ALLOWED` | 4 | `prefix_not_allowed` | Prefix refused by the unit |
| `AFFINE_IN_COMPOUND` | 5 | `affine_in_compound` | Absolute temperature in a compound expression |
| `DIMENSION_MISMATCH` | 6 | `dimension_mismatch` | Incompatible dimensions |
| `NO_VALUE` | 7 | `no_value` | Exact limit exceeded or unrepresentable result |
| `NULL_POINTER` | 8 | `null_pointer` | Required pointer is null |
| `PANIC` | 9 | `panic` | Internal panic caught by the default std build |
| `UNKNOWN_ERROR` | 10 | `unknown` | Unrecognized core error |

Unrecognized low-byte values also have the name `unknown`.

You own the error detail. Pass a pointer to this struct as the last argument, or `NULL` to get no detail:

```c
typedef struct RmUnitsglueErrorDetail {
    int32_t code;
    uint32_t set;
    uint64_t expected;
    uint64_t found;
    uint64_t index;
    double expected_value;
    double found_value;
    char field[32];
    char reason[128];
} RmUnitsglueErrorDetail;
```

`code` repeats the returned status. `field` is the name of the C argument that the error is about (or empty). `reason` is the cause in words (or empty). Both strings end with a zero and are cut at a UTF-8 boundary if they are long. A number field is valid only when its bit is in `set`:

| Bit constant (`RM_UNITSGLUE_DETAIL_` prefix) | Value | Field |
|---|---|---|
| `EXPECTED` | 1 | `expected` |
| `FOUND` | 2 | `found` |
| `INDEX` | 4 | `index` |
| `EXPECTED_VALUE` | 8 | `expected_value` |
| `FOUND_VALUE` | 16 | `found_value` |

The library sets `INDEX` for byte positions in unit text. For example, a syntax failure can have argument position -1 and a valid byte offset in `index`. On success, the operation writes its output first and then clears the detail. On an error, the output stays unchanged and the detail is written once.

## Number types

- `double` and `float` hold the floating values. The `_f32` twins use `float` and the `_f32` struct types, and round to binary32.
- Exact integers are split as `RmUnitsglueI128 { uint64_t lo; int64_t hi; }`, which means `hi * 2^64 + lo`. A rational has `num` and `den`; the denominator must not be zero.
- A unit has seven dimension exponents in the order `kg, m, s, A, K, mol, cd`, an exact factor and offset, a power of pi, and an output-only `value` (the factor). The `value` field is ignored on input.
- A conversion stores an exact ratio, a power of pi and a zero point: `target = (source - zero) * ratio * pi^pi`.
- The unit struct input path rejects a nonzero offset, also for `degC` and `degF`. Use `rm_unitsglue_convert_text` for absolute temperature scales. Use `delta_degC` or `delta_degF` for temperature differences.
- Text is UTF-8 bytes plus a `size_t` byte length. It needs no trailing zero. An empty text still needs a pointer that is not null, with length 0.
- Output pointers must be writable. Input pointers must be aligned and valid for the type and length. A null required pointer returns `NULL_POINTER`; the first null pointer in argument order is the one that is named.
- Do not overlap the input, output and detail storage.
- The caller owns all storage. Nothing is allocated, and nothing is returned for you to free. `RmUnitsglueText` points to static, read-only text. It stays valid while the library is loaded.
- The library has no stored state and no last-error slot. Independent calls can run at the same time with separate output and detail storage. Synchronise access to storage that you share between threads.

## Accuracy

The library was compared with results that were made with exact fractions and with high-precision arithmetic. The report lists 3,662 checks of exact, `double` and `float` results, including expected errors. The C library returns the same bits as the Rust core. A test replays the checks through the C functions. The full list is in [the validation report](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/validation-report.json).

## Prebuilt archives

Prebuilt archives are on [the releases page](https://github.com/ricemath/ricemath-units-glue/releases).
Each archive has the header, the shared library, the static library and the license files.

The archive holds every public header of `capi/include/`: `ricemath_unitsglue.h` (the plain calls) and
`ricemath_unitsglue_uncertain.h` (the calls of a value with its standard deviation; it includes the plain header).
The release workflow copies each `capi/include/*.h` and checks the archive list against that folder. Each header
compiles alone and all together in C99 and C++11 before the archive is made.

The archive name is `ricemath-units-glue-capi-<version>-<target>.tar.gz`.
On Windows the archive name ends in `.zip`.

Some archives are built for a fixed processor level. Their names end in `-<level>`, for example
`ricemath-units-glue-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v3.tar.gz`.

| Archive | Processor | Use |
| --- | --- | --- |
| Normal (baseline) archive, name ends in the target | Any processor of the target | Recommended |
| x86-64-v3 archive, Linux and Windows on x86-64 | AVX2, BMI2, FMA and the other v3 features | Only if you know the processor has them |
| x86-64-v4 archive, Linux and Windows on x86-64 | The v3 features and AVX-512 | Only if you know the processor has them |

A program stops on a processor below the level of its archive. To see the level of a processor on Linux, run
`/lib64/ld-linux-x86-64.so.2 --help`: it lists `x86-64-v3 (supported, searched)` for each level that the processor has.
All level builds turn off fused multiply-add, so the results have the same bits as the normal archive.

These targets are supported:

- `x86_64-unknown-linux-gnu`
- `aarch64-unknown-linux-gnu`
- `x86_64-apple-darwin`
- `aarch64-apple-darwin`
- `x86_64-pc-windows-msvc`
- `aarch64-pc-windows-msvc`

Each release has a file named `SHA256SUMS.txt`.
Put it in the folder of the archives.
Then run this command to check the archives:

```sh
sha256sum -c SHA256SUMS.txt
```

## Release notes

### Unreleased

- This C library has 37 exported functions, caller-owned error details and a checked C99 example. Use the C library from this repository.
- This page has a section for every function.

See the [full release notes](https://github.com/ricemath/ricemath-units-glue/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on [the issues page](https://github.com/ricemath/ricemath-units-glue/issues).

## Technical notes

**Exact fields and staged rounding**
A Rational stores an exact signed integer numerator and positive denominator; unit algebra,
conversion records and `convert_exact` use checked exact arithmetic. Representation overflow
is an error. An irrational pi ratio cannot be returned by `convert_exact`.
For the floating functions, staged rounding follows the Rust core: the rational factor is
rounded to the caller's type, to nearest with ties to even. The separately rounded table
value of pi raised to the required power is multiplied in that type, with another rounding.
The zero point is rounded to that type in the source unit. Conversion evaluates
`(value - zero) * rounded_factor` with subtraction and multiplication in that type.
The `_f32` functions use `float` throughout this calculation; their coefficients are not
obtained by narrowing the cached `double` in a Unit. That cache is for the `double` value
of the unit's linear scale, excluding its offset. Exact rational fields remain authoritative.
See the Rust `factor_value` and `convert` method documentation for the error bounds and
normal-coefficient and finite-result requirements. No bound is inferred from display digits.


The header is generated from `capi/src/lib.rs`. It is not written by hand:

```sh
python3 -I tools/gen_capi.py
python3 -I tools/gen_capi.py --check
```

The exact C types and prototypes are in [the generated header](https://github.com/ricemath/ricemath-units-glue/blob/main/capi/include/ricemath_unitsglue.h).
Arguments and outputs in the fixed-function table omit the final optional `detail`.
Each pair uses the same argument order; the `_f32` form uses the float types.

| Fixed C function | Arguments | Return |
|---|---|---|
| `rm_unitsglue_error_kind` | `code` int32 | int32 low byte |
| `rm_unitsglue_error_kind_name` | `code` int32 | static C string |
| `rm_unitsglue_version` | none | static C string |

The batch `converter` and `convert_slice` API is not exported. The core Rust functions behind each pair are `algebra::product`, `algebra::quotient`, `algebra::power`, `algebra::root`, `algebra::factor_value`, `algebra::conversion`, `convert::convert`, `convert::convert_exact`, `format::format_base`, `format::symbol_of`, `lookup::find_unit`, `lookup::find_prefix`, `parse::parse_unit`, `parse::convert_text`, `signature::arguments`, `signature::find_argument` and `signature::check_argument`. Argument role 0 means input and 1 means output. `format_base` writes bytes into your buffer and returns their count through `out`; it does not add a zero. `arguments` copies rows into your buffer; `buf_cap` must hold the whole result.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
