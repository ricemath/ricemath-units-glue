# Go package unitsglue

## Status

The Go rows are complete. The scalar API has 17 functions, as checked by
`TestEveryRustFunctionHasAGoFunction`. Rust batch functions and generated table
exports are excluded from that map; Go callers loop over scalar functions.

| Go part | Status |
|---|---|
| 1 | done |
| 2 | done |
| 3 | done |
| 4 | done |
| 5 | done |
| 6 | done |
| 7 | done |
| 8 | done |

## Use

The module path is `ricemath.com/units-glue`, and the
package name is `unitsglue`. Use Go 1.24 or newer. The package uses only the
standard library, with no third-party module dependencies.

Install the module from the module proxy:

```sh
go get ricemath.com/units-glue@latest
```

See [go/README.md](../go/README.md) for the package overview.

Import it with:

```go
import unitsglue "ricemath.com/units-glue"
```

## API

Functions return a value and an `error`. Pass unit pointers to algebra and
conversion functions. The type set `Float` is `~float32 | ~float64`, supporting
`float32`, `float64`, and defined types with either underlying type. For example,
use `FactorValue[float32](&unit)` or `Convert(float32(0), &from, &to)`.

| Rust function | Go name |
|---|---|
| `product` | `Product` |
| `quotient` | `Quotient` |
| `power` | `Power` |
| `root` | `Root` |
| `factor_value` | `FactorValue` |
| `conversion` | `NewConversion` |
| `find_unit` | `FindUnit` |
| `find_prefix` | `FindPrefix` |
| `convert` | `Convert` |
| `convert_exact` | `ConvertExact` |
| `format_base` | `FormatBase` |
| `symbol_of` | `SymbolOf` |
| `parse_unit` | `ParseUnit` |
| `convert_text` | `ConvertText` |
| `arguments` | `Arguments` |
| `find_argument` | `FindArgument` |
| `check_argument` | `CheckArgument` |
| `converter`, `convert_slice` | No batch port; loop over `Convert` |

| Rust type or constructor | Go name |
|---|---|
| `Float` | `Float` |
| `Dimension`, `Dimension::new` | `Dimension`, `NewDimension` |
| `Rational`, `Rational::new`, `Rational::from_int`, `Rational::to_float` | `Rational`, `NewRational`, `RationalFromInt`, `RationalToFloat` |
| `Unit`, `Unit::new` | `Unit`, `NewUnit` |
| `Conversion` | `Conversion` |
| `Converter` | No batch port |
| `UnitDef` | `UnitDef` |
| `Prefix` | `Prefix` |
| `Argument` | `Argument` |
| `Kind::{SiBase, SiDerived, SiAccepted, Customary, Temperature}` | `Kind`, `KindSiBase`, `KindSiDerived`, `KindSiAccepted`, `KindCustomary`, `KindTemperature` |
| `Role::{Input, Output}` | `Role`, `RoleInput`, `RoleOutput` |
| `Error` | `error`; typed errors and sentinels below |

`Dimension.Exponents` holds the integer powers of `kg, m, s, A, K, mol, cd`, in
that order. A `Unit` maps a value to coherent SI as
`SI = (value + offset) * factor * pi^pi`. `Factor`, `Offset`, `Pi`, `Dimension`,
and `Value` expose its parts. A `Conversion` maps source values to target values
as `(value - zero) * ratio * pi^pi`, with `Ratio`, `Zero`, and `Pi` accessors.
`Rational` uses `math/big` internally but preserves the checked i128 limits.
`NewRational` copies its integer inputs; `Numer` and `Denom` return copies.

Unit symbols are case-sensitive. Exact symbols win before prefix lookup; mass
prefixes attach to `g`, not `kg`. Both `u` and `µ` mean micro. `Btu` means
`BTU_IT`, `cal_IT` is the IT calorie, `lb` and `lbm` mean mass, `gal` is the US
liquid gallon, and `hp` is mechanical horsepower. Conventional `mmHg` differs
from `torr`.

`ParseUnit` accepts `*`, `/`, `^` with signed integer exponents, parentheses,
`1`, and ASCII spaces around tokens. Multiplication and division evaluate left
to right. Exponents have magnitude at most 99 and nesting at most 8.
Use `degC` and `degF` alone for absolute temperatures; use `delta_degC` and
`delta_degF` for differences in compounds. `K` and `degR` are linear units.
The signature API checks stated argument units; it does not run the named function.

## Bulk statistics

`CallBatchStats(function, inputs, outputs, status, stats, firstRow)` runs `CallBatch` and fills a
`*BulkStats` (made with `NewBulkStats(columns)`) in the same pass. `stats.Column(i)` gives a
`ColumnStats` with `Count`, `Failed`, `Mean`, `StdDev`, `Min`, `MinRow`, `Max` and `MaxRow`; a field that
does not exist is NaN. `MergeBulkStats(a, b)` joins two parts. A `stats` with a wrong column count gives
code -7 and writes nothing. `CallBatch` does not change.

## Errors

Use `errors.Is(err, unitsglue.ErrNoValue)` to classify an error, including a
wrapped error. Use `errors.As` with a pointer to the concrete error pointer
(such as `var detail *unitsglue.NoValueError`) to read its fields. Positions
are zero-based UTF-8 byte offsets. The typed error texts preserve Rust `Display`:

| Rust error variant | Go sentinel | Go concrete type | Text template |
|---|---|---|---|
| `InvalidInput` | `ErrInvalidInput` | `*InvalidInputError` | `invalid input {name}: {reason}` |
| `Syntax` | `ErrSyntax` | `*SyntaxError` | `syntax error at byte {position}: {reason}` |
| `UnknownUnit` | `ErrUnknownUnit` | `*UnknownUnitError` | `unknown unit at byte {position}` |
| `PrefixNotAllowed` | `ErrPrefixNotAllowed` | `*PrefixNotAllowedError` | `the unit at byte {position} takes no prefix` |
| `AffineInCompound` | `ErrAffineInCompound` | `*AffineInCompoundError` | `the affine unit at byte {position} is in a compound expression (use delta_degC or delta_degF)` |
| `DimensionMismatch` | `ErrDimensionMismatch` | `*DimensionMismatchError` | `dimension mismatch: {from} and {to}` |
| `NoValue` | `ErrNoValue` | `*NoValueError` | `no value: {reason}` |

`InvalidInputError` has `Name` and `Reason`; `SyntaxError` has `Position` and
`Reason`; the next three types have `Position`; `DimensionMismatchError` has
`From` and `To` dimension strings; `NoValueError` has `Reason`.
Nonfinite inputs are invalid. Unrepresentable results produce `ErrNoValue`.
Required nonzero coefficients must be normal in the chosen float type;
subnormal conversion results are accepted.

## Results and bits

The Go functions take the steps of the Rust code. Go's `math` transcendental
functions use different algorithms from Rust's `libm`, and Go computes such
`float32` operations in `float64` before rounding. A Go result can therefore
differ from Rust in the last bits: bit-identical results are not an API promise.
This port retains the generated pi-power bits rather than recomputing them
with `math.Pow`; its current float helpers use exact binary scaling.

The Go tests hold every replayed result within each fixture row's tolerance,
using the same bounds as the Rust tests. Route O checks
`abs(y - o) <= k * (eps * scale + tiny)`; route X checks
`abs(y - x) <= bound + abs(x - o)`. Exact results compare as text and error rows
check the specified error. These fixture bounds describe the tested inputs.

Products that feed a sum are written `T(x*y) + z`: the explicit conversion
forces rounding so no architecture fuses the operations into an FMA.

## Tests

Run the project gate from the repository root:

```sh
nice -n 10 tools/gate.sh
```

The Go tests replay `tests/fixtures/exact.tsv`, `tests/fixtures/values.tsv`,
and `tests/fixtures/values_f32.tsv` for the ported functions, including expected
errors and route X comparisons where present. `TestDocsGoHoldsTheExample`
checks the marked example code and output below. Its regression cases check
code drift, changed or missing output lines, extra lines, and malformed output
blocks. `TestDocsGoNamesEveryFunction` checks the 17 scalar function names.

The gate runs these Go checks (formatters must print nothing):

```sh
(cd go && go build ./... && go vet ./...)
gofumpt -l go
goimports -l go
(cd go && staticcheck ./...)
(cd go && golangci-lint run ./...)
(cd go && CGO_ENABLED=1 go test -race -count=1 ./...)
(cd go && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
```

`golangci-lint` uses `go/.golangci.yml`. Optional unavailable tools are reported
as skipped by the gate. Without a C compiler, it runs tests and benchmarks
with `CGO_ENABLED=0` instead of the race detector.

The gate also cross builds with `CGO_ENABLED=0` for `linux/arm64`,
`darwin/arm64`, `windows/amd64`, `js/wasm`, and big-endian `linux/s390x`, using
`GOOS=<os> GOARCH=<arch> go build ./...` from `go/`. It additionally runs
`GOOS=linux GOARCH=s390x go vet ./...` with cgo disabled.

For just the examples and document checks:

```sh
cd go && go test -race -run 'Example|Docs' -v ./...
```

## Example

These bodies come from `ExampleProduct` and `Example_errors` in
`go/example_test.go`. Use the imports `fmt`, `errors`, and the `unitsglue`
module shown above inside your own function. All numbers are test inputs.
The product uses the first successful `product` row of `exact.tsv`;
the error uses the first `convert` row with `NoValue` in `values.tsv`.
`ExampleConvert` uses its first successful `values.tsv` row, and
`ExampleParseUnit` uses its first successful `exact.tsv` row.

```go
force, err := unitsglue.FindUnit("lbf")
if err != nil {
	panic(err)
}
areaInverse, err := unitsglue.ParseUnit("in^-2")
if err != nil {
	panic(err)
}
pressure, err := unitsglue.Product(&force, &areaInverse)
if err != nil {
	panic(err)
}
fmt.Printf("SI pressure factor: %.10g\n", pressure.Value())
```

```go
meters, err := unitsglue.FindUnit("m")
if err != nil {
	panic(err)
}
feet, err := unitsglue.FindUnit("ft")
if err != nil {
	panic(err)
}
_, err = unitsglue.Convert(1.7e308, &meters, &feet)
fmt.Printf("NoValue: %t\n", errors.Is(err, unitsglue.ErrNoValue))
var detail *unitsglue.NoValueError
if errors.As(err, &detail) {
	fmt.Printf("Reason: %s\n", detail.Reason)
}
```

<!-- expected output of go/example_test.go -->

```text
SI pressure factor: 6894.757293
NoValue: true
Reason: the result is not a finite normal value of the type
```
