# unitsglue, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-units-glue/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-units-glue/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-units-glue/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-units-glue/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-units-glue/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-units-glue/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-units-glue/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-units-glue/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-units-glue/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-units-glue/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-units-glue/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-units-glue/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-units-glue/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-units-glue/blob/main/blood/README.md)

Numbers in engineering have units: metres, feet, pounds, pascals, degrees. A mistake with a unit can ruin a result. This library helps you to avoid that mistake.
It knows many units and how they relate to each other. You give it a number and two units, and it gives you the number in the second unit.
It also refuses a conversion that makes no sense, for example feet into kilograms.
Programmers use it in their own tools, for example in a calculator for roof frames or for air conditioning.
Example: you have a pressure of 30 psi (pounds of force on each square inch). The library tells you that this is about 206 843 pascals. It will not turn 30 psi into metres.

Package `unitsglue` (module `ricemath.com/units-glue`) is the Go version of this library. It calls no C code and needs no other module.

## Install

Go 1.24 or later is needed. The package uses only the Go standard library, so it works on each platform that Go supports.

Install the module with `go get ricemath.com/units-glue@v0.1.2`. To build it from a checkout of the repository instead:

```sh
git clone https://github.com/ricemath/ricemath-units-glue
cd ricemath-units-glue/go
go test ./...
```

To use it in your own program, make a Go workspace that holds your module and the `go` folder of the checkout:

```sh
cd your-program
go work init . ../ricemath-units-glue/go
```

Then import the package:

```go
import unitsglue "ricemath.com/units-glue"
```

## Quick start

This program gets a result. It multiplies a force unit by an inverse area unit.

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

This program shows an error. The value is too large for the result, so `Convert` gives an error. The program tests the error with `errors.Is` and reads its field with `errors.As`.

```go
package main

import (
	"errors"
	"fmt"

	unitsglue "ricemath.com/units-glue"
)

func main() {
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
}
```

```text
NoValue: true
Reason: the result is not a finite normal value of the type
```

## Functions

Each function returns a value and an `error`. Pass units by pointer. The type set `Float` is `~float32 | ~float64`.

| Name | Use |
|---|---|
| [`Product`](#product) | Multiply two units. |
| [`Quotient`](#quotient) | Divide one unit by another. |
| [`Power`](#power) | Raise a unit to an integer power. |
| [`Root`](#root) | Take an integer root of a unit. |
| [`FactorValue`](#factorvalue) | Get the factor of a unit in the chosen float type. |
| [`NewConversion`](#newconversion) | Make a conversion between two units. |
| [`FindUnit`](#findunit) | Look up a unit by symbol. |
| [`FindPrefix`](#findprefix) | Look up a prefix by symbol. |
| [`ParseUnit`](#parseunit) | Read a unit expression such as `kg*m/s^2`. |
| [`Convert`](#convert) | Convert a float value between two units. |
| [`ConvertExact`](#convertexact) | Convert a `Rational` value exactly. |
| [`ConvertTable`](#converttable) | Convert rows with individual unit texts to one target unit. |
| [`ConvertText`](#converttext) | Convert a float value between two unit texts. |
| [`FormatBase`](#formatbase) | Write a dimension as text. |
| [`SymbolOf`](#symbolof) | Get the symbol of a unit, if it has one. |
| [`Arguments`](#arguments) | List the arguments of a function of the signature table. |
| [`FindArgument`](#findargument) | Find one argument by name. |
| [`CheckArgument`](#checkargument) | Check a unit against an argument. It returns a `Conversion`. |

These types hold values:

- `Unit`: a unit. `Value()` is its factor to SI. `Dimension()` gives its dimension. `IsAffine()` tells if it has a zero point.
- `Dimension`: the kind of thing a unit measures. `Exponents` is an array of 7 whole numbers: the powers of `kg, m, s, A, K, mol, cd`, in that order.
- `Rational`: an exact fraction. `String()` gives `num/den`.
- `Conversion`: the rule to change one unit to another: `(value - Zero()) * Ratio() * pi^Pi()`.
- `Float`: the type set `~float32 | ~float64`.
- `Kind` and `Role`: small enumerations of the tables. `Role` is `RoleInput` or `RoleOutput`.

Unit symbols are case sensitive. A unit with a zero point, such as `degC`, is an affine unit. Use `delta_degC` or `delta_degF` for a temperature difference.

Not in this language: converter, ratio, zero, apply, convert_slice

For many numbers, use `CallBatch` with unit indices or `ConvertTable` with unit texts.

### `Product`

- **In plain words:** Tells you the unit that you get when you multiply two units. Use it to build a new unit, for example force times length gives energy.
- **Call:** `func Product(a, b *Unit) (Unit, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `*Unit` | any linear unit | First unit. | Not affine (not `degC`, not `degF`). |
  | `b` | `*Unit` | any linear unit | Second unit. | Not affine. |

- **Result:** `Unit`: the product unit. Its `Value()` is its SI factor.
- **Errors:**

  | Error | Cause | What to correct |
  |---|---|---|
  | `ErrInvalidInput` | A unit is affine. | Use a temperature difference unit, for example `delta_degC`. |
  | `ErrNoValue` | An exponent does not fit 32 bits, the factor is too large, or the power of pi is outside -4 to 4. | Use smaller units. |

- **Example:**

```go
force, _ := unitsglue.FindUnit("N")
length, _ := unitsglue.FindUnit("m")
energy, err := unitsglue.Product(&force, &length)
fmt.Println(err, energy.Dimension().Exponents, energy.Value())
```

```text
<nil> [1 2 -2 0 0 0 0] 1
```

- **Method:** It adds the exponents of the dimensions and multiplies the factors, with exact fractions.

### `Quotient`

- **In plain words:** Tells you the unit that you get when you divide one unit by another. Use it for rates, for example metres divided by seconds gives a speed.
- **Call:** `func Quotient(a, b *Unit) (Unit, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `*Unit` | any linear unit | The unit to divide. | Not affine. |
  | `b` | `*Unit` | any linear unit | The unit to divide by. | Not affine. |

- **Result:** `Unit`: the quotient unit.
- **Errors:**

  | Error | Cause | What to correct |
  |---|---|---|
  | `ErrInvalidInput` | A unit is affine. | Use a temperature difference unit. |
  | `ErrNoValue` | An exponent does not fit 32 bits, the factor is too large, or the power of pi is outside -4 to 4. | Use smaller units. |

- **Example:**

```go
length, _ := unitsglue.FindUnit("km")
hour, _ := unitsglue.FindUnit("h")
speed, err := unitsglue.Quotient(&length, &hour)
fmt.Println(err, speed.Dimension().Exponents, speed.Value())
```

```text
<nil> [0 1 -1 0 0 0 0] 0.2777777777777778
```

- **Method:** It subtracts the exponents of the dimensions and divides the factors, with exact fractions.

### `Power`

- **In plain words:** Tells you the unit that you get when you multiply a unit by itself several times. Use it for area (length squared) or volume (length cubed).
- **Call:** `func Power(u *Unit, k int32) (Unit, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `*Unit` | any linear unit | The unit to raise. | Not affine. |
  | `k` | `int32` | none | The exponent. | Any whole number; the result must stay in the exponent limits. |

- **Result:** `Unit`: `u` raised to the power `k`.
- **Errors:**

  | Error | Cause | What to correct |
  |---|---|---|
  | `ErrInvalidInput` | `u` is affine. | Use a linear unit. |
  | `ErrNoValue` | An exponent does not fit 32 bits, the factor is too large, or the power of pi is outside -4 to 4. | Use a smaller `k`. |

- **Example:**

```go
foot, _ := unitsglue.FindUnit("ft")
area, err := unitsglue.Power(&foot, 2)
fmt.Println(err, area.Dimension().Exponents, area.Value())
```

```text
<nil> [0 2 0 0 0 0 0] 0.09290304
```

- **Method:** It multiplies the exponents of the dimension by `k` and raises the factor to the power `k`, with exact fractions.

### `Root`

- **In plain words:** Tells you the unit whose power is the unit that you give. Use it to go back from an area unit to a length unit.
- **Call:** `func Root(u *Unit, n int32) (Unit, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `*Unit` | any linear unit | The unit to take the root of. | Not affine. |
  | `n` | `int32` | none | The root. | 1 or more. |

- **Result:** `Unit`: the exact root of `u`.
- **Errors:**

  | Error | Cause | What to correct |
  |---|---|---|
  | `ErrInvalidInput` | `u` is affine, or `n` is less than 1. | Use a linear unit and `n` of 1 or more. |
  | `ErrNoValue` | The root is not exact. | Use a unit whose exponents and factor have an exact root. |

- **Example:**

```go
area, _ := unitsglue.ParseUnit("ft^2")
side, err := unitsglue.Root(&area, 2)
fmt.Println(err, side.Dimension().Exponents, side.Value())
```

```text
<nil> [0 1 0 0 0 0 0] 0.3048
```

- **Method:** It divides the exponents by `n` and takes the exact root of the factor.

### `FactorValue`

- **In plain words:** Gives you the number that you multiply by to change a unit to its SI unit. Use it when you want to show the scale of a unit, for example 0.0254 for the inch.
- **Call:** `func FactorValue[T Float](u *Unit) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `*Unit` | any unit | The unit. | None. |
  | `T` | `float32` or `float64` | none | The type argument: the type of the result. | The factor must be normal in `T`. |

- **Result:** `T`: the factor to change `u` to its SI unit.
- **Errors:**

  | Error | Cause | What to correct |
  |---|---|---|
  | `ErrNoValue` | The factor or the power of pi is outside the range of `T`, or too small to be normal. | Use `float64`. |

- **Example:**

```go
inch, _ := unitsglue.FindUnit("in")
f32, _ := unitsglue.FactorValue[float32](&inch)
f64, err := unitsglue.FactorValue[float64](&inch)
fmt.Println(err, f32, f64)
```

```text
<nil> 0.0254 0.0254
```

- **Method:** It rounds the exact fraction once to the number type.

### `NewConversion`

- **In plain words:** Tells you the exact rule to change one unit to another. Use it when you want to see the factor and the zero point, and not change a value yet.
- **Call:** `func NewConversion(from, to *Unit) (Conversion, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `from` | `*Unit` | any unit | The source unit. | Same dimension as `to`. Affine units are allowed. |
  | `to` | `*Unit` | any unit | The target unit. | Same dimension as `from`. |

- **Result:** `Conversion`: the exact rule. `Ratio()` is the factor (a `Rational`), `Zero()` is the zero point (a `Rational`) and `Pi()` is the power of pi (an `int32`).
- **Errors:**

  | Error | Cause | What to correct |
  |---|---|---|
  | `ErrDimensionMismatch` | The dimensions differ. | Use two units of the same kind. |
  | `ErrNoValue` | A part is too large, or the powers of pi differ and one unit is affine. | Use other units. |

- **Example:**

```go
from, _ := unitsglue.FindUnit("degF")
to, _ := unitsglue.FindUnit("degC")
rule, err := unitsglue.NewConversion(&from, &to)
fmt.Println(err, rule.Ratio(), rule.Zero(), rule.Pi())
```

```text
<nil> 5/9 32/1 0
```

- **Method:** It divides the factors of the two units and finds the zero point with exact fractions.

### `FindUnit`

- **In plain words:** Finds the unit for one symbol, for example `km` or `psi`. Use it when you have a name from the user and you need the unit.
- **Call:** `func FindUnit(symbol string) (Unit, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `symbol` | `string` | none | One unit symbol, with or without an SI prefix. | Capital letters count. Not empty. |

- **Result:** `Unit`.
- **Errors:**

  | Error | Cause | What to correct |
  |---|---|---|
  | `ErrInvalidInput` | The symbol is empty. | Give a symbol. |
  | `ErrUnknownUnit` | The symbol is not in the table. | Check the spelling and the capital letters. |
  | `ErrPrefixNotAllowed` | A prefix stands before a unit that takes no prefix, for example `kft`. | Remove the prefix. |
  | `ErrNoValue` | The factor of the prefixed unit is too large. | Use a smaller prefix. |

- **Example:**

```go
unit, err := unitsglue.FindUnit("km")
fmt.Println(err, unit.Value())
```

```text
<nil> 1000
```

- **Method:** It looks for the whole symbol in the unit table first, and then tries each prefix before a table symbol.

### `FindPrefix`

- **In plain words:** Finds an SI prefix by its symbol, for example `k` or `m`. Use it when you need the power of ten and the name of the prefix.
- **Call:** `func FindPrefix(symbol string) (*Prefix, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `symbol` | `string` | none | A prefix symbol. | Must match the whole symbol. Not empty. |

- **Result:** `*Prefix`, with the fields `Symbol` (`string`), `Name` (`string`) and `Exponent` (`int32`, the power of ten).
- **Errors:**

  | Error | Cause | What to correct |
  |---|---|---|
  | `ErrInvalidInput` | The symbol is empty. | Give a symbol. |
  | `ErrUnknownUnit` | The symbol is not in the prefix table. | Check the spelling. |

- **Example:**

```go
prefix, err := unitsglue.FindPrefix("k")
fmt.Println(err, prefix.Name, prefix.Exponent)
```

```text
<nil> kilo 3
```

- **Method:** It looks for the exact symbol in the prefix table.

### `ParseUnit`

- **In plain words:** Reads a unit written as text, for example `kg*m/s^2` or `lbf/in^2`, and gives you the unit. Use it when a person types the unit.
- **Call:** `func ParseUnit(text string) (Unit, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `text` | `string` | none | Unit text. | `*`, `/`, `^` with a whole exponent up to 99, spaces, up to 8 levels of brackets. |

- **Result:** `Unit`.
- **Errors:**

  | Error | Cause | What to correct |
  |---|---|---|
  | `ErrSyntax` | The text breaks the rules of unit text. | Correct the text at the byte `Position`. |
  | `ErrUnknownUnit` | A symbol is unknown. | Correct the symbol at `Position`. |
  | `ErrPrefixNotAllowed` | A prefix is not allowed. | Remove the prefix at `Position`. |
  | `ErrAffineInCompound` | `degC` or `degF` is part of a longer formula. | Use `delta_degC` or `delta_degF`. |
  | `ErrNoValue` | The exact value is too large. | Use smaller units. |

- **Example:**

```go
unit, err := unitsglue.ParseUnit("lbf/in^2")
fmt.Println(err, unit.Dimension().Exponents, unit.Value())
```

```text
<nil> [1 -1 -2 0 0 0 0] 6894.757293168362
```

- **Method:** It reads the text from left to right, finds each symbol with `find_unit`, and combines the units as it goes.

### `Convert`

- **In plain words:** Changes a number from one unit to another unit of the same kind. Use it for a single value, for example feet to metres or Fahrenheit to Celsius.
- **Call:** `func Convert[T Float](value T, from, to *Unit) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `value` | `T` (`float32` or `float64`) | `from` | The number to convert. | Finite. |
  | `from` | `*Unit` | any unit | The source unit. | Same dimension as `to`. |
  | `to` | `*Unit` | any unit | The target unit. | Same dimension as `from`. |

- **Result:** `T`: the value in the unit `to`. It has the same type as `value`, so a `float32` input gives single precision.
- **Errors:**

  | Error | Cause | What to correct |
  |---|---|---|
  | `ErrInvalidInput` | `value` is not finite. | Pass a finite number. |
  | `ErrDimensionMismatch` | The dimensions differ. | Use units of the same kind. |
  | `ErrNoValue` | The factor or the result is too large or too small for `T`. | Use `float64` or other units. |

- **Example:**

```go
from, _ := unitsglue.FindUnit("degF")
to, _ := unitsglue.FindUnit("degC")
celsius, err := unitsglue.Convert(212.0, &from, &to)
single, _ := unitsglue.Convert(float32(100), &to, &from)
fmt.Println(err, celsius, single)
```

```text
<nil> 100 212
```

- **Method:** It subtracts the zero point and multiplies by the conversion factor, which the library first computes exactly.

### `ConvertExact`

- **In plain words:** Changes a number from one unit to another with no rounding error. Use it when you need the exact fraction as the answer.
- **Call:** `func ConvertExact(value Rational, from, to *Unit) (Rational, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `value` | `Rational` | `from` | The number to convert, as an exact fraction. | None. |
  | `from` | `*Unit` | any unit | The source unit. | Same dimension as `to`; same power of pi. |
  | `to` | `*Unit` | any unit | The target unit. | Same dimension as `from`. |

- **Result:** `Rational`: the value in `to`, as an exact fraction. `String()` gives `num/den`.
- **Errors:**

  | Error | Cause | What to correct |
  |---|---|---|
  | `ErrDimensionMismatch` | The dimensions differ. | Use units of the same kind. |
  | `ErrNoValue` | A step needs a number that is too large, or the conversion includes pi (for example degrees to radians). | Use `Convert`. |

- **Example:**

```go
three, _ := unitsglue.RationalFromInt(big.NewInt(3))
foot, _ := unitsglue.FindUnit("ft")
metre, _ := unitsglue.FindUnit("m")
exact, err := unitsglue.ConvertExact(three, &foot, &metre)
fmt.Println(err, exact)
```

```text
<nil> 1143/1250
```

- **Method:** It subtracts the zero point and multiplies by the exact conversion factor.

### `ConvertText`

- **In plain words:** Changes a number from one unit text to another. Use it when both units come as text from a person, for example `"m"` and `"km"`.
- **Call:** `func ConvertText[T Float](value T, from, to string) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `value` | `T` (`float32` or `float64`) | `from` | The number to convert. | Finite. |
  | `from` | `string` | none | Source unit text. | As for `ParseUnit`. |
  | `to` | `string` | none | Target unit text. | As for `ParseUnit`. |

- **Result:** `T`: the value in the unit `to`.
- **Errors:**

  | Error | Cause | What to correct |
  |---|---|---|
  | `ErrInvalidInput` | `value` is not finite. | Pass a finite number. |
  | `ErrSyntax`, `ErrUnknownUnit`, `ErrPrefixNotAllowed`, `ErrAffineInCompound` | A text is not a valid unit. | Correct the text at `Position`. |
  | `ErrDimensionMismatch`, `ErrNoValue` | The conversion fails as for `Convert`. | Use units of the same kind, or `float64`. |

- **Example:**

```go
metres, err := unitsglue.ConvertText(2500.0, "m", "km")
fmt.Println(err, metres)
```

```text
<nil> 2.5
```

- **Method:** It reads both texts with `parse_unit` and then calls `convert`.

### `FormatBase`

- **In plain words:** Writes a dimension as text in SI base units, for example `kg*m^-1*s^-2` for pressure. Use it to show a person what a unit is made of.
- **Call:** `func FormatBase(d Dimension, buf []uint8) (string, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `Dimension` | SI exponents | The dimension to write. | None. |
  | `buf` | `[]uint8` | none | A byte slice that you own. | Long enough for the text (64 bytes is enough). |

- **Result:** `string`: the text, a part of `buf`. A dimension with no exponents gives `1`.
- **Errors:**

  | Error | Cause | What to correct |
  |---|---|---|
  | `ErrInvalidInput` | `buf` is too short for the text. | Pass a longer slice. |

- **Example:**

```go
unit, _ := unitsglue.ParseUnit("Pa")
text, err := unitsglue.FormatBase(unit.Dimension(), make([]uint8, 64))
fmt.Println(err, text)
```

```text
<nil> kg*m^-1*s^-2
```

- **Method:** It writes the SI base symbols that have an exponent, joined by `*`, with `^` and the exponent when it is not 1.

### `SymbolOf`

- **In plain words:** Gives you the symbol of a unit from the table. Use it to find the name that you show for a unit that you computed.
- **Call:** `func SymbolOf(u *Unit) (string, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `*Unit` | any unit | The unit. | Equal to a unit of the table. |

- **Result:** `string`: the symbol, for example `L` for the litre.
- **Errors:**

  | Error | Cause | What to correct |
  |---|---|---|
  | `ErrInvalidInput` | No unit in the table is equal to `u`. | Use `FormatBase` to show what the unit is made of. |

- **Example:**

```go
unit, _ := unitsglue.ParseUnit("dm^3")
symbol, err := unitsglue.SymbolOf(&unit)
fmt.Println(err, symbol)
```

```text
<nil> L
```

- **Method:** It returns the first table row that equals the unit in dimension, factor, power of pi and offset.

### `Arguments`

- **In plain words:** Lists the arguments of one function of another ricemath library, with the unit that its spec states for each. Use it to know which units that function expects.
- **Call:** `func Arguments(krate, function, variant string) ([]Argument, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `krate` | `string` | none | The package name of the other library. | Exact; capital letters and spaces count. |
  | `function` | `string` | none | The function name. | Exact. |
  | `variant` | `string` | none | The variant, for example `si` or `ip`. | Exact. |

- **Result:** `[]Argument`. Each has `Krate`, `Function`, `Variant`, `Name`, `Stated` (the unit text in the spec), `Expression` (the unit text in this package's grammar), `Role` (`RoleInput` or `RoleOutput`) and `Unit`.
- **Errors:**

  | Error | Cause | What to correct |
  |---|---|---|
  | `ErrInvalidInput` | The package, the function or the variant is not in the table. `Name` says which. | Correct that name. |

- **Example:**

```go
list, err := unitsglue.Arguments("ricemath-psychro", "calc_from_rel_hum", "si")
fmt.Println(err, len(list), list[0].Name, list[0].Stated)
```

```text
<nil> 10 t_dry_bulb degC
```

- **Method:** It looks for the package, the function and the variant in the table, in this order.

### `FindArgument`

- **In plain words:** Finds one argument of a function of another ricemath library by its name. Use it when you need the unit of one input.
- **Call:** `func FindArgument(krate, function, variant, name string) (*Argument, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | krate, function, variant | `string` | none | As for `Arguments`. | Exact. |
  | `name` | `string` | none | The argument name. | Exact. |

- **Result:** `*Argument`, with the fields listed for `Arguments`.
- **Errors:**

  | Error | Cause | What to correct |
  |---|---|---|
  | `ErrInvalidInput` | The package, the function, the variant or the argument name is not in the table. | Correct that name. |

- **Example:**

```go
arg, err := unitsglue.FindArgument("ricemath-psychro", "calc_from_rel_hum", "si", "t_dry_bulb")
fmt.Println(err, arg.Name, arg.Stated, arg.Role == unitsglue.RoleInput)
```

```text
<nil> t_dry_bulb degC true
```

- **Method:** It calls `arguments` and takes the first argument with that name.

### `CheckArgument`

- **In plain words:** Tells you if the unit of your value fits an argument, and how to convert it. Use it before you pass a value to a function of another library.
- **Call:** `func CheckArgument(argument *Argument, unit *Unit) (Conversion, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `argument` | `*Argument` | none | One argument from `Arguments` or `FindArgument`. | None. |
  | `unit` | `*Unit` | any unit | The unit of your value. | Same dimension as the argument. |

- **Result:** `Conversion`: the exact rule from your unit to the unit of the argument.
- **Errors:**

  | Error | Cause | What to correct |
  |---|---|---|
  | `ErrDimensionMismatch` | The dimensions differ. | Use a unit of the right kind. |
  | `ErrNoValue` | A part of the rule is too large. | Use another unit. |

- **Example:**

```go
arg, _ := unitsglue.FindArgument("ricemath-psychro", "calc_from_rel_hum", "si", "t_dry_bulb")
fahrenheit, _ := unitsglue.FindUnit("degF")
rule, err := unitsglue.CheckArgument(arg, &fahrenheit)
fmt.Println(err, rule.Ratio(), rule.Zero())
```

```text
<nil> 5/9 32/1
```

- **Method:** It calls `conversion` from your unit to the unit of the argument.

## Errors

Each function returns an `error`. The error is one of seven types. Use `errors.Is` with a sentinel value to find the kind. Use `errors.As` with a pointer to the concrete type to read its fields. Positions are zero-based byte offsets in the text.

| Sentinel (for `errors.Is`) | Type (for `errors.As`) | Fields | Message |
|---|---|---|---|
| `ErrInvalidInput` | `*InvalidInputError` | `Name`, `Reason` | `invalid input {name}: {reason}` |
| `ErrSyntax` | `*SyntaxError` | `Position`, `Reason` | `syntax error at byte {position}: {reason}` |
| `ErrUnknownUnit` | `*UnknownUnitError` | `Position` | `unknown unit at byte {position}` |
| `ErrPrefixNotAllowed` | `*PrefixNotAllowedError` | `Position` | `the unit at byte {position} takes no prefix` |
| `ErrAffineInCompound` | `*AffineInCompoundError` | `Position` | `the affine unit at byte {position} is in a compound expression (use delta_degC or delta_degF)` |
| `ErrDimensionMismatch` | `*DimensionMismatchError` | `From`, `To` (dimension text) | `dimension mismatch: {from} and {to}` |
| `ErrNoValue` | `*NoValueError` | `Reason` | `no value: {reason}` |

A wrapped error also works with `errors.Is` and `errors.As`. A value that is not finite is an invalid input. A result that the number type cannot hold gives `ErrNoValue`.

## Number types

- `float64` is double precision. It is the normal choice.
- `float32` is single precision. Write `Convert(float32(x), ...)` or `FactorValue[float32](&unit)`. The library rounds once to single precision. A conversion factor must be a normal `float32` number (not below about 1.18e-38), or the call gives `ErrNoValue`.
- A defined type, for example `type Meters float64`, works too.
- Exact values use `Rational`. It is a fraction of two whole numbers, each up to 2^127 - 1 in size.
- `Dimension` exponents are `int32`.

## Accuracy

The Rust library was compared with 3,662 checks. Exact results had to be equal text. Float results were compared with high-precision values. The largest error was 1.299, in units of `eps * scale + tiny`. That is about one step of the number type. The limit of each check is 4 or more of those units.

The Go tests replay the same checks, including the expected errors. Each Go result is inside the limit of its check. Go and Rust can differ in the last bits, because the `math` functions of Go use other algorithms. Bit-identical results are not promised.

## Release notes

Newest first. These are the changes that a Go user can see. See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-units-glue/blob/main/CHANGELOG.md).

- **Published.** The Go module `ricemath.com/units-glue` v0.1.2 is on proxy.golang.org. Install it with `go get ricemath.com/units-glue@v0.1.2`, or build it from a checkout.
- The Go functions have the same names and checks as the Rust crate `ricemath-units-glue` (crates.io, 0.1.0 and 0.1.1, both released 2026-12-08): 17 functions, with `float32` and `float64`.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-units-glue/issues).

## Bulk call

`CallBatch(function uint32, inputs, outputs [][]float64, status []int32) error` runs `convert`, `convert_u` or
`factor_value` on a whole column with one call; the loop is inside the library. `BulkFind(name)` gives the function id.
A column of length 1 is used for every row. A bad row is NaN with its status code (`StatusInvalidInput` and the
other `Status` constants); a call of a wrong shape returns a `*BulkError`. See `docs/guide/bulk-data.md`.

### Statistics and bulk shapes

`BulkFunctions()` returns each function's `ID`, `Name`, `Inputs` and `Outputs`.
The lengths of `Inputs` and `Outputs` give the shape (`bulk_shape` in C).
`NewBulkStats(columns)` makes empty running summaries, one per result column.
Pass them to `CallBatchStats(function, inputs, outputs, status, stats, firstRow)`;
`firstRow` is the first row's index in the whole input when processing chunks.
Read a column with `stats.Column(i)`: `Count`, `Failed`, `Mean`, `StdDev`,
`Min`, `MinRow`, `Max` and `MaxRow` are its named fields. Failed rows are
counted and excluded from the other statistics. Undefined statistics are NaN;
undefined extreme row indices are 0. `StdDev` is the sample standard deviation.
`MergeBulkStats(a, b)` returns joined statistics without changing its inputs,
or nil if the column counts differ. For one summary, use one column.

### `ConvertTable`

- **In plain words:** Changes a table of values, each with its own unit text, to one target unit in one call.
- **Call:** `func ConvertTable[T Float](values []T, fromUnits []string, toUnit string, out []T, rowErrors []error) (TableSummary, error)`
- **Inputs:** `values` and their `fromUnits` texts; the target `toUnit`; caller-owned `out` and `rowErrors` slices. All slices have the same length. Empty input is valid.
- **Result:** `TableSummary` has `Converted`, `Failed`, `FirstFailed` (a zero-based index, or -1 when none failed) and the target `Dimension`. A good row clears its error; a bad row writes NaN and its error.
- **Errors:** Checks `fromUnits` length, target text, `out` length and `rowErrors` length in that order. A call error leaves both buffers unchanged. Invalid source text, nonfinite values, dimension mismatch or overflow fail only their row.
- **Example:**

```go
out, rowErrors := make([]float64, 3), make([]error, 3)
summary, err := unitsglue.ConvertTable([]float64{12, 3, 250}, []string{"in", "ft", "cm"}, "m", out, rowErrors)
fmt.Println(err, summary.Converted, summary.Failed, summary.FirstFailed)
fmt.Printf("%.4f %.4f %.4f\n", out[0], out[1], out[2])
```

```text
<nil> 3 0 -1
0.3048 0.9144 2.5000
```

- **Method:** Parses the target once and reuses consecutive equal source texts, then calls `Convert` for each parsed row. Affine temperatures follow the scalar conversion rules.

## Technical notes

- The module path is `ricemath.com/units-glue` and the package name is `unitsglue`. Each release is a git tag of the form `go/vX.Y.Z`. The version is the version of the Rust crate. Version 0 makes no stability promise. See [go/CHANGELOG.md](https://github.com/ricemath/ricemath-units-glue/blob/main/go/CHANGELOG.md).
- This package is a port of the Rust crate. It does the same steps, and it keeps the generated tables of the crate. `Rational` uses `math/big` and keeps the 128-bit limits of the Rust code.
- Go computes `float32` operations in `float64` and then rounds. Products that feed a sum are written `T(x*y) + z`, so that no machine fuses them.
- The gate runs `go build`, `go vet`, the tests with the race detector, and cross builds for `linux/arm64`, `darwin/arm64`, `windows/amd64`, `js/wasm` and `linux/s390x`.
- More: [docs/go.md](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/go.md) and the [package documentation](https://pkg.go.dev/ricemath.com/units-glue).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

