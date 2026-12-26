# SI and US customary unit conversion guides

Find Rust examples for SI and US customary unit conversion, temperature scales, unit text parsing, dimension arithmetic, formatting and function argument checks.

## What you can compute

The groups below follow [the README](../../README.md).

- [Convert values between SI and US customary units](convert-si-and-us-customary-units.md): Convert a scalar, preserve an exact rational result, or convert a slice in place.
- [Convert Celsius, Fahrenheit and temperature differences](convert-temperature-scales-and-differences.md): Convert absolute scales and choose delta units for differences and compounds.
- [Convert numbers with an uncertainty](numbers-with-an-uncertainty.md): Convert a value with its standard deviation; the plain call does not change.
- [Parse unit text and look up SI prefixes](parse-unit-text-and-si-prefixes.md): Parse compound expressions or look up a case-sensitive symbol and prefix.
- [Build unit products, powers and exact roots](build-unit-products-powers-and-roots.md): Construct units with checked dimension and rational arithmetic.
- [Format dimensions as SI base units](format-si-base-units.md): Write base dimension text into a caller buffer or find an equal table unit's symbol.
- [Convert a whole column with one call](bulk-data.md): Run `convert`, `convert_u` or `factor_value` on many rows, in chunks or on threads.
- [Check function argument units](check-function-argument-units.md): Find a stated argument unit and check a caller unit before converting its value.

## Which function do I need?

| Question or search terms | Functions | Guide |
|---|---|---|
| How do I convert metres to feet, psi to Pa, or SI to imperial / US customary units? | `convert`, `convert_text` | [Convert values](convert-si-and-us-customary-units.md) |
| How do I keep an exact fraction or rational conversion? | `convert_exact` | [Exact values](convert-si-and-us-customary-units.md) |
| How do I convert an array, slice or batch, or reuse a conversion? | `convert_slice`, `converter`, `Converter::apply` | [Batches and reusable conversions](convert-si-and-us-customary-units.md) |
| How do I convert Celsius, Fahrenheit, kelvin or Rankine, or a temperature difference / delta? | `convert_text` | [Temperature scales and differences](convert-temperature-scales-and-differences.md) |
| How do I convert a value with its standard deviation or uncertainty? | `convert_text_u`, `convert_u` | [Numbers with an uncertainty](numbers-with-an-uncertainty.md) |
| How do I read a compound unit string, SI prefix, micro / µ / u, or a symbol? | `parse_unit`, `find_unit`, `find_prefix` | [Unit text and prefixes](parse-unit-text-and-si-prefixes.md) |
| How do I multiply or divide units, square a unit, or take an exact root? | `product`, `quotient`, `power`, `root` | [Unit algebra](build-unit-products-powers-and-roots.md) |
| How do I get an SI scale factor or an exact conversion ratio and zero point? | `factor_value`, `conversion` | [Unit factors and maps](build-unit-products-powers-and-roots.md) |
| How do I print dimensions, SI base units, a canonical symbol or an alias? | `format_base`, `symbol_of` | [Dimension text and symbols](format-si-base-units.md) |
| How do I check psychro SI / IP input units or look up a function signature? | `arguments`, `find_argument`, `check_argument` | [Function argument units](check-function-argument-units.md) |

All README task groups have a guide. For per-function domains and validation results, see [the README function index](../../README.md), [the specs](../../spec/) and [the validation report](../validation-report.json).
