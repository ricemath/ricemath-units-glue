# ricemath.unitsglue, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-units-glue/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-units-glue/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-units-glue/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-units-glue/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-units-glue/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-units-glue/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-units-glue/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-units-glue/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-units-glue/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-units-glue/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-units-glue/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-units-glue/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-units-glue/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-units-glue/blob/main/blood/README.md)

Numbers in engineering have units: metres, feet, pounds, pascals, degrees. A mistake with a unit can ruin a result. This library helps you to avoid that mistake.
It knows many units and how they relate to each other. You give it a number and two units, and it gives you the number in the second unit.
It also refuses a conversion that makes no sense, for example feet into kilograms.

In MATLAB and Octave, you call the library with the package name `ricemath.unitsglue`. For example: `ricemath.unitsglue.convert_text(3, 'ft', 'm')`.
You build the library from a checkout of the repository.

## Install

You need:

- Octave 8 or newer with `mkoctfile`, or MATLAB with a C compiler that `mex` can use (MATLAB R2018a API).
- Rust and `cargo`, to build the C library that the MATLAB functions call.
- Linux. The checks run on Linux. On other systems, use the archive name and the system link flags of that system.

Build the C library, and then the MEX file. A MEX file is a compiled function that MATLAB or Octave can call. Run these commands from the repository root.

```sh
cargo build --offline --locked --release -p ricemath-units-glue-capi
mkdir -p target/matlab
mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_units_glue_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_unitsglue_mex.mex
```

In MATLAB, build with `mex` instead of `mkoctfile`:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_units_glue_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_unitsglue_mex');
```

Then tell MATLAB or Octave where the functions are. This is the import line. There is no `import` command. After it, write `ricemath.unitsglue.` before each function name.

```matlab
addpath(fullfile(pwd(), 'matlab', 'src'), ...
        fullfile(pwd(), 'matlab', 'generated'), fullfile(pwd(), 'target', 'matlab'));
```

Octave can also install the functions as a package. See [Technical notes](#technical-notes).

## Quick start

A program that gets a result. It converts 3 feet to metres.

```matlab
metres = ricemath.unitsglue.convert_text(3, 'ft', 'm');
fprintf('3 ft = %.12g m\n', metres);
```

<!-- expected output of the program above -->
```text
3 ft = 0.9144 m
```

A program that shows an error. A foot is a length and a second is a time, so the conversion fails. The program catches the error and prints its identifier and message.

```matlab
try
    ricemath.unitsglue.convert_text(1, 'ft', 's');
catch err
    fprintf('%s\n', err.identifier);
end
```

<!-- expected output of the program above -->
```text
ricemath:unitsglue:dimension_mismatch
```

## Functions

Each function is a call of the form `ricemath.unitsglue.<name>(...)`. Some functions in the Rust library are not in MATLAB and Octave.

The bulk call `ricemath_unitsglue_call_batch(name, in1, ...)` runs one function on a whole array with one call of the C library; a bad row is NaN and its code is in the status. The name-value arguments `'Summary'`, `'Limits'`, `'Histogram'` and `'FirstRow'` add statistics of the results as a third output (made by the library in the same pass); join two with `ricemath_unitsglue_merge_statistics(a, b)`. See the guide `docs/guide/bulk-data.md`.

Not in this language: convert_slice, converter

Index:

| Function | What it does |
|---|---|
| [`product`](#product) | Unit from two units multiplied. |
| [`quotient`](#quotient) | Unit from one unit divided by another. |
| [`power`](#power) | Unit raised to a whole-number power. |
| [`root`](#root) | Exact root of a unit. |
| [`factor_value`](#factor_value) | Factor of a unit in SI base units. |
| [`conversion`](#conversion) | Exact rule to change one unit to another. |
| [`convert`](#convert) | One value from one unit to another. |
| [`convert_exact`](#convert_exact) | One exact fraction from one unit to another. |
| [`convert_text`](#convert_text) | One value between two unit texts. |
| [`format_base`](#format_base) | Dimension as text in SI base units. |
| [`symbol_of`](#symbol_of) | Table symbol of a unit. |
| [`find_unit`](#find_unit) | Unit from a symbol. |
| [`find_prefix`](#find_prefix) | SI prefix from a symbol. |
| [`parse_unit`](#parse_unit) | Unit from unit text. |
| [`arguments`](#arguments) | Argument list of a function of another ricemath library. |
| [`find_argument`](#find_argument) | One argument of such a function. |
| [`check_argument`](#check_argument) | Check of your unit against an argument. |

Words used in the tables:

- A **unit struct** is the struct that `find_unit` or `parse_unit` gives. It has the fields `exponents`, `factor_num`, `factor_den`, `offset_num`, `offset_den`, `pi` and `value`. `exponents` is seven `int32` numbers, in the order kg, m, s, A, K, mol, cd.
- A **linear unit** has no zero point. `degC` and `degF` are not linear. Use `convert_text` for them.
- A **rational** is a fraction. It is a struct with `num` and `den`. Each of them is a struct with `lo` (`uint64`) and `hi` (`int64`). The number is `hi * 2^64 + lo`.

### `product`

- **In plain words:** Tells you the unit that you get when you multiply two units. Use it to build a new unit, for example force times length gives energy.
- **Call:** `u = ricemath.unitsglue.product(a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | unit struct | none | First unit. | Linear unit. |
  | `b` | unit struct | none | Second unit. | Linear unit. |

- **Result:** A unit struct. `value` is its factor in SI base units.
- **Errors:** `ricemath:unitsglue:invalid_input` when `a` or `b` has a zero point (use a temperature difference unit), or when an exponent, the factor or the power of pi is too large. Correct the input unit.
- **Example:** The area unit from two metres.

  ```matlab
  metre = ricemath.unitsglue.find_unit('m');
  area = ricemath.unitsglue.product(metre, metre);
  fprintf('%.12g\n', area.value);
  fprintf('%s\n', char(ricemath.unitsglue.format_base(area.exponents)'));
  ```

  ```text
  1
  m^2
  ```

- **Method:** It adds the exponents of the dimensions and multiplies the factors, with exact fractions. Single precision: if any input field is `single`, `value` is `single`.

### `quotient`

- **In plain words:** Tells you the unit that you get when you divide one unit by another. Use it for rates, for example metres divided by seconds gives a speed.
- **Call:** `u = ricemath.unitsglue.quotient(a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | unit struct | none | The unit to divide. | Linear unit. |
  | `b` | unit struct | none | The unit to divide by. | Linear unit. |

- **Result:** A unit struct.
- **Errors:** `ricemath:unitsglue:invalid_input` when `a` or `b` has a zero point, or when an exponent, the factor or the power of pi is too large. Correct the input unit.
- **Example:** The speed unit foot per second.

  ```matlab
  foot = ricemath.unitsglue.find_unit('ft');
  second = ricemath.unitsglue.find_unit('s');
  speed = ricemath.unitsglue.quotient(foot, second);
  fprintf('%.12g\n', speed.value);
  fprintf('%s\n', char(ricemath.unitsglue.format_base(speed.exponents)'));
  ```

  ```text
  0.3048
  m*s^-1
  ```

- **Method:** It subtracts the exponents of the dimensions and divides the factors, with exact fractions. Single precision: as for `product`.

### `power`

- **In plain words:** Tells you the unit that you get when you multiply a unit by itself several times. Use it for area (length squared) or volume (length cubed).
- **Call:** `u = ricemath.unitsglue.power(unit, k)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `unit` | unit struct | none | The unit to raise. | Linear unit. |
  | `k` | integer-valued number | none | The exponent. | Whole number, positive, zero or negative. The result must stay inside the limits of the exponents. |

- **Result:** A unit struct.
- **Errors:** `ricemath:unitsglue:invalid_input` when the unit has a zero point, `k` is not a whole number, or the result is too large. Correct the unit or `k`.
- **Example:** The square foot.

  ```matlab
  foot = ricemath.unitsglue.find_unit('ft');
  area = ricemath.unitsglue.power(foot, 2);
  fprintf('%.12g\n', area.value);
  fprintf('%s\n', char(ricemath.unitsglue.format_base(area.exponents)'));
  ```

  ```text
  0.09290304
  m^2
  ```

- **Method:** It multiplies the exponents of the dimension by `k` and raises the factor to the power `k`, with exact fractions. Single precision: as for `product`.

### `root`

- **In plain words:** Tells you the unit whose power is the unit that you give. Use it to go back from an area unit to a length unit.
- **Call:** `u = ricemath.unitsglue.root(unit, n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `unit` | unit struct | none | The unit to take the root of. | Linear unit. |
  | `n` | integer-valued number | none | The degree of the root. | Whole number of 1 or more. |

- **Result:** A unit struct.
- **Errors:** `ricemath:unitsglue:invalid_input` when `n` is less than 1, the unit has a zero point, or the root is not exact (an exponent or the factor has no exact root). Correct `n` or the unit.
- **Example:** The root of a square foot is the foot.

  ```matlab
  foot = ricemath.unitsglue.find_unit('ft');
  area = ricemath.unitsglue.power(foot, 2);
  side = ricemath.unitsglue.root(area, 2);
  fprintf('%.12g\n', side.value);
  fprintf('%s\n', char(ricemath.unitsglue.format_base(side.exponents)'));
  ```

  ```text
  0.3048
  m
  ```

- **Method:** It divides the exponents by `n` and takes the exact root of the factor. Single precision: as for `product`.

### `factor_value`

- **In plain words:** Gives you the number that you multiply by to change a unit to its SI unit. Use it when you want to show the scale of a unit, for example 0.0254 for the inch.
- **Call:** `x = ricemath.unitsglue.factor_value(unit)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `unit` | unit struct | none | The unit to measure. | Linear unit. The factor must be a normal number. |

- **Result:** A `double` (or `single`) number: the factor to SI base units.
- **Errors:** `ricemath:unitsglue:invalid_input` when the unit has a zero point, or `ricemath:unitsglue:no_value` when the factor does not fit the number type. Use another unit.
- **Example:**

  ```matlab
  foot = ricemath.unitsglue.find_unit('ft');
  fprintf('%.12g\n', ricemath.unitsglue.factor_value(foot));
  ```

  ```text
  0.3048
  ```

- **Method:** It rounds the exact factor of the unit once to the number type. Single precision: pass a unit whose fields are `single` and the result is `single`.

### `conversion`

- **In plain words:** Tells you the exact rule to change one unit to another. Use it when you want to see the factor and the zero point, and not change a value yet.
- **Call:** `c = ricemath.unitsglue.conversion(from, to)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `from` | unit struct | none | The unit you have. | Same dimension as `to`. |
  | `to` | unit struct | none | The unit you want. | Same dimension as `from`. |

- **Result:** A struct with the fields `ratio` (rational), `pi` (power of pi) and `zero` (rational, in `from` units). The rule is `target = (source - zero) * ratio * pi^pi`.
- **Errors:** `ricemath:unitsglue:dimension_mismatch` when the dimensions differ; `ricemath:unitsglue:no_value` when the exact numbers are too large. Choose units of the same kind.
- **Example:** The rule from foot to metre.

  ```matlab
  foot = ricemath.unitsglue.find_unit('ft');
  metre = ricemath.unitsglue.find_unit('m');
  c = ricemath.unitsglue.conversion(foot, metre);
  fprintf('%d/%d\n', double(c.ratio.num.lo), double(c.ratio.den.lo));
  ```

  ```text
  381/1250
  ```

- **Method:** It computes the ratio and the zero point from the exact factors and offsets of both units.

### `convert`

- **In plain words:** Changes a number from one unit to another unit of the same kind. Use it for a single value, for example feet to metres or Fahrenheit to Celsius.
- **Call:** `y = ricemath.unitsglue.convert(value, from, to)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `value` | real array, `double` or `single` | `from` | The number to change. | Finite. |
  | `from` | unit struct | none | The unit you have. | Zero point must be zero (use `convert_text` for `degC` and `degF`). |
  | `to` | unit struct | none | The unit you want. | Same dimension as `from`. |

- **Result:** A number or array of the same shape as the inputs, in `to` units. Its class is `single` when any input is `single`, and `double` if not.
- **Errors:** `ricemath:unitsglue:invalid_input` when `value` is not finite; `ricemath:unitsglue:dimension_mismatch` when the dimensions differ; `ricemath:unitsglue:no_value` when the factor or the result is too large or too small. Correct the value or the units.
- **Example:**

  ```matlab
  foot = ricemath.unitsglue.find_unit('ft');
  metre = ricemath.unitsglue.find_unit('m');
  fprintf('%.12g\n', ricemath.unitsglue.convert(3, foot, metre));
  ```

  ```text
  0.9144
  ```

- **Method:** It subtracts the zero point and multiplies by the conversion factor, which the library first computes exactly.

### `convert_exact`

- **In plain words:** Changes a number from one unit to another with no rounding error. Use it when you need the exact fraction as the answer.
- **Call:** `r = ricemath.unitsglue.convert_exact(value, from, to)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `value` | rational struct | `from` | The fraction to change. | Fields fit a signed 128-bit integer. |
  | `from` | unit struct | none | The unit you have. | Same dimension as `to`. |
  | `to` | unit struct | none | The unit you want. | No difference in the power of pi. |

- **Result:** A rational struct, in `to` units.
- **Errors:** `ricemath:unitsglue:dimension_mismatch` when the dimensions differ; `ricemath:unitsglue:no_value` when a step needs a number that is too large; `ricemath:unitsglue:invalid_input` when the conversion includes pi (degrees to radians). Use `convert` for those.
- **Example:** 3 feet in metres, as a fraction.

  ```matlab
  foot = ricemath.unitsglue.find_unit('ft');
  metre = ricemath.unitsglue.find_unit('m');
  three = struct('num', struct('lo', uint64(3), 'hi', int64(0)), ...
                 'den', struct('lo', uint64(1), 'hi', int64(0)));
  r = ricemath.unitsglue.convert_exact(three, foot, metre);
  fprintf('%d/%d\n', double(r.num.lo), double(r.den.lo));
  ```

  ```text
  1143/1250
  ```

- **Method:** It subtracts the zero point and multiplies by the exact conversion factor.

### `convert_text`

- **In plain words:** Changes a number from one unit text to another. Use it when both units come as text from a person, for example `"m"` and `"km"`.
- **Call:** `y = ricemath.unitsglue.convert_text(value, from, to)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `value` | real array, `double` or `single` | `from` | The number to change. | Finite. |
  | `from` | character array | none | Unit text of the unit you have. | One UTF-8 text with no NUL. Rules as for `parse_unit`. |
  | `to` | character array | none | Unit text of the unit you want. | Same dimension as `from`. |

- **Result:** A number or array in `to` units. `degC` and `degF` work here.
- **Errors:** `ricemath:unitsglue:invalid_input` when `value` is not finite; `ricemath:unitsglue:syntax`, `unknown_unit`, `prefix_not_allowed` or `affine_in_compound` for bad unit text; `ricemath:unitsglue:dimension_mismatch` for units of different kinds; `ricemath:unitsglue:no_value` for a result that is too large or too small. Correct the text.
- **Example:**

  ```matlab
  fprintf('%.12g\n', ricemath.unitsglue.convert_text(3, 'ft', 'm'));
  ```

  ```text
  0.9144
  ```

- **Method:** It reads both texts as `parse_unit` does and then converts as `convert` does. Single precision: `convert_text(single(32), 'degF', 'degC')` gives a `single` result.

### `format_base`

- **In plain words:** Writes a dimension as text in SI base units, for example `kg*m^-1*s^-2` for pressure. Use it to show a person what a unit is made of.
- **Call:** `text = ricemath.unitsglue.format_base(d, buf_cap)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | seven `int32` numbers | none | The exponents of kg, m, s, A, K, mol, cd. | Exactly seven. |
  | `buf_cap` | integer-valued number (optional) | bytes | Size of the text buffer. | Default 111. The text must fit. |

- **Result:** A `uint8` column with no trailing zero. Use `char(text')` to get text.
- **Errors:** `ricemath:unitsglue:invalid_input` when `d` does not have seven integers, or the buffer is too small. Give a larger `buf_cap`.
- **Example:** The base units of force.

  ```matlab
  base = ricemath.unitsglue.format_base(int32([1 1 -2 0 0 0 0]));
  fprintf('%s\n', char(base'));
  ```

  ```text
  kg*m*s^-2
  ```

- **Method:** It writes each non-zero exponent in the order kg, m, s, A, K, mol, cd.

### `symbol_of`

- **In plain words:** Gives you the symbol of a unit from the table. Use it to find the name that you show for a unit that you computed.
- **Call:** `s = ricemath.unitsglue.symbol_of(unit)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `unit` | unit struct | none | The unit to name. | Must equal an entry of the unit table. |

- **Result:** Text: the first matching symbol.
- **Errors:** `ricemath:unitsglue:unknown_unit` when no table entry matches. Show `format_base` text instead.
- **Example:**

  ```matlab
  newton = ricemath.unitsglue.parse_unit('kg*m/s^2');
  fprintf('%s\n', ricemath.unitsglue.symbol_of(newton));
  ```

  ```text
  N
  ```

- **Method:** It compares the unit with each entry of the unit table and returns the first match.

### `find_unit`

- **In plain words:** Finds the unit for one symbol, for example `km` or `psi`. Use it when you have a name from the user and you need the unit.
- **Call:** `u = ricemath.unitsglue.find_unit(symbol)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `symbol` | character array | none | One unit symbol, with an SI prefix or without. | Capital letters count. No formula. |

- **Result:** A unit struct.
- **Errors:** `ricemath:unitsglue:unknown_unit` for an empty or unknown symbol; `ricemath:unitsglue:prefix_not_allowed` for a prefix before a unit that takes none (for example `kft`); `ricemath:unitsglue:no_value` when the prefixed factor is too large. Correct the symbol.
- **Example:**

  ```matlab
  km = ricemath.unitsglue.find_unit('km');
  fprintf('%.12g\n', km.value);
  ```

  ```text
  1000
  ```

- **Method:** It looks for the whole symbol in the unit table first, and then tries each prefix before a table symbol.

### `find_prefix`

- **In plain words:** Finds an SI prefix by its symbol, for example `k` or `m`. Use it when you need the power of ten and the name of the prefix.
- **Call:** `p = ricemath.unitsglue.find_prefix(symbol)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `symbol` | character array | none | The prefix symbol. | Must match the whole symbol. |

- **Result:** A struct with the fields `symbol`, `name` and `exponent` (the power of ten).
- **Errors:** `ricemath:unitsglue:unknown_unit` when the symbol is not in the prefix table, or it is empty. Correct the symbol.
- **Example:**

  ```matlab
  p = ricemath.unitsglue.find_prefix('k');
  fprintf('%s %s %d\n', p.symbol, p.name, double(p.exponent));
  ```

  ```text
  k kilo 3
  ```

- **Method:** It looks for the exact symbol in the prefix table.

### `parse_unit`

- **In plain words:** Reads a unit written as text, for example `kg*m/s^2` or `lbf/in^2`, and gives you the unit. Use it when a person types the unit.
- **Call:** `u = ricemath.unitsglue.parse_unit(text)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `text` | character array | none | The unit text. | `*`, `/`, `^` with a whole-number exponent up to 99, spaces, and up to 8 levels of brackets. `degC` and `degF` stand alone. |

- **Result:** A unit struct.
- **Errors:** `ricemath:unitsglue:syntax` when the text breaks the rules; `unknown_unit` for an unknown symbol; `prefix_not_allowed` for a bad prefix; `affine_in_compound` when `degC` or `degF` is part of a longer formula (use `delta_degC` or `delta_degF`); `no_value` when the exact value is too large. Correct the text.
- **Example:**

  ```matlab
  u = ricemath.unitsglue.parse_unit('kg*m/s^2');
  fprintf('%.12g\n', u.value);
  fprintf('%s\n', char(ricemath.unitsglue.format_base(u.exponents)'));
  ```

  ```text
  1
  kg*m*s^-2
  ```

- **Method:** It reads the text from left to right, finds each symbol as `find_unit` does, and combines the units as it goes.

### `arguments`

- **In plain words:** Lists the arguments of one function of another ricemath library, with the unit that its spec states for each. Use it to know which units that function expects.
- **Call:** `rows = ricemath.unitsglue.arguments(krate, function_name, variant, buf_cap)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `krate` | character array | none | The library (Rust crate) name, for example `ricemath-psychro`. | Exact name in the table. |
  | `function_name` | character array | none | The function name. | Exact name in the table. |
  | `variant` | character array | none | The variant, for example `si` or `ip`. | Exact name in the table. |
  | `buf_cap` | integer-valued number | rows | Number of rows to allow. | Large enough for the list. |

- **Result:** A column of argument structs. Each has the fields `krate`, `function`, `variant`, `name`, `role` (0 is input, 1 is output), `stated`, `expression` and `unit`.
- **Errors:** `ricemath:unitsglue:unknown_unit` when a name is not in the table; `invalid_input` when `buf_cap` is too small. Correct the names.
- **Example:**

  ```matlab
  rows = ricemath.unitsglue.arguments('ricemath-psychro', 'calc_from_rel_hum', 'si', 64);
  fprintf('%d\n', numel(rows) > 0);
  ```

  ```text
  1
  ```

- **Method:** It reads the signature table of the other libraries.

### `find_argument`

- **In plain words:** Finds one argument of a function of another ricemath library by its name. Use it when you need the unit of one input.
- **Call:** `a = ricemath.unitsglue.find_argument(krate, function_name, variant, name)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `krate` | character array | none | The library name. | Exact name in the table. |
  | `function_name` | character array | none | The function name. | Exact name in the table. |
  | `variant` | character array | none | The variant. | Exact name in the table. |
  | `name` | character array | none | The argument name. | Exact name in the table. |

- **Result:** One argument struct, with the fields as for `arguments`.
- **Errors:** `ricemath:unitsglue:unknown_unit` when no argument has these names. Correct the names.
- **Example:**

  ```matlab
  a = ricemath.unitsglue.find_argument('ricemath-psychro', 'calc_from_rel_hum', 'si', 't_dry_bulb');
  fprintf('%s %s\n', a.krate, a.name);
  ```

  ```text
  ricemath-psychro t_dry_bulb
  ```

- **Method:** It looks for the four names in the signature table.

### `check_argument`

- **In plain words:** Tells you if the unit of your value fits an argument, and how to convert it. Use it before you pass a value to a function of another library.
- **Call:** `c = ricemath.unitsglue.check_argument(argument, unit)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `argument` | argument struct | none | The result of `find_argument`. | Whole record. |
  | `unit` | unit struct | none | The unit of your value. | Same dimension as the argument. Linear unit. |

- **Result:** A conversion struct (see `conversion`) from your unit to the stated unit of the argument.
- **Errors:** `ricemath:unitsglue:dimension_mismatch` when your unit measures another kind of thing than the argument. Choose another unit.
- **Example:** Call `check_argument` with the result of `find_argument` from the example above and a unit of the same kind. The result is a conversion struct. This call has no printed result on this page.
- **Method:** It computes the conversion from your unit to the stated unit of the argument.

## Errors

The functions use the MATLAB error system.

- With one output, a failure throws an error. Catch it with `try ... catch err ... end`. `err.identifier` is `ricemath:unitsglue:<kind>` and `err.message` says what is wrong.
- With two outputs, `[result, err] = ricemath.unitsglue.root(u, n)` does not throw. On a core error `result` is empty and `err` is a struct. On success `err` is empty.
- The kinds are `invalid_input`, `syntax`, `unknown_unit`, `prefix_not_allowed`, `affine_in_compound`, `dimension_mismatch` and `no_value`.
- The error struct has `status`, `kind_name`, `position`, `field`, `reason` and `message`, and some of `expected`, `found`, `index`, `expected_value` and `found_value`. `position` counts from zero (or is -1). `index` is the byte position in the text.
- Input and shape mistakes (for example a missing argument or a non-finite array) always throw `ricemath:unitsglue:invalid_input`, also with two outputs.

## Number types

- Inputs are full, real arrays. Singleton sizes expand. Other sizes must agree.
- A text input is one character array in UTF-8 with no NUL. A text broadcast returns a cell array.
- The library uses `single` when any numeric input is `single`. If not, it uses `double`. A call with text inputs only gives `double`.
- To use `single` later, set `u.value = single(u.value)`. The integer fields keep the classes `uint64` and `int64`.
- A unit with a zero point (`degC`, `degF`) is not accepted as a unit struct. Use `convert_text`.

## Accuracy

The test compares the result of each call with the result of the Rust library, bit by bit, in `double` and in `single`. It also compares exact records, error codes and error details. The largest error is zero: the bits are the same. The MATLAB layer uses no conversion formula of its own.

## Release notes

Newest first. The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-units-glue/blob/main/CHANGELOG.md).

- **Unreleased:** The MATLAB and Octave functions are available from a checkout of the repository.
- **0.1.1 and 0.1.0:** No MATLAB or Octave change. These releases are for other languages.

## Help

Ask questions and report problems on the [issues page](https://github.com/ricemath/ricemath-units-glue/issues).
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

Unit, conversion, prefix and argument records retain the dimensions and units stated above; status codes, errors and version strings are dimensionless metadata.


These notes are for people who work on the binding.

### How the binding works

The MATLAB and Octave functions call the C library through one MEX gateway. Parsing, arithmetic and conversion stay in the Rust core. Each operation has an unsuffixed C `double` export and a `_f32` C `float` export; the MATLAB name is shared. For example, `product` selects `rm_unitsglue_product` or `rm_unitsglue_product_f32`. `version()` is a fixed helper with no twin. See [the C interface](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/c-api.md) for domains and limits.

### Octave package

`build_pkg(out_dir, mex_file)` stages the sources, generated namespace, supplied MEX binary, DESCRIPTION, generated INDEX and both licence files under `out_dir`. It returns `ricemath-unitsglue-0.1.2.tar.gz` there and refuses an output directory inside the checkout. The archive has a binary for the host Octave ABI and platform. Rebuild it for another host.

```octave
addpath('matlab/pkg');
archive = build_pkg(tempname(), fullfile(pwd(), 'target', 'matlab', 'ricemath_unitsglue_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-unitsglue');
```

`test_pkg.m` installs into a temporary prefix, loads the installed functions, calls a conversion, uninstalls, and cleans up with `onCleanup`.

### Differences between MATLAB and Octave

- The build command differs: `mex` in MATLAB, `mkoctfile --mex` in Octave. The sources are the same.
- The checks run Octave only, because the gate has no MATLAB licence. MATLAB `checkcode` is an owner step (D54).
- Octave can install the functions as a package. MATLAB uses `addpath`.

### Argument table

| C export | MATLAB call | Arguments | Result fields or type |
|---|---|---|---|
| `product`, `product_f32` | `product(a, b)` | Linear unit structs | Unit |
| `quotient`, `quotient_f32` | `quotient(a, b)` | Linear unit structs | Unit |
| `power`, `power_f32` | `power(u, k)` | Linear unit, integer exponent | Unit |
| `root`, `root_f32` | `root(u, n)` | Linear unit, positive integer exact root | Unit |
| `factor_value`, `factor_value_f32` | `factor_value(u)` | Unit | Floating factor |
| `conversion`, `conversion_f32` | `conversion(from, to)` | Units with matching dimensions | Conversion |
| `convert`, `convert_f32` | `convert(value, from, to)` | Finite real value, unit structs | Floating value |
| `convert_exact`, `convert_exact_f32` | `convert_exact(value, from, to)` | Rational value, unit structs; no pi ratio | Rational |
| `format_base`, `format_base_f32` | `format_base(d, buf_cap)` | Seven `int32` exponents; optional byte capacity (111) | `uint8` column, no trailing zero |
| `symbol_of`, `symbol_of_f32` | `symbol_of(u)` | Unit equal to a table entry | Text |
| `find_unit`, `find_unit_f32` | `find_unit(symbol)` | Symbol text, including permitted prefix | Unit |
| `find_prefix`, `find_prefix_f32` | `find_prefix(symbol)` | Prefix symbol text | `symbol`, `name`, `exponent` |
| `parse_unit`, `parse_unit_f32` | `parse_unit(text)` | Unit expression text | Unit |
| `convert_text`, `convert_text_f32` | `convert_text(value, from, to)` | Finite real value, source and target text | Floating value |
| `arguments`, `arguments_f32` | `arguments(krate, function_name, variant, buf_cap)` | Three texts, row capacity | Column of Argument structs |
| `find_argument`, `find_argument_f32` | `find_argument(krate, function_name, variant, name)` | Four texts | Argument |
| `check_argument`, `check_argument_f32` | `check_argument(argument, unit)` | Argument record, caller unit | Conversion |
| **`version`** | `version()` | None | Version text |

`format_base` and `arguments` operate on their whole inputs rather than broadcasting. Numeric and record broadcasts keep the expanded shape. Exact integer limbs keep their integer classes; converting them to double can lose information. Conversions give exact zero at the rounded zero point. Inputs and results must be finite; required nonzero coefficients must be normal. Subnormal results are accepted.

### Checks

Run `tools/gate.sh` from the repository root. It checks generated files with `python3 -I tools/matlab/gen_mex.py --check`, runs available `mh_style`, `mh_lint` and `mh_metric` on `matlab/`, and checks the gateway with the available C lint tools. It then builds the MEX gateway and replays the Rust results under Octave. The MATLAB lint exception forms are `%| pragma Justify(mh_metric, "<metric>", "<reason>");` and `% mh:ignore_style -- <reason>`.

The gate supplies `RICEMATH_UNITS_GLUE_RESULTS` from the Rust results example and runs:

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests');
exit(run_tests());
```

`matlab/tests/run_tests.m` runs every `test_*.m` file's `%!test` blocks. `test_docs.m` runs every example on this page that has an output block after it, and compares the printed text with the block. An output mismatch names the page line. It also checks that every bound function has a section. `test_pkg.m` checks package installation from an isolated temporary prefix. The Octave tests must finish in under one minute.

### Checked example script

The block below is exactly [the example script](https://github.com/ricemath/ricemath-units-glue/blob/main/matlab/examples/example.m).

```matlab
% Print five calls from different modules and one two-output error.
% Copyright (c) 2026 Kevin J. Rice
foot = ricemath.unitsglue.find_unit('ft');
fprintf('foot factor: %.12g\n', foot.value);
area = ricemath.unitsglue.power(foot, 2);
fprintf('square foot factor: %.12g\n', area.value);
metre = ricemath.unitsglue.find_unit('m');
fprintf('3 ft in m: %.12g\n', ricemath.unitsglue.convert(3, foot, metre));
base = ricemath.unitsglue.format_base(foot.exponents);
fprintf('foot base: %s\n', char(base'));
fprintf('32 degF in degC (single): %.12g\n', ...
        ricemath.unitsglue.convert_text(single(32), 'degF', 'degC'));
[result, err] = ricemath.unitsglue.root(foot, 0);
assert(isempty(result));
fprintf(['root error: status=%.12g kind_name=%s position=%.12g ', ...
         'field=%s reason=%s\n'], double(err.status), err.kind_name, ...
        err.position, err.field, err.reason);
```

<!-- expected output of matlab/examples/example.m -->
```text
foot factor: 0.3048
square foot factor: 0.09290304
3 ft in m: 0.9144
foot base: m
32 degF in degC (single): 0
root error: status=513 kind_name=invalid_input position=1 field=n reason=must be 1 or greater
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
