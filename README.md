# ricemath-units-glue

Rust unit conversion for engineers and scientists: parse SI and US customary units, convert temperature scales, and check dimensions using exact rational definitions from the SI and NIST SP 811 as commonly known.

A pure Go port of every function is in `go/` (package `unitsglue`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

## What you can compute

- [Convert values between SI and US customary units](docs/guide/convert-si-and-us-customary-units.md): scalar, exact rational and slice conversion.
- [Convert Celsius, Fahrenheit and temperature differences](docs/guide/convert-temperature-scales-and-differences.md): absolute scales and compound units.
- [Parse unit text and look up SI prefixes](docs/guide/parse-unit-text-and-si-prefixes.md): expressions such as `kg*m/s^2` and `BTU_IT/(h*ft^2*delta_degF)`.
- [Build unit products, powers and exact roots](docs/guide/build-unit-products-powers-and-roots.md): checked unit and dimension arithmetic.
- [Format dimensions as SI base units](docs/guide/format-si-base-units.md): caller-owned buffers and table symbols.
- [Check function argument units](docs/guide/check-function-argument-units.md): units stated by other ricemath crates' specs.

See the [guide index](docs/guide/index.md) for a question-to-function map.
Values are plain numbers with runtime units. See the function index below for the current API.

## Install and convert a value

Release 0.1 is ready for the owner’s decision; nothing is on crates.io yet.
The checkout is unpublished (`publish = false`), with package version `0.1.0`.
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


## Compound conversion and argument checks

These numbers are test numbers. Parse the heat-transfer unit and convert 1 of it
into `W/(m^2*K)` (about 5.678):

```rust,edition2024
use ricemath_units_glue::{Error, parse_unit};
let source = parse_unit("BTU_IT/(h*ft^2*delta_degF)")?;
let target = parse_unit("W/(m^2*K)")?;
assert_eq!(source.dimension(), target.dimension());
let value = ricemath_units_glue::convert_text(
    1.0_f64, "BTU_IT/(h*ft^2*delta_degF)", "W/(m^2*K)",
)?;
assert!((5.67..5.69).contains(&value));
Ok::<(), Error>(())
```

Find the psychro SI dry-bulb argument, check a Fahrenheit caller unit, then convert
the test number 32 to the stated Celsius unit. This checks units; it does not run psychro.

```rust,edition2024
use ricemath_units_glue::{Error, check_argument, convert, find_argument, find_unit};
let argument = find_argument("ricemath-psychro", "calc_from_rel_hum", "si", "t_dry_bulb")?;
let caller_unit = find_unit("degF")?;
let map = check_argument(argument, &caller_unit)?;
assert_eq!(map.pi(), 0);
let value = convert(32.0_f64, &caller_unit, &argument.unit)?;
assert_eq!(value.to_bits(), 0.0_f64.to_bits());
Ok::<(), Error>(())
```

The function summaries and domains below shorten `summary` and `range_note` in [spec/](spec/).
Route O errors are the report's `worst`, in units of `eps * scale + tiny`; `exact` means text equality.

## Find a function by task

Every free function re-exported by [src/lib.rs](src/lib.rs) appears here.
All return `Result<…, Error>`. A `Unit` stores a dimension, exact rational factor and offset,
and an integer power of pi. The SI mapping is `si = (value + offset) * factor * pi^pi`.
For a conversion map, `target = (source - zero) * ratio * pi^pi`:
`zero` is in source units and the multiplier is in target units per source unit.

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

## C library

The unpublished `capi/` library exports 37 C functions, including `double` and `float` entry points and stateless error helpers. See [docs/c-api.md](docs/c-api.md) for build and link commands, function signatures, error details and a checked C99 example.
- [Excel XLL](docs/excel-xll.md)

## JavaScript and WebAssembly

The unpublished `wasm/` module and private JavaScript package expose 17 functions in `f64` and `f32` for Node and browsers.
See [docs/wasm.md](docs/wasm.md) for build commands, wrapper rules and a Node example whose output the gate checks.

- [Excel add-in](docs/excel.md)
## Python

The `pyrmathunitsglue` package in `python/` uses standard-library ctypes over the C library; its PyPI package is `pyrmathunitsglue` (`pip install pyrmathunitsglue`), platform wheels with the C library inside.
See [docs/python.md](docs/python.md) for setup, the API, thread checks and a checked example.
The unpublished pure-Perl port in `perl/` needs no compiler; see [docs/perl.md](docs/perl.md) for setup, the API and a checked example.
- MATLAB/Octave functions: [docs/matlab.md](docs/matlab.md)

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
