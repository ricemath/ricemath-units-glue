# ricemath-units-glue

This Rust crate converts values between SI and US customary units, for engineers and scientists.
It reads unit text, converts temperature scales and checks dimensions.
It uses exact rational definitions from the SI and NIST SP 811, as commonly known.

- It supports `no_std`.
- It does not allocate memory.
- It has no unsafe code.
- It has `f32` and `f64` forms.
- It gives the same bits on every platform.
- Its only dependency is `libm`.

## Install

Run this command:

```sh
cargo add ricemath-units-glue
```

Or add this line below `[dependencies]` in `Cargo.toml`:

```toml
ricemath-units-glue = "0.1"
```

For `no_std`, set `default-features = false` on this dependency.

## Example

This example converts Fahrenheit to Celsius.
It also makes a reusable converter from metres to kilometres.
The numbers are test inputs.

```rust
use ricemath_units_glue::{Dimension, Error, convert_text, converter, find_unit};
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

## What you can calculate

- [Convert values between SI and US customary units](docs/guide/convert-si-and-us-customary-units.md): scalar, exact rational and slice conversion.
- [Convert Celsius, Fahrenheit and temperature differences](docs/guide/convert-temperature-scales-and-differences.md): absolute scales and compound units.
- [Parse unit text and look up SI prefixes](docs/guide/parse-unit-text-and-si-prefixes.md): expressions such as `kg*m/s^2` and `BTU_IT/(h*ft^2*delta_degF)`.
- [Build unit products, powers and exact roots](docs/guide/build-unit-products-powers-and-roots.md): checked unit and dimension arithmetic.
- [Format dimensions as SI base units](docs/guide/format-si-base-units.md): caller-owned buffers and table symbols.
- [Check function argument units](docs/guide/check-function-argument-units.md): units stated by other ricemath crates' specs.

The [guide index](docs/guide/index.md) connects each question to a function.

## Functions

Values are plain numbers. You give the units at run time.
This table shows every free function that [src/lib.rs](src/lib.rs) exports again.
All the functions return `Result<…, Error>`.

A `Unit` stores a dimension, an exact rational factor, an offset and an integer power of pi.
The SI mapping is `si = (value + offset) * factor * pi^pi`.
A conversion map is `target = (source - zero) * ratio * pi^pi`.
`zero` is in source units.
The multiplier is in target units for each source unit.

The summaries and domains are short forms of `summary` and `range_note` in [spec/](spec/).
A Route O number is the `worst` error of the validation report, in units of `eps * scale + tiny`.
`exact` means that the texts are equal.

| Function | Gives | Domain (short form) | Method | Route O f64 | Route O f32 |
|---|---|---|---|---|---|
| `product` | Product of units | Linear units; i128 factors, i32 exponents, pi power ≤ 4 | Checked rational multiplication | exact | exact |
| `quotient` | Quotient of units | Linear units; same exact limits as product | Checked rational division | exact | exact |
| `power` | Integer power of a unit | Linear unit; integer power; exact limits | Checked integer exponentiation | exact | exact |
| `root` | Exact root of a unit | Linear unit; n ≥ 1; exact dimension, factor and pi root | Exact integer roots | exact | exact |
| `factor_value` | Unit factor as f32 or f64 | Factor representable and normal in the type | Round rational, multiply rounded pi power | 8.015e-1 | 8.303e-1 |
| `conversion` | Exact map between units | Matching dimensions; exact ratio fits i128 | Exact ratio and source zero point | exact | exact |
| `find_unit` | Unit of a symbol or prefixed symbol | 58 table symbols; prefixes on permitted units | Exact symbol, then da, then one character | exact | exact |
| `find_prefix` | Prefix of a symbol | 25 prefix symbols; whole symbol match | Scan prefix table | exact | exact |
| `convert` | Value in another unit of the same dimension | Finite values; normal coefficients; finite result | (value − zero) × ratio | 9.630e-1 | 1.299e0 |
| `convert_exact` | Exact rational value in another unit | Matching dimensions; no pi; i128 arithmetic | Rational (value − zero) × ratio | exact | exact |
| `converter` | Conversion object with rounded ratio and zero | Conversion domain; valid normal coefficients | Round coefficients once | 9.630e-1 | 1.299e0 |
| `convert_slice` | Slice converted in place, all or nothing | Finite values and results; no writes on error | Check inputs and results, then write | 9.630e-1 | 1.299e0 |
| `format_base` | SI base form into a caller buffer | Every i32 exponent; sufficient buffer | Ordered base symbols joined by * | exact | exact |
| `symbol_of` | Symbol of the first equal table unit | Unit equal to a table row; aliases use first row | First equal row in UNITS | exact | exact |
| `parse_unit` | Unit of unit text with typed byte errors | Explicit operators; exponent ≤ 99; nesting ≤ 8; affine alone | Recursive descent, evaluate left to right | exact | exact |
| `convert_text` | Value converted between two unit texts | Parser and scalar conversion domains | Parse both units, then convert | 8.015e-1 | 8.701e-1 |
| `arguments` | Stated argument units of another crate function | 314 psychro rows, si/ip; exact names | Contiguous run of ARGUMENTS | exact | exact |
| `find_argument` | One argument and its stated unit | Known crate, function, variant and argument | First name match in the run | exact | exact |
| `check_argument` | Exact map from caller unit to stated unit | Matching argument dimension; exact map fits | algebra::conversion to stated unit | exact | exact |

The root types include `Dimension`, `Rational`, `Unit`, `Conversion`, `Converter`, `Argument`,
`UnitDef`, `Prefix`, `Kind`, `Role`, `Float` and `Error`.
`UNITS`, `PREFIXES` and `ARGUMENTS` give the generated tables.

The signature table contains stated units from `ricemath-psychro` (`si` and `ip`).
The other source specs state no units.
The argument functions check units only. They do not run the other crate.

## Errors and number types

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

Select `f32` or `f64` with the input suffix or the type parameter.
A conversion needs finite inputs and a finite result.
It accepts subnormal results.
Each necessary nonzero coefficient must be normal in the selected type.
The method gives exact zero at the rounded zero point.

## Accuracy and validation

[The validation report](docs/validation-report.json) records 3,662 replayed rows.
These are 708 exact rows, 1,478 `f64` rows and 1,476 `f32` rows.
The rows include 857 expected-error rows.
These numbers count replays, not distinct inputs.

- Route O compares exact text, or high-precision values from Python `Fraction` and mpmath.
- Route S checks a second definition chain and the rounding in the generator.
- Route X gives 2,439 comparisons against `scipy.constants`.
  It is not available for some definitions and for results that are only text.
- Route P is the Rust property tests in the integration test file of each module.
  The report does not count them.

The largest float `worst` in the report is 1.299, in units of `eps * scale + tiny`.
It is not a relative error.
Conversion fixtures use `scale = |ratio| * (|value| + |zero|)`.
Their bound multiplier is 4, or 8 with pi.
An exact row needs equal text.
An error row needs the specified error.
The [specs](spec/) give the rules and tolerances for each function.

## Other languages

### Python

The repository of this crate also contains a binding for Python (`pyrmathunitsglue`, 17 operations, `f64` and `f32`).
Status: complete, not yet published.
See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a binding for C (37 C functions, `double` and `float`, no batch conversion).
Status: complete, not yet published.
See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a binding over the C library for WebAssembly and JavaScript (17 functions, `f64` and `f32`).
Status: complete, not yet published.
For JavaScript, install the npm package with this command:

```sh
npm install @ricemath/units-glue
```

See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go (package `unitsglue`, scalar functions, `float32` and `float64`, standard library only).
Status: complete, not yet published.
Install: `go get ricemath.com/units-glue@latest`.
Documentation: https://pkg.go.dev/ricemath.com/units-glue
See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a complete port for Perl (pure Perl, no compiler necessary).
Status: complete, not yet published.
See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains a binding for Excel (Office add-in over the WebAssembly module, 17 functions, `f64` only).
Status: complete, not yet published.
See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for Excel (XLL add-in, 64-bit Excel for Windows only).
Status: complete, not yet published.
See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave.
Status: complete, not yet published.
See [docs/matlab.md](docs/matlab.md).

## Citations and licence

These citations give the definitions and their provenance.
`read: none` means that the source text was not read.

| Source | Recorded read state | Recorded locator |
|---|---|---|
| SI Brochure (BIPM): SI base and derived units, symbols and prefixes | `none` | `missing` |
| NIST Special Publication 811, Guide for the Use of the International System of Units: non-SI factors and temperature scales | `none` | `missing` |
| Engineering unit-text conventions: the stated `* / ^` grammar | `none` | `missing` |
| Spec files of ricemath-psychro, ricemath-fluid-friction and ricemath-ht-hx | `direct` (signature generator) | `spec/**/*.yaml` of each crate; commits in [src/generated/signatures.rs](src/generated/signatures.rs) |

The [specs](spec/) give the citations for each function.
[PROVENANCE.md](PROVENANCE.md) gives the source permissions and the oracle dependencies.

Licence: MIT OR Apache-2.0, as [Cargo.toml](Cargo.toml) declares.
