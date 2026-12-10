# unitsglue

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/units-glue.svg)](https://pkg.go.dev/ricemath.com/units-glue)

This package calculates with units: unit lookup, unit text parsing, unit algebra, and checked conversions in `float32` and `float64`. It is a port of the Rust crate in this repository.

## Install

```sh
go get ricemath.com/units-glue@latest
```

Use Go 1.24 or later. The package needs no cgo and no other module.

## Example

```go
package main

import (
	"fmt"

	unitsglue "ricemath.com/units-glue"
)

func main() {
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
}
```

```text
SI pressure factor: 6894.757293
```

## Functions

| Name | Use |
|---|---|
| `Product` | Multiply two units. |
| `Quotient` | Divide one unit by another. |
| `Power` | Raise a unit to an integer power. |
| `Root` | Take an integer root of a unit. |
| `FactorValue` | Get the factor of a unit in the chosen float type. |
| `NewConversion` | Make a conversion between two units. |
| `FindUnit` | Look up a unit by symbol. |
| `FindPrefix` | Look up a prefix by symbol. |
| `Convert` | Convert a float value between two units. |
| `ConvertExact` | Convert a `Rational` value exactly. |
| `FormatBase` | Write a dimension as text. |
| `SymbolOf` | Get the symbol of a unit, if it has one. |
| `ParseUnit` | Read a unit expression such as `kg*m/s^2`. |
| `ConvertText` | Convert a float value between two unit texts. |
| `Arguments` | List the arguments of a function of the signature table. |
| `FindArgument` | Find one argument by name. |
| `CheckArgument` | Check a unit against an argument. It returns a `Conversion`. |
| `Dimension`, `Rational`, `Unit`, `Conversion` | The value types. |
| `Float` | The type set `~float32 | ~float64`. |

## Errors

Functions return a value and an `error`. Use `errors.Is(err, unitsglue.ErrNoValue)` to classify an error. Use `errors.As` with a pointer such as `*unitsglue.NoValueError` to read its fields. The sentinels are `ErrInvalidInput`, `ErrSyntax`, `ErrUnknownUnit`, `ErrPrefixNotAllowed`, `ErrAffineInCompound`, `ErrDimensionMismatch`, and `ErrNoValue`.

## Accuracy

The Go tests replay the fixtures of the Rust crate. Each replayed result is within the tolerance of its fixture row. Go and Rust can differ in the last bits, because the `math` functions of Go use other algorithms. Bit-identical results are not a promise.

## Versions

The version is the version of the Rust crate. Each release is a git tag of the form `go/vX.Y.Z`. Version 0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/units-glue
- https://github.com/ricemath/ricemath-units-glue/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
