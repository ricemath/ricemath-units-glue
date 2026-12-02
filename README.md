# ricemath-units-glue

Rust unit conversion for engineers and scientists: parse SI and US customary units, convert temperature scales, and check dimensions using exact rational definitions from the SI and NIST SP 811 as commonly known.

## What you can compute

- [Convert values between SI and US customary units](docs/guide/convert-si-and-us-customary-units.md): scalar, exact rational and slice conversion.
- [Convert Celsius, Fahrenheit and temperature differences](docs/guide/convert-temperature-scales-and-differences.md): absolute scales and compound units.
- [Parse unit text and look up SI prefixes](docs/guide/parse-unit-text-and-si-prefixes.md): expressions such as `kg*m/s^2` and `BTU_IT/(h*ft^2*delta_degF)`.
- [Build unit products, powers and exact roots](docs/guide/build-unit-products-powers-and-roots.md): checked unit and dimension arithmetic.
- [Format dimensions as SI base units](docs/guide/format-si-base-units.md): caller-owned buffers and table symbols.
- [Check function argument units](docs/guide/check-function-argument-units.md): units stated by other ricemath crates' specs.

These guide paths are reserved for the following documentation rows; the pages are not yet present.
Values are plain numbers with runtime units. See the function index below for the current API.

## Install and convert a value

The checkout is unpublished (`publish = false`), with package version `0.0.0`.
For a local checkout beside your application, add this dependency to your application's `Cargo.toml`:

```toml
[dependencies]
ricemath-units-glue = { path = "../ricemath-units-glue-rust" }
```

This quick start converts Fahrenheit to Celsius and prepares a reusable metre-to-kilometre conversion.
The numbers are test inputs. The example body runs in [tests/doc_examples.rs](tests/doc_examples.rs).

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

## Find a function by task

Every free function re-exported by [src/lib.rs](src/lib.rs) appears here.
All return `Result<…, Error>`. A `Unit` stores a dimension, exact rational factor and offset,
and an integer power of pi. The SI mapping is `si = (value + offset) * factor * pi^pi`.
For a conversion map, `target = (source - zero) * ratio * pi^pi`:
`zero` is in source units and the multiplier is in target units per source unit.

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| `product` | Product `Unit` (a × b) | Units `a`, `b` | Linear units only; checked exact factors. |
| `quotient` | Quotient `Unit` (a / b) | Units `a`, `b` | Linear units only. |
| `power` | Power `Unit` (u^k) | Unit `u`, dimensionless integer `k` | Negative and zero powers accepted. |
| `root` | Root `Unit` (u^(1/n)) | Unit `u`, dimensionless integer `n` | Requires n ≥ 1 and an exact root of dimension, factor and pi power. |
| `factor_value` | `f32` or `f64` factor (coherent SI units per unit of `u`) | Unit `u` | Rounded factor, including pi; excludes the offset. |
| `conversion` | Exact `Conversion` map (target/source multiplier, source-unit zero) | Units `from`, `to` | Requires matching dimensions. |
| `find_unit` | `Unit` named by the symbol | Case-sensitive symbol, e.g. `Pa`, `km` | Exact table match before SI prefixes. |
| `find_prefix` | Static `Prefix` (dimensionless decimal exponent) | Prefix symbol, e.g. `k`, `µ`, `u` | Matches the whole symbol. |
| `convert` | `f32` or `f64` value in `to` units | Value in `from` units; units `from`, `to` | Computes `(value - zero) * ratio`. |
| `convert_exact` | `Rational` value in `to` units | Rational value in `from` units; units `from`, `to` | Refuses a conversion with a nonzero power of pi. |
| `converter` | `Converter<T>` (target/source ratio, source-unit zero) | Units `from`, `to`; float type `T` | Round coefficients once; reuse with `apply`. |
| `convert_slice` | `()`; slice values become `to` units | Mutable values in `from` units; units `from`, `to` | An error leaves every value unchanged. |
| `format_base` | Borrowed SI base-unit text, e.g. `kg*m^-1*s^-2` (Pa) | `Dimension`, mutable byte buffer | Formats dimensions, without a scale or offset. |
| `symbol_of` | Static unit symbol | Unit `u` | First exactly equal table row; aliases resolve in table order. |
| `parse_unit` | `Unit` for the expression | Unit text, e.g. `W/(m^2*K)` | Checked recursive descent; explicit operators required. |
| `convert_text` | `f32` or `f64` value in target text units | Value in source text units; `from`, `to` strings | Parses both units, then converts. |
| `arguments` | Static slice of `Argument` rows, each with its stated units | Crate, function and variant names (unitless text) | Includes input and output roles in spec order. |
| `find_argument` | Static `Argument` row with its stated unit | Crate, function, variant and argument names (unitless text) | Exact name match; first match wins. |
| `check_argument` | Exact `Conversion` map to the argument's stated units | `Argument`, caller's `Unit` | Checks dimensions and computes the map; does not convert a value. |

Root types include `Dimension`, `Rational`, `Unit`, `Conversion`, `Converter`, `Argument`,
`UnitDef`, `Prefix`, `Kind`, `Role`, `Float` and `Error`.
`UNITS`, `PREFIXES` and `ARGUMENTS` expose the generated tables.
The signature table currently contains stated units from `ricemath-psychro` (`si` and `ip`).
The other source specs state no units; see [PLAN.md, D-U8](PLAN.md).

## Handle errors and choose input units

`Error` is a non-exhaustive enum; include a fallback arm when matching it.
Positions are UTF-8 byte offsets from the start of the unit text.

| Error | When it is returned |
|---|---|
| `InvalidInput { name, reason }` | NaN or infinity in value conversions; affine operands in algebra; invalid or inexact roots; unknown signature names; no matching `symbol_of` row; insufficient `format_base` buffer. |
| `Syntax { position, reason }` | Unit text violates the parser grammar, nesting limit or text-exponent limit. |
| `UnknownUnit { position }` | A symbol or prefix lookup has no match. |
| `PrefixNotAllowed { position }` | A prefix precedes a unit that refuses it, e.g. `mkg` or `kft`. |
| `AffineInCompound { position }` | Absolute `degC` or `degF` occurs in a compound expression. |
| `DimensionMismatch { from, to }` | Conversion or argument checking uses incompatible dimensions. |
| `NoValue { reason }` | Exact arithmetic or exponents overflow, pi powers exceed the supported table, a required float factor is unrepresentable, a result is nonfinite, or `convert_exact` requires pi. |

Symbols are case-sensitive. Exact symbols win before prefix lookup. Use `mg` for milligrams;
`kg` takes no prefix. Both `µ` and `u` mean micro.
The parser accepts `*`, `/` (left to right), `^` with a signed integer, parentheses, `1`,
and ASCII spaces around tokens. Text exponents have magnitude at most 99; nesting is at most 8.
Exact factors and offsets must fit `i128`; dimension exponents must fit `i32`.

Use `degC` and `degF` alone for absolute temperatures. In compounds, use `delta_degC` or
`delta_degF` for differences. `K` and `degR` are linear units.
`Btu` means `BTU_IT`, `cal_IT` is the IT calorie, `lb`/`lbm` mean mass, `gal` means US liquid gallon,
and `hp` means mechanical horsepower. Conventional `mmHg` and `torr` have different definitions.

Choose `f32` or `f64` through the input suffix or type parameter. Conversions require finite
inputs and finite results; subnormal results are accepted. Required nonzero coefficients must
be normal in the chosen type. The method gives exact zero at the rounded zero point.

For `no_std`, set `default-features = false` on the dependency above.
The library allocates nothing, forbids unsafe code, and uses only `libm` as a dependency.

## Understand accuracy and validation

[The validation report](docs/validation-report.json) records 3,662 replayed rows: 708 exact, 1,478 `f64`, and 1,476 `f32`, including 857 expected-error rows; these are replay counts, not distinct inputs.
Route O compares exact text or high-precision values from Python `Fraction` and mpmath; route S checks a second definition chain and rounding in the generator.
Route X supplies 2,439 comparisons against `scipy.constants`; it is unavailable for some definitions and text-only results. Route P consists of Rust property tests in each module's integration test file and is not counted in the report.
The report's largest float `worst` is 1.299 in units of `eps * scale + tiny`, not relative error; conversion fixtures use `scale = |ratio| * (|value| + |zero|)` and bound multiplier 4 (8 with pi).
Exact rows require text equality; error rows require the specified error. See [the specs](spec/) and [validation methods in PLAN.md](PLAN.md) for per-function rules and tolerances.

## Check citations and licence

The recorded citations describe definitions and provenance; `read: none` means no source text was read.

| Source | Recorded read state | Recorded locator |
|---|---|---|
| SI Brochure (BIPM): SI base and derived units, symbols and prefixes | `none` | `missing` |
| NIST Special Publication 811, Guide for the Use of the International System of Units: non-SI factors and temperature scales | `none` | `missing` |
| Engineering unit-text conventions: the stated `* / ^` grammar | `none` | `missing` |
| Spec files of ricemath-psychro, ricemath-fluid-friction and ricemath-ht-hx | `direct` (signature generator) | `spec/**/*.yaml` of each crate; commits in [src/generated/signatures.rs](src/generated/signatures.rs) |

See [spec/](spec/) for individual citations and [PROVENANCE.md](PROVENANCE.md) for source permissions and oracle dependencies.

Licence: MIT OR Apache-2.0, as declared in [Cargo.toml](Cargo.toml).
