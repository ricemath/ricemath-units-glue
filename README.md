# ricemath-units-glue

**Languages:** [Rust](https://github.com/ricemath/ricemath-units-glue/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-units-glue/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-units-glue/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-units-glue/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-units-glue/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-units-glue/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-units-glue/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-units-glue/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-units-glue/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-units-glue/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-units-glue/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-units-glue/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-units-glue/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-units-glue/blob/main/blood/README.md)

Numbers in engineering have units: metres, feet, pounds, pascals, degrees. A mistake with a unit can ruin a result. This library helps you to avoid that mistake.

The [bibliography](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/bibliography.md) names the source of each function.

It knows many units and how they relate to each other. You give it a number and two units, and it gives you the number in the second unit.
It also refuses a conversion that makes no sense, for example feet into kilograms.
Programmers use it in their own tools, for example in a calculator for roof frames or for air conditioning.
Example: you have a pressure of 30 psi (pounds of force on each square inch). The library tells you that this is about 206 843 pascals. It will not turn 30 psi into metres.

This crate has these features:

- It supports `no_std`.
- It does not allocate memory.
- It has no unsafe code.
- It has `f32` and `f64` forms.
- It gives the same bits on every platform.
- It depends on `libm` for elementary floating-point functions and `ricemath-core` for shared fractions, uncertainty types and bulk statistics.

Ada 2022: see the [Ada user guide](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/ada.md) for the native port.

## Install

For Perl, run `cpanm Math::RiceMath::UnitsGlue`. See the [Perl guide](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/perl.md).

For daily examples with units and printed results, see the [worked examples](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/examples.md).

Run this command:

```sh
cargo add ricemath-units-glue
```

Or add this line below `[dependencies]` in `Cargo.toml`:

```toml
ricemath-units-glue = "0.1"
```

- The crate needs Rust 1.85 or newer. It uses edition 2024.
- It runs on every platform that Rust supports, with the same results.
- For `no_std`, set `default-features = false` on this dependency.

Import the items that you use. For example:

`use ricemath_units_glue::{convert_text, find_unit};`

## Quick start

This program converts Fahrenheit to Celsius.
It also makes a reusable converter from metres to kilometres.
The numbers are test inputs.

```rust
use ricemath_units_glue::{
    Dimension,
    Error,
    convert_text,
    converter,
    find_unit,
};
let celsius = convert_text(32.0_f64, "degF", "degC")?;
assert_eq!(celsius.to_bits(), 0.0_f64.to_bits());
let metres = find_unit("m")?;
let kilometres = find_unit("km")?;
let to_km = converter::<f64>(&metres, &kilometres)?;
let distance = to_km.apply(1000.0)?;
assert!((distance - 1.0).abs() < f64::EPSILON);
assert_eq!(metres.dimension(), Dimension::LENGTH);
Ok::<(), Error>(())
```

This program shows an error.
You cannot convert feet to kilograms, because they have different dimensions.
The function returns `Error::DimensionMismatch`.

```rust
use ricemath_units_glue::{Error, convert_text};
let result = convert_text(1.0_f64, "ft", "kg");
assert!(matches!(result, Err(Error::DimensionMismatch { .. })));
Ok::<(), Error>(())
```

These guides show more tasks:

- [Convert values between SI and US customary units](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/guide/convert-si-and-us-customary-units.md): scalar, exact rational and slice conversion.
- [Convert Celsius, Fahrenheit and temperature differences](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/guide/convert-temperature-scales-and-differences.md): absolute scales and compound units.
- [Parse unit text and look up SI prefixes](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/guide/parse-unit-text-and-si-prefixes.md): expressions such as `kg*m/s^2` and `BTU_IT/(h*ft^2*delta_degF)`.
- [Build unit products, powers and exact roots](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/guide/build-unit-products-powers-and-roots.md): checked unit and dimension arithmetic.
- [Format dimensions as SI base units](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/guide/format-si-base-units.md): caller-owned buffers and table symbols.
- [Check function argument units](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/guide/check-function-argument-units.md): units stated by other ricemath crates' specs.

The [guide index](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/guide/index.md) connects each question to a function.

## Values with a standard deviation

The plain calls above do not change. To convert a value together with its standard deviation, use `uncertain::Measured`, `uncertain::convert_u`, `uncertain::convert_text_u` and `Converter::apply_u`. `Measured` is the shared type of `ricemath_core::measured`, so the ricemath libraries use one type. The standard deviation has the unit of its number. For a temperature unit it is a difference, so it is multiplied by the size of the factor and the offset is never added.

```rust
use ricemath_units_glue::Error;
use ricemath_units_glue::uncertain::{Measured, convert_text_u};
let m = Measured::new(68.0_f64, 1.8)?;
let r = convert_text_u(m, "degF", "degC")?;
assert!((r.value() - 20.0).abs() < 1e-12);
assert!((r.std_dev() - 1.0).abs() < 1e-12);
Ok::<(), Error>(())
```

A `std_dev` that is negative, infinite or NaN is an error that names `std_dev`. The C header is `capi/include/ricemath_unitsglue_uncertain.h`; see the [C guide](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/c-api.md).

## Bulk calls

The bulk call is also in R (`call_batch`), MATLAB (`ricemath_unitsglue_call_batch`) Fortran (`rm_bulk_convert`), Go (`CallBatch`), Java (`callBatch`) C# (`CallBatch`) and JavaScript (wasm) (`bulk.convert`); see the bulk guide. The same pass gives statistics in these seven languages: R (`call_batch` with `summary = TRUE`), MATLAB (`'Summary', true`), Fortran (`stats`), Go (`CallBatchStats`), Java (`callBatchStats`), C# (`CallBatch` with `statistics`) and JavaScript (`{ statistics: true }`). The calls with no statistics do not change.

To convert a whole column, use `bulk::call_batch`: one call runs `convert`, `convert_u` or `factor_value` on many rows. A bad row has NaN and a status that is not 0; an input of length 1 is used for every row. In one measured run a loop of single calls took about 900 ns for each row and one bulk call took about 13 to 18 ns. See [the bulk guide](https://github.com/ricemath/ricemath-units-glue/tree/main/docs/guide/bulk-data.md) and [the benchmarks](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/benchmarks.md). A bulk call has no formula of its own: each row uses the plain function, and its sources are in [the function list](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/functions.md). Statistics come in the same pass: `bulk::call_batch_stats` in Rust, `rm_unitsglue_call_batch_stats` in C, and `call_array` or `call_batch` with `summary=True`, `limits`, `histogram`, `groups` or `values=False` in Python. They describe the results of the formula, not the uncertainty of the inputs; a failed row is counted and left out; a percentile from a histogram is a range between two bin edges.

## Functions

Values are plain numbers. You give the units at run time.
Each function below returns `Result<…, Error>`.
Click a name to read its section.

Words to know:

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

A `Unit` stores a dimension, an exact rational factor, an offset and an integer power of pi.
The SI mapping is `si = (value + offset) * factor * pi^pi`.
A conversion map is `target = (source - zero) * ratio * pi^pi`.
`zero` is in source units.
The ratio is in target units for each source unit.

The last two columns give the largest error that the validation report records for the function.
The unit of the error is `eps * scale + tiny`. `exact` means that the texts are equal.
The [Accuracy](#accuracy) section explains it.

- [`product`](#product): gives product of units; domain Linear units; i128 factors, i32 exponents, pi power ≤ 4; method Checked rational multiplication; largest error f64 exact, f32 exact.
- [`quotient`](#quotient): gives quotient of units; domain Linear units; same exact limits as product; method Checked rational division; largest error f64 exact, f32 exact.
- [`power`](#power): gives integer power of a unit; domain Linear unit; integer power; exact limits; method Checked integer exponentiation; largest error f64 exact, f32 exact.
- [`root`](#root): gives exact root of a unit; domain Linear unit; n ≥ 1; exact dimension, factor and pi root; method Exact integer roots; largest error f64 exact, f32 exact.
- [`find_unit`](#find_unit): gives unit of a symbol or prefixed symbol; domain 58 table symbols; prefixes on permitted units; method Exact symbol, then da, then one character; largest error f64 exact, f32 exact.
- [`find_prefix`](#find_prefix): gives prefix of a symbol; domain 25 prefix symbols; whole symbol match; method Scan prefix table; largest error f64 exact, f32 exact.
- [`parse_unit`](#parse_unit): gives unit of unit text with typed byte errors; domain Explicit operators; exponent ≤ 99; nesting ≤ 8; affine alone; method Recursive descent, evaluate left to right; largest error f64 exact, f32 exact.
- [`convert`](#convert): gives value in another unit of the same dimension; domain Finite values; normal coefficients; finite result; method (value − zero) × ratio; largest error f64 9.630e-1, f32 1.299e0.
- [`convert_exact`](#convert_exact): gives exact rational value in another unit; domain Matching dimensions; no pi; i128 arithmetic; method Rational (value − zero) × ratio; largest error f64 exact, f32 exact.
- [`convert_text`](#convert_text): gives value converted between two unit texts; domain Parser and scalar conversion domains; method Parse both units, then convert; largest error f64 8.015e-1, f32 8.701e-1.
- [`converter`](#converter): gives conversion object with rounded ratio and zero; domain Conversion domain; valid normal coefficients; method Round coefficients once; largest error f64 9.630e-1, f32 1.299e0.
- [`convert_slice`](#convert_slice): gives slice converted in place, all or nothing; domain Finite values and results; no writes on error; method Check inputs and results, then write; largest error f64 9.630e-1, f32 1.299e0.
- [`factor_value`](#factor_value): gives unit factor as f32 or f64; domain Factor representable and normal in the type; method Round rational, multiply rounded pi power; largest error f64 8.015e-1, f32 8.303e-1.
- [`conversion`](#conversion): gives exact map between units; domain Matching dimensions; exact ratio fits i128; method Exact ratio and source zero point; largest error f64 exact, f32 exact.
- [`format_base`](#format_base): gives sI base form into a caller buffer; domain Every i32 exponent; sufficient buffer; method Ordered base symbols joined by *; largest error f64 exact, f32 exact.
- [`symbol_of`](#symbol_of): gives symbol of the first equal table unit; domain Unit equal to a table row; aliases use first row; method First equal row in UNITS; largest error f64 exact, f32 exact.
- [`arguments`](#arguments): gives stated argument units of another crate function; domain 314 psychro rows, si/ip; exact names; method Contiguous run of ARGUMENTS; largest error f64 exact, f32 exact.
- [`find_argument`](#find_argument): gives one argument and its stated unit; domain Known crate, function, variant and argument; method First name match in the run; largest error f64 exact, f32 exact.
- [`check_argument`](#check_argument): gives exact map from caller unit to stated unit; domain Matching argument dimension; exact map fits; method algebra::conversion to stated unit; largest error f64 exact, f32 exact.

The root types include `Dimension`, `Rational`, `Unit`, `Conversion`, `Converter`, `Argument`,
`UnitDef`, `Prefix`, `Kind`, `Role`, `Float` and `Error`.
`UNITS`, `PREFIXES` and `ARGUMENTS` give the generated tables.
The table of signatures contains stated units from `ricemath-psychro` (`si` and `ip`).
The argument functions check units only. They do not run the other crate.
Each section documents `f32` and `f64` together: use the type parameter or a number suffix such as `1.0_f32`.

### `product`

- **In plain words:** Tells you the unit that you get when you multiply two units. Use it to build a new unit, for example force times length gives energy.
- **Call:**

```text
pub fn product(a: &Unit, b: &Unit) -> Result<Unit, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| a | `&Unit` | any, not affine | The first unit. | Not `degC` or `degF`. |
| b | `&Unit` | any, not affine | The second unit. | Not `degC` or `degF`. |

- **Result:** `Unit`. It is a new unit with the sum of the dimension exponents and the product of the factors.
- **Errors:**

  - `InvalidInput`: An operand is an affine unit (`degC` or `degF`). Use `delta_degC` or `delta_degF` for a temperature difference.
  - `NoValue`: An exact factor does not fit `i128`, an exponent does not fit `i32`, or the power of pi is outside the limit of 4. Use units with smaller factors or exponents.

- **Example:**

```rust
use ricemath_units_glue::{Error, find_unit, format_base, product};
let force = find_unit("N")?;
let length = find_unit("m")?;
let energy = product(&force, &length)?;
let mut buffer = [0_u8; 32];
println!("{}", format_base(energy.dimension(), &mut buffer)?);
Ok::<(), Error>(())
```

Printed result:

```text
kg*m^2*s^-2
```

- **Method:** It adds the exponents of the dimensions and multiplies the factors, with exact fractions.

A `Unit` holds a dimension, an exact rational factor, an offset and an integer power of pi.
The SI value of `value` in a unit is `(value + offset) * factor * pi^pi`.
Read a unit with `dimension()`, `factor()`, `offset()` and `pi()`.
A `Dimension` has one public field, `exponents: [i32; 7]`.
The exponents are for `kg`, `m`, `s`, `A`, `K`, `mol` and `cd`, in this order.
`Dimension` also has constants such as `LENGTH`, `MASS`, `PRESSURE` and `DIMENSIONLESS`.

### `quotient`

- **In plain words:** Tells you the unit that you get when you divide one unit by another. Use it for rates, for example metres divided by seconds gives a speed.
- **Call:**

```text
pub fn quotient(a: &Unit, b: &Unit) -> Result<Unit, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| a | `&Unit` | any, not affine | The unit to divide. | Not `degC` or `degF`. |
| b | `&Unit` | any, not affine | The divisor unit. | Not `degC` or `degF`. |

- **Result:** `Unit`. It is a new unit with the difference of the dimension exponents and the quotient of the factors.
- **Errors:**

  - `InvalidInput`: An operand is an affine unit (`degC` or `degF`). Use `delta_degC` or `delta_degF` for a temperature difference.
  - `NoValue`: An exact factor does not fit `i128`, an exponent does not fit `i32`, or the power of pi is outside the limit of 4. Use units with smaller factors or exponents.

- **Example:**

```rust
use ricemath_units_glue::{Error, find_unit, format_base, quotient};
let length = find_unit("m")?;
let time = find_unit("s")?;
let speed = quotient(&length, &time)?;
let mut buffer = [0_u8; 32];
println!("{}", format_base(speed.dimension(), &mut buffer)?);
Ok::<(), Error>(())
```

Printed result:

```text
m*s^-1
```

- **Method:** It subtracts the exponents of the dimensions and divides the factors, with exact fractions.

### `power`

- **In plain words:** Tells you the unit that you get when you multiply a unit by itself several times. Use it for area (length squared) or volume (length cubed).
- **Call:**

```text
pub fn power(u: &Unit, k: i32) -> Result<Unit, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| u | `&Unit` | any, not affine | The unit to raise. | Not `degC` or `degF`. |
| k | `i32` | none | The integer power. | The result must stay inside the exponent limits. |

- **Result:** `Unit`. It is a new unit with the exponents multiplied by `k` and the factor raised to the power `k`.
- **Errors:**

  - `InvalidInput`: An operand is an affine unit (`degC` or `degF`). Use `delta_degC` or `delta_degF` for a temperature difference.
  - `NoValue`: An exact factor does not fit `i128`, an exponent does not fit `i32`, or the power of pi is outside the limit of 4. Use units with smaller factors or exponents.

- **Example:**

```rust
use ricemath_units_glue::{Error, find_unit, format_base, power};
let length = find_unit("m")?;
let volume = power(&length, 3)?;
let mut buffer = [0_u8; 32];
println!("{}", format_base(volume.dimension(), &mut buffer)?);
Ok::<(), Error>(())
```

Printed result:

```text
m^3
```

- **Method:** It multiplies the exponents of the dimension by `k` and raises the factor to the power `k`, with exact fractions.

### `root`

- **In plain words:** Tells you the unit whose power is the unit that you give. Use it to go back from an area unit to a length unit.
- **Call:**

```text
pub fn root(u: &Unit, n: i32) -> Result<Unit, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| u | `&Unit` | any, not affine | The unit to take the root of. | Not `degC` or `degF`. |
| n | `i32` | none | The degree of the root. | 1 or more. |

- **Result:** `Unit`. It is the unit whose `n`-th power is `u`.
- **Errors:**

  - `InvalidInput`: `u` is affine, `n` is less than 1, or the root is not exact (an exponent or the power of pi is not a multiple of `n`, or the factor has no exact root). Use a unit that is not affine, `n` of 1 or more, and a unit that has an exact root.

- **Example:**

```rust
use ricemath_units_glue::{Error, find_unit, format_base, power, root};
let length = find_unit("m")?;
let area = power(&length, 2)?;
let side = root(&area, 2)?;
let mut buffer = [0_u8; 32];
println!("{}", format_base(side.dimension(), &mut buffer)?);
Ok::<(), Error>(())
```

Printed result:

```text
m
```

- **Method:** It divides the exponents by `n` and takes the exact root of the factor.

### `find_unit`

- **In plain words:** Finds the unit for one symbol, for example `km` or `psi`. Use it when you have a name from the user and you need the unit.
- **Call:**

```text
pub fn find_unit(symbol: &str) -> Result<Unit, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| symbol | `&str` | none | One unit symbol, with an SI prefix or without. | Case-sensitive. The whole symbol is tried first, then a prefix. |

- **Result:** `Unit`. The unit of the symbol.
- **Errors:**

  - `UnknownUnit`: The symbol is empty or not in the table. Use a symbol of the table `UNITS`.
  - `PrefixNotAllowed`: A prefix stands before a unit that takes none, for example `kft` or `mkg`. Remove the prefix. Use `mg` for milligrams.
  - `NoValue`: The factor of the prefixed unit is too large. Use a smaller prefix.

- **Example:**

```rust
use ricemath_units_glue::{Error, find_unit};
let kilometre = find_unit("km")?;
println!("{}", kilometre.factor());
Ok::<(), Error>(())
```

Printed result:

```text
1000
```

- **Method:** It looks for the whole symbol in the unit table first, and then tries each prefix before a table symbol.

`UNITS` is the table of 58 units. Each row is a `UnitDef` with `symbol`, `name`, `kind`, `prefixable` and `unit`.
`kind` is a `Kind`, the group of the unit.

### `find_prefix`

- **In plain words:** Finds an SI prefix by its symbol, for example `k` or `m`. Use it when you need the power of ten and the name of the prefix.
- **Call:**

```text
pub fn find_prefix(symbol: &str) -> Result<&'static Prefix, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| symbol | `&str` | none | A prefix symbol, for example `k`. | The whole text must match one of the 25 prefix symbols. |

- **Result:** `&'static Prefix`. A row of `PREFIXES` with three fields: `symbol: &str`, `name: &str` and `exponent: i32` (the power of ten).
- **Errors:**

  - `UnknownUnit`: The symbol is empty or not in the prefix table. Use a symbol of the table `PREFIXES`. `µ` and `u` each mean micro.

- **Example:**

```rust
use ricemath_units_glue::{Error, find_prefix};
let prefix = find_prefix("k")?;
println!("{} {} {}", prefix.symbol, prefix.name, prefix.exponent);
Ok::<(), Error>(())
```

Printed result:

```text
k kilo 3
```

- **Method:** It looks for the exact symbol in the prefix table.

### `parse_unit`

- **In plain words:** Reads a unit written as text, for example `kg*m/s^2` or `lbf/in^2`, and gives you the unit. Use it when a person types the unit.
- **Call:**

```text
pub fn parse_unit(text: &str) -> Result<Unit, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| text | `&str` | none | Unit text, for example `kg*m/s^2`. | `*` and `/` from left to right; `^` with a signed integer of at most 99; brackets nested to at most 8; `1`; ASCII spaces. `degC` and `degF` only alone. |

- **Result:** `Unit`. The unit of the text.
- **Errors:**

  - `Syntax`: The text breaks the grammar, the nesting limit of 8, or the exponent limit of 99. Correct the text at the byte `position`.
  - `UnknownUnit`: A symbol is not in the unit table. Correct the symbol at `position`. Symbols are case-sensitive.
  - `PrefixNotAllowed`: A prefix stands before a unit that takes none, for example `kft`. Remove the prefix, or use another unit.
  - `AffineInCompound`: `degC` or `degF` is part of a longer formula. Use `delta_degC` or `delta_degF` in a formula.
  - `NoValue`: An exact value is too large. Use smaller units.

- **Example:**

```rust
use ricemath_units_glue::{Error, format_base, parse_unit};
let newton = parse_unit("kg*m/s^2")?;
let mut buffer = [0_u8; 32];
println!("{}", format_base(newton.dimension(), &mut buffer)?);
Ok::<(), Error>(())
```

Printed result:

```text
kg*m*s^-2
```

- **Method:** It reads the text from left to right, finds each symbol with `find_unit`, and combines the units as it goes.

### `convert`

- **In plain words:** Changes a number from one unit to another unit of the same kind. Use it for a single value, for example feet to metres or Fahrenheit to Celsius.
- **Call:**

```text
pub fn convert<T: Float>(
    value: T,
    from: &Unit,
    to: &Unit,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| value | `T` (`f32` or `f64`) | `from` | The number to convert. | Finite. |
| from | `&Unit` | any | The unit of `value`. | Same dimension as `to`. |
| to | `&Unit` | any | The unit of the result. | Same dimension as `from`. |

- **Result:** `T`. The value in the unit `to`.
- **Errors:**

  - `InvalidInput`: `value` is NaN or infinite. Give a finite number.
  - `DimensionMismatch`: The dimensions of `from` and `to` differ. Convert only between units of the same kind, for example length to length.
  - `NoValue`: A coefficient is not normal in the number type, or the result is not finite. Use `f64`, or scale the value.

- **Example:**

```rust
use ricemath_units_glue::{Error, convert, find_unit};
let psi = find_unit("psi")?;
let pascal = find_unit("Pa")?;
let value = convert(30.0_f64, &psi, &pascal)?;
println!("{value:.1}");
Ok::<(), Error>(())
```

Printed result:

```text
206842.7
```

- **Method:** It subtracts the zero point and multiplies by the conversion factor, which the library first computes exactly.

`Float` is the trait of `f32` and `f64`. A function with `T: Float` works with both types.

### `convert_exact`

- **In plain words:** Changes a number from one unit to another with no rounding error. Use it when you need the exact fraction as the answer.
- **Call:**

```text
pub fn convert_exact(
    value: Rational,
    from: &Unit,
    to: &Unit,
) -> Result<Rational, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| value | `Rational` | `from` | The exact number to convert. | Numerator and denominator fit `i128`. |
| from | `&Unit` | any | The unit of `value`. | Same dimension as `to`; no pi. |
| to | `&Unit` | any | The unit of the result. | Same dimension as `from`; no pi. |

- **Result:** `Rational`. The exact value in the unit `to`.
- **Errors:**

  - `DimensionMismatch`: The dimensions of `from` and `to` differ. Convert only between units of the same kind, for example length to length.
  - `NoValue`: A step needs a number that does not fit `i128`, or the conversion needs pi (for example degrees to radians). Use `convert` when pi is part of the conversion.

- **Example:**

```rust
use ricemath_units_glue::{Error, Fraction, convert_exact, find_unit};
let foot = find_unit("ft")?;
let metre = find_unit("m")?;
let one = Fraction::from_int(1);
println!("{}", convert_exact(one, &foot, &metre)?);
Ok::<(), Error>(())
```

Printed result:

```text
381/1250
```

- **Method:** It subtracts the zero point and multiplies by the exact conversion factor.

A `Rational` is an exact fraction with `i128` parts. Its denominator is positive and it has lowest terms.
Make one with `Rational::new(num, den)` or `Rational::from_int(n)`. Read it with `numer()` and `denom()`.
`Rational::ZERO` and `Rational::ONE` are constants.

### `convert_text`

- **In plain words:** Changes a number from one unit text to another. Use it when both units come as text from a person, for example `"m"` and `"km"`.
- **Call:**

```text
pub fn convert_text<T: Float>(
    value: T,
    from: &str,
    to: &str,
) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| value | `T` (`f32` or `f64`) | `from` | The number to convert. | Finite. |
| from | `&str` | none | Unit text of `value`. | As for `parse_unit`. |
| to | `&str` | none | Unit text of the result. | As for `parse_unit`. |

- **Result:** `T`. The value in the unit `to`.
- **Errors:**

  - `InvalidInput`: `value` is NaN or infinite. Give a finite number.
  - `Syntax`: The text breaks the grammar, the nesting limit of 8, or the exponent limit of 99. Correct the text at the byte `position`.
  - `UnknownUnit`: A symbol is not in the unit table. Correct the symbol at `position`. Symbols are case-sensitive.
  - `PrefixNotAllowed`: A prefix stands before a unit that takes none, for example `kft`. Remove the prefix, or use another unit.
  - `AffineInCompound`: `degC` or `degF` is part of a longer formula. Use `delta_degC` or `delta_degF` in a formula.
  - `DimensionMismatch`: The dimensions of `from` and `to` differ. Convert only between units of the same kind, for example length to length.
  - `NoValue`: A coefficient is not normal in the number type, or the result is not finite. Use `f64`, or scale the value.

- **Example:**

```rust
use ricemath_units_glue::{Error, convert_text};
let fahrenheit = convert_text(100.0_f64, "degC", "degF")?;
println!("{fahrenheit}");
Ok::<(), Error>(())
```

Printed result:

```text
212
```

- **Method:** It reads both texts with `parse_unit` and then calls `convert`.

### `converter`

- **In plain words:** Prepares one conversion that you use many times. Use it when you convert a large amount of numbers between the same two units.
- **Call:**

```text
pub fn converter<T: Float>(
    from: &Unit,
    to: &Unit,
) -> Result<Converter<T>, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| from | `&Unit` | any | The source unit. | Same dimension as `to`. |
| to | `&Unit` | any | The target unit. | Same dimension as `from`. |

- **Result:** `Converter<T>`. It keeps a rounded ratio and a rounded zero point. Its fields are private. Its methods are `ratio()` and `zero()` (both give `T`) and `apply(value: T) -> Result<T, Error>`. `apply` gives the same bits as `convert`. It gives `InvalidInput` for a value that is not finite and `NoValue` for a result that is not finite.
- **Errors:**

  - `DimensionMismatch`: The dimensions of `from` and `to` differ. Convert only between units of the same kind, for example length to length.
  - `NoValue`: The ratio or the zero point is not normal in `T`, or too large. Use `f64`, or other units.

- **Example:**

```rust
use ricemath_units_glue::{Error, converter, find_unit};
let metre = find_unit("m")?;
let kilometre = find_unit("km")?;
let to_km = converter::<f64>(&metre, &kilometre)?;
println!(
"{} {} {}",
to_km.ratio(),
to_km.zero(),
to_km.apply(2500.0)?
);
Ok::<(), Error>(())
```

Printed result:

```text
0.001 0 2.5
```

- **Method:** It computes the exact conversion once and rounds the factor and the zero point once.

### `convert_slice`

- **In plain words:** Converts a whole list of numbers in place. Use it for a column of data. Either all numbers change or none changes.
- **Call:**

```text
pub fn convert_slice<T: Float>(
    values: &mut [T],
    from: &Unit,
    to: &Unit,
) -> Result<(), Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| values | `&mut [T]` | `from` | The numbers to convert in place. | All finite. It can be empty. |
| from | `&Unit` | any | The source unit. | Same dimension as `to`. |
| to | `&Unit` | any | The target unit. | Same dimension as `from`. |

- **Result:** `()`. On success every number is in the unit `to`. On error no number changes.
- **Errors:**

  - `InvalidInput`: `value` is NaN or infinite. Give a finite number.
  - `DimensionMismatch`: The dimensions of `from` and `to` differ. Convert only between units of the same kind, for example length to length.
  - `NoValue`: A coefficient is not normal in the number type, or the result is not finite. Use `f64`, or scale the value.

- **Example:**

```rust
use ricemath_units_glue::{Error, convert_slice, find_unit};
let celsius = find_unit("degC")?;
let fahrenheit = find_unit("degF")?;
let mut values = [0.0_f64, 100.0];
convert_slice(&mut values, &celsius, &fahrenheit)?;
println!("{values:?}");
Ok::<(), Error>(())
```

Printed result:

```text
[32.0, 212.0]
```

- **Method:** It checks all numbers and all results first, and then writes the results.

### `factor_value`

- **In plain words:** Gives you the number that you multiply by to change a unit to its SI unit. Use it when you want to show the scale of a unit, for example 0.0254 for the inch.
- **Call:**

```text
pub fn factor_value<T: Float>(u: &Unit) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| u | `&Unit` | any | The unit. | Its factor and power of pi must be normal in `T`. |

- **Result:** `T`. The factor of the unit, in SI units, rounded once. It includes the power of pi.
- **Errors:**

  - `NoValue`: The factor is outside the range of `T`, or not a normal number (for `f32`, below about 1.18e-38). Use `f64`, or use `conversion` for the exact value.

- **Example:**

```rust
use ricemath_units_glue::{Error, factor_value, find_unit};
let inch = find_unit("in")?;
println!("{}", factor_value::<f64>(&inch)?);
Ok::<(), Error>(())
```

Printed result:

```text
0.0254
```

- **Method:** It rounds the exact fraction once to the number type.

### `conversion`

- **In plain words:** Tells you the exact rule to change one unit to another. Use it when you want to see the factor and the zero point, and not change a value yet.
- **Call:**

```text
pub fn conversion(from: &Unit, to: &Unit) -> Result<Conversion, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| from | `&Unit` | any, affine allowed | The source unit. | Same dimension as `to`. |
| to | `&Unit` | any, affine allowed | The target unit. | Same dimension as `from`. |

- **Result:** `Conversion`. The exact map `target = (source - zero) * ratio * pi^pi`. Read it with `ratio()` (`Rational`), `zero()` (`Rational`, in source units) and `pi()` (`i32`).
- **Errors:**

  - `DimensionMismatch`: The dimensions of `from` and `to` differ. Convert only between units of the same kind, for example length to length.
  - `NoValue`: A part of the map does not fit `i128`, or the powers of pi differ and one unit is affine. Use other units.

- **Example:**

```rust
use ricemath_units_glue::{Error, conversion, find_unit};
let fahrenheit = find_unit("degF")?;
let celsius = find_unit("degC")?;
let map = conversion(&fahrenheit, &celsius)?;
println!("{} {} {}", map.ratio(), map.zero(), map.pi());
Ok::<(), Error>(())
```

Printed result:

```text
5/9 32 0
```

- **Method:** It divides the factors of the two units and finds the zero point with exact fractions.

### `format_base`

- **In plain words:** Writes a dimension as text in SI base units, for example `kg*m^-1*s^-2` for pressure. Use it to show a person what a unit is made of.
- **Call:**

```text
pub fn format_base(d: Dimension, buf: &mut [u8]) -> Result<&str, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| d | `Dimension` | none | The dimension to write. | Any `i32` exponents. |
| buf | `&mut [u8]` | bytes | A buffer that you own. | Long enough for the text. |

- **Result:** `&str`. A part of `buf`: the SI base symbols that have an exponent, joined by `*`, with `^` and the exponent when it is not 1. A dimension with no exponents gives `1`.
- **Errors:**

  - `InvalidInput`: `buf` is too short. The `name` field is `buf`. Give a longer buffer. 32 bytes are enough for usual units.

- **Example:**

```rust
use ricemath_units_glue::{Dimension, Error, format_base};
let mut buffer = [0_u8; 32];
println!("{}", format_base(Dimension::PRESSURE, &mut buffer)?);
Ok::<(), Error>(())
```

Printed result:

```text
kg*m^-1*s^-2
```

- **Method:** It writes the SI base symbols that have an exponent, joined by `*`, with `^` and the exponent when it is not 1.

### `symbol_of`

- **In plain words:** Gives you the symbol of a unit from the table. Use it to find the name that you show for a unit that you computed.
- **Call:**

```text
pub fn symbol_of(u: &Unit) -> Result<&'static str, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| u | `&Unit` | any | The unit. | It must equal a unit of the table. |

- **Result:** `&'static str`. The symbol of the first table row that equals the unit.
- **Errors:**

  - `InvalidInput`: No table unit equals `u`. Show the unit with `format_base` instead.

- **Example:**

```rust
use ricemath_units_glue::{Error, find_unit, symbol_of};
let unit = find_unit("Btu")?;
println!("{}", symbol_of(&unit)?);
Ok::<(), Error>(())
```

Printed result:

```text
BTU_IT
```

- **Method:** It returns the first table row that equals the unit in dimension, factor, power of pi and offset.

### `arguments`

- **In plain words:** Lists the arguments of one function of another ricemath library, with the unit that its spec states for each. Use it to know which units that function expects.
- **Call:**

```text
pub fn arguments(
    krate: &str,
    function: &str,
    variant: &str,
) -> Result<&'static [Argument], Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| krate | `&str` | none | The package name, for example `ricemath-psychro`. | Exact; case counts. |
| function | `&str` | none | The function name. | Exact. |
| variant | `&str` | none | `si` or `ip`. | Exact. |

- **Result:** `&'static [Argument]`. One row for each argument. An `Argument` has `krate`, `function`, `variant`, `role` (`Role::Input` or `Role::Output`), `name`, `stated` (the unit text as the spec states it), `expression` (the same unit in the grammar of this crate) and `unit` (a `Unit`).
- **Errors:**

  - `InvalidInput`: The package, the function or the variant is not in the table. The `name` field says which. Use names of the table `ARGUMENTS`.

- **Example:**

```rust
use ricemath_units_glue::{Error, arguments};
let rows = arguments("ricemath-psychro", "calc_from_rel_hum", "si")?;
println!("{}", rows.len());
println!(
"{}",
rows.iter()
.map(|row| row.name)
.collect::<Vec<_>>()
.join(" ")
);
Ok::<(), Error>(())
```

Printed result:

```text
10
t_dry_bulb rel_hum pressure hum_ratio t_wet_bulb t_dew_point vap_pres moist_air_enthalpy moist_air_volume degree_of_saturation
```

- **Method:** It looks for the package, the function and the variant in the table, in this order.

### `find_argument`

- **In plain words:** Finds one argument of a function of another ricemath library by its name. Use it when you need the unit of one input.
- **Call:**

```text
pub fn find_argument(
    krate: &str,
    function: &str,
    variant: &str,
    name: &str,
) -> Result<&'static Argument, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| krate, function, variant | `&str` | none | As for `arguments`. | Exact. |
| name | `&str` | none | The argument name. | Exact. |

- **Result:** `&'static Argument`. The first argument with that name.
- **Errors:**

  - `InvalidInput`: The package, the function or the variant is not in the table, or the function has no argument of that name. Use names of the table `ARGUMENTS`.

- **Example:**

```rust
use ricemath_units_glue::{Error, find_argument};
let argument = find_argument(
    "ricemath-psychro",
    "calc_from_rel_hum",
    "si",
    "t_dry_bulb",
)?;
println!("{} {}", argument.name, argument.stated);
Ok::<(), Error>(())
```

Printed result:

```text
t_dry_bulb degC
```

- **Method:** It calls `arguments` and takes the first argument with that name.

### `check_argument`

- **In plain words:** Tells you if the unit of your value fits an argument, and how to convert it. Use it before you pass a value to a function of another library.
- **Call:**

```text
pub fn check_argument(
    argument: &Argument,
    unit: &Unit,
) -> Result<Conversion, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| argument | `&Argument` | none | One argument from `arguments` or `find_argument`. | None. |
| unit | `&Unit` | any | The unit of your value. | Same dimension as the argument. |

- **Result:** `Conversion`. The exact map from `unit` to the stated unit of the argument.
- **Errors:**

  - `DimensionMismatch`: The dimensions of `from` and `to` differ. Convert only between units of the same kind, for example length to length.
  - `NoValue`: A part of the map does not fit `i128`. Use other units.

- **Example:**

```rust
use ricemath_units_glue::{
    Error,
    check_argument,
    find_argument,
    find_unit,
};
let argument = find_argument(
    "ricemath-psychro",
    "calc_from_rel_hum",
    "si",
    "t_dry_bulb",
)?;
let caller = find_unit("degF")?;
let map = check_argument(argument, &caller)?;
println!("{} {}", map.ratio(), map.zero());
Ok::<(), Error>(())
```

Printed result:

```text
5/9 32
```

- **Method:** It calls `conversion` from your unit to the unit of the argument.

## Errors

`Error` is a non-exhaustive enum. Include a fallback arm when you match it.
A position is a UTF-8 byte offset from the start of the unit text.

| Error | When it is returned |
|---|---|
| `InvalidInput { name, reason }` | NaN or infinity in value conversions; affine operands in algebra; invalid or inexact roots; unknown signature names; no matching `symbol_of` row; insufficient `format_base` buffer. |
| `Syntax { position, reason }` | Unit text violates the parser grammar, nesting limit or text-exponent limit. |
| `UnknownUnit { position }` | A symbol or prefix lookup has no match. |
| `PrefixNotAllowed { position }` | A prefix precedes a unit that refuses it, e.g. `mkg` or `kft`. |
| `AffineInCompound { position }` | Absolute `degC` or `degF` occurs in a compound expression. |
| `DimensionMismatch { from, to }` | Conversion or argument checking uses incompatible dimensions. |
| `NoValue { reason }` | Exact arithmetic or exponents overflow, pi powers exceed the supported table, a required float factor is unrepresentable, a result is nonfinite, or `convert_exact` requires pi. |

Symbols are case-sensitive.
The lookup tries the exact symbol before it tries a prefix.
Use `mg` for milligrams, because `kg` takes no prefix.
`µ` and `u` each mean micro.

The parser accepts these items:

- `*` and `/`, from left to right
- `^` with a signed integer
- parentheses and `1`
- ASCII spaces around tokens

The magnitude of a text exponent is at most 99.
The nesting depth is at most 8.
Exact factors and offsets must fit `i128`.
Dimension exponents must fit `i32`.

Use `degC` and `degF` alone for absolute temperatures.
In compound units, use `delta_degC` or `delta_degF` for differences.
`K` and `degR` are linear units.

- `Btu` means `BTU_IT`.
- `cal_IT` is the IT calorie.
- `lb` and `lbm` mean mass.
- `gal` means the US liquid gallon.
- `hp` means mechanical horsepower.
- Conventional `mmHg` and `torr` have different definitions.

## Number types

Select `f32` or `f64` with the input suffix or the type parameter.
A conversion needs finite inputs and a finite result.
It accepts subnormal results.
Each necessary nonzero coefficient must be normal in the selected type.
The method gives exact zero at the rounded zero point.
`Rational` holds exact fractions with `i128` parts.

Each function `name` takes `f64`. The form `name_f32` takes `f32` and rounds the result one time. The form `name_u` takes measured numbers, each with its standard deviation. The form `name_ratio` takes integers and exact ratios.

The `name_ratio` result is exact when the exact result is a number that `f64` holds. Otherwise it is rounded one time. A 64-bit integer that `f64` cannot hold, such as 9007199254740993, is an error, not a rounded number. The file `docs/number-forms.tsv` has the list of all forms.

Examples, with `from` = `parse_unit("degF")` and `to` = `parse_unit("degC")`:

- `f64`: `convert(32.0, &from, &to)` gives `Ok(0.0)`.
- `f32`: `convert(32.0_f32, &from, &to)` gives `Ok(0.0)`.
- `ratio`: `convert_ratio(32, &from, &to)` gives `Ok(0.0)`.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/validation-report.json) records 3,662 replayed rows.
These are 708 exact rows, 1,478 `f64` rows and 1,476 `f32` rows.
The rows include 857 expected-error rows.
These numbers count replays, not distinct inputs.

- The first check compares exact text, or high-precision values from Python `Fraction` and mpmath.
- The second check follows a second chain of definitions and checks the rounding.
- The third check gives 2,439 comparisons against `scipy.constants`.
  It is not available for some definitions and for results that are only text.
- The fourth check is the Rust property tests in the integration test file of each module.
  The report does not count them.

The largest float error in the report is 1.299, in units of `eps * scale + tiny`.
It is not a relative error.
The scale of a conversion is `|ratio| * (|value| + |zero|)`.
The allowed error is 4 times this unit, or 8 times with pi.
An exact row needs equal text.
An error row needs the specified error.
The [specs](https://github.com/ricemath/ricemath-units-glue/blob/main/spec/) give the rules and tolerances for each function.

## Sources

- The unit definitions are the exact definitions of the SI and of NIST SP 811, as commonly known.
- The unit-text grammar follows the common engineering conventions: `*`, `/` and `^`.
- The argument units come from the spec files of `ricemath-psychro`, `ricemath-fluid-friction` and `ricemath-ht-hx`.
- The code is new. It uses exact rational arithmetic, correct rounding by integer division and recursive descent.
- The authors did not read the source or the tests of another units library.

For the SI and NIST sources, no source text was read.
The citation table with its "Read" column is in [PROVENANCE.md](https://github.com/ricemath/ricemath-units-glue/blob/main/PROVENANCE.md).

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-units-glue/blob/main/CHANGELOG.md).

### 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

### 0.1.1 (2026-12-08)

- Release of the Rust crate `ricemath-units-glue` 0.1.1 on crates.io.
- `CHANGELOG.md` lists no change of the Rust functions for this release.

### 0.1.0 (2026-12-08)

First release of the Rust crate `ricemath-units-glue` on crates.io.

- Exact unit algebra: `product`, `quotient`, `power`, `root`, `factor_value`, `conversion`.
- Symbol and prefix lookup: `find_unit`, `find_prefix`.
- Scalar and exact rational conversion: `convert`, `convert_exact`.
- Reusable and all-or-nothing slice conversion: `converter`, `convert_slice`.
- SI base formatting and table symbols: `format_base`, `symbol_of`.
- Argument-unit checks for other ricemath libraries: `arguments`, `find_argument`, `check_argument`.
- Unit-text parsing and conversion: `parse_unit`, `convert_text`.
- Shared exact `Rational`, checked `Dimension`, unit and error types.
  The crate works without the standard library (`no_std`), allocates nothing, and uses `libm` as its only dependency.
- Tables of 58 units, 25 prefixes and the argument units of other ricemath libraries.
- A [validation report](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/validation-report.json) of 3,662 checks of exact, `f64` and `f32` results, including expected errors.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-units-glue/issues).
Licence: MIT OR Apache-2.0, as [Cargo.toml](https://github.com/ricemath/ricemath-units-glue/blob/main/Cargo.toml) declares.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
