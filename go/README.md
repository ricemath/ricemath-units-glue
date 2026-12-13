# unitsglue, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-units-glue/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-units-glue/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-units-glue/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-units-glue/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#vb)

`unitsglue` is the Go package of the library `ricemath-units-glue`. Here is what the library does, in plain words:

Numbers in engineering have units: metres, feet, pounds, pascals, degrees. A mistake with a unit can ruin a result. This library helps you to avoid that mistake.
It knows many units and how they relate to each other. You give it a number and two units, and it gives you the number in the second unit.
It also refuses a conversion that makes no sense, for example feet into kilograms.
Programmers use it in their own tools, for example in a calculator for roof frames or for air conditioning.
Example: you have a pressure of 30 psi (pounds of force on each square inch). The library tells you that this is about 206 843 pascals. It will not turn 30 psi into metres.

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/units-glue.svg)](https://pkg.go.dev/ricemath.com/units-glue)

## Install

The package is not released yet. `go get` does not work yet. Build it from a checkout of the repository:

```sh
git clone https://github.com/ricemath/ricemath-units-glue
cd ricemath-units-glue/go
go build ./...
go test ./...
```

- Go version: 1.24 or later.
- Platforms: any platform that Go supports. The package needs no cgo (no C compiler) and no other module. It only uses the Go standard library.
- Module path: `ricemath.com/units-glue`. Package name: `unitsglue`.
- Import line: `import unitsglue "ricemath.com/units-glue"`.

To run a program that uses the package, save it in a new folder inside `go/`, for example `go/quickstart/main.go`. Then run `go run ./quickstart` from the `go/` folder.

## Quick start

This program finds the unit pound-force (`lbf`) and the unit one per square inch (`in^-2`). It multiplies them and prints the factor of the result in SI units (the metric system).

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

This program shows an error. The value `1.7e308` is too large to be written in feet. `Convert` gives an error, and the program tests it with `errors.Is` and `errors.As`.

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

Each function returns a value and an `error`. Pass units as pointers (`&unit`). The examples in the sections below leave out the error check to stay short. Use the check of the Quick start in your own code.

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
| [`Convert`](#convert) | Convert a float value between two units. |
| [`ConvertExact`](#convertexact) | Convert a `Rational` value exactly. |
| [`FormatBase`](#formatbase) | Write a dimension as text. |
| [`SymbolOf`](#symbolof) | Get the symbol of a unit, if it has one. |
| [`ParseUnit`](#parseunit) | Read a unit expression such as `kg*m/s^2`. |
| [`ConvertText`](#converttext) | Convert a float value between two unit texts. |
| [`Arguments`](#arguments) | List the arguments of a function of the signature table. |
| [`FindArgument`](#findargument) | Find one argument by name. |
| [`CheckArgument`](#checkargument) | Check a unit against an argument. It returns a `Conversion`. |

Not in this language: converter, ratio, zero, apply, convert_slice. Go has no batch port. To convert many values, call `Convert` in a loop. A `Conversion` from `NewConversion` has the methods `Ratio()`, `Zero()` and `Pi()`.

### `Product`
- **In plain words:** Tells you the unit that you get when you multiply two units. Use it to build a new unit, for example force times length gives energy.
- **Call:** `func Product(a, b *Unit) (Unit, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `*Unit` | any | The first unit. | Not affine (not `degC`, not `degF`). |
  | `b` | `*Unit` | any | The second unit. | Not affine. |

- **Result:** a `Unit`. It is the product of `a` and `b`, in SI terms.
- **Errors:** `*InvalidInputError` (`ErrInvalidInput`) when `a` or `b` is affine: use a difference unit such as `delta_degC`. `*NoValueError` (`ErrNoValue`) when a dimension exponent does not fit in 32 bits, the factor is too large, or the power of pi is outside -4 to 4: use smaller units.
- **Example:**

  ```go
  lbf, _ := unitsglue.FindUnit("lbf")
  ft, _ := unitsglue.FindUnit("ft")
  work, _ := unitsglue.Product(&lbf, &ft)
  fmt.Printf("%.10g\n", work.Value())
  ```

  ```text
  1.355817948
  ```

- **Method:** It adds the exponents of the dimensions and multiplies the factors, with exact fractions.

### `Quotient`
- **In plain words:** Tells you the unit that you get when you divide one unit by another. Use it for rates, for example metres divided by seconds gives a speed.
- **Call:** `func Quotient(a, b *Unit) (Unit, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `*Unit` | any | The unit to divide. | Not affine. |
  | `b` | `*Unit` | any | The divisor unit. | Not affine. |

- **Result:** a `Unit`. It is `a` divided by `b`.
- **Errors:** `*InvalidInputError` when `a` or `b` is affine. `*NoValueError` when an exponent does not fit in 32 bits, the factor is too large, or the power of pi is outside -4 to 4.
- **Example:**

  ```go
  m, _ := unitsglue.FindUnit("m")
  s, _ := unitsglue.FindUnit("s")
  speed, _ := unitsglue.Quotient(&m, &s)
  fmt.Println(speed.Dimension().Exponents)
  ```

  ```text
  [0 1 -1 0 0 0 0]
  ```

- **Method:** It subtracts the exponents of the dimensions and divides the factors, with exact fractions.

### `Power`
- **In plain words:** Tells you the unit that you get when you multiply a unit by itself several times. Use it for area (length squared) or volume (length cubed).
- **Call:** `func Power(u *Unit, k int32) (Unit, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `*Unit` | any | The unit to raise. | Not affine. |
  | `k` | `int32` | none | The exponent. | Positive, zero or negative. The result must stay inside the limits of the exponents. |

- **Result:** a `Unit`. It is `u` to the power `k`.
- **Errors:** `*InvalidInputError` when `u` is affine. `*NoValueError` when an exponent does not fit in 32 bits, the factor is too large, or the power of pi is outside -4 to 4: use a smaller `k`.
- **Example:**

  ```go
  ft, _ := unitsglue.FindUnit("ft")
  area, _ := unitsglue.Power(&ft, 2)
  fmt.Printf("%.8g\n", area.Value())
  ```

  ```text
  0.09290304
  ```

- **Method:** It multiplies the exponents of the dimension by `k` and raises the factor to the power `k`, with exact fractions.

### `Root`
- **In plain words:** Tells you the unit whose power is the unit that you give. Use it to go back from an area unit to a length unit.
- **Call:** `func Root(u *Unit, n int32) (Unit, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `*Unit` | any | The unit to take the root of. | Not affine. |
  | `n` | `int32` | none | The root: 2 is a square root. | 1 or more. |

- **Result:** a `Unit`. Its `n`-th power is `u`.
- **Errors:** `*InvalidInputError` when `u` is affine or `n` is less than 1. `*NoValueError` when the root is not exact: an exponent or the power of pi is not a multiple of `n`, or the factor has no exact root. Choose a unit that has an exact root.
- **Example:**

  ```go
  ft, _ := unitsglue.FindUnit("ft")
  area, _ := unitsglue.Power(&ft, 2)
  side, _ := unitsglue.Root(&area, 2)
  fmt.Printf("%.8g\n", side.Value())
  ```

  ```text
  0.3048
  ```

- **Method:** It divides the exponents by `n` and takes the exact root of the factor.

### `FactorValue`
- **In plain words:** Gives you the number that you multiply by to change a unit to its SI unit. Use it when you want to show the scale of a unit, for example 0.0254 for the inch.
- **Call:** `func FactorValue[T Float](u *Unit) (T, error)`. Write the type in brackets: `FactorValue[float64](&u)` or `FactorValue[float32](&u)`. The `float32` form gives the single-precision (32-bit) result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `*Unit` | any | The unit. | None. |

- **Result:** a `T` (`float32` or `float64`). It is the factor to multiply by to get the SI unit. For `float32` it is rounded once to 32 bits.
- **Errors:** `*NoValueError` when the factor or the power of pi is outside the range of the type, or too small to be a normal number (for `float32`, below about 1.18e-38).
- **Example:**

  ```go
  in, _ := unitsglue.FindUnit("in")
  wide, _ := unitsglue.FactorValue[float64](&in)
  narrow, _ := unitsglue.FactorValue[float32](&in)
  fmt.Printf("%.10g %.10g\n", wide, narrow)
  ```

  ```text
  0.0254 0.02539999969
  ```

- **Method:** It rounds the exact fraction once to the number type.

### `NewConversion`
- **In plain words:** Tells you the exact rule to change one unit to another. Use it when you want to see the factor and the zero point, and not change a value yet.
- **Call:** `func NewConversion(from, to *Unit) (Conversion, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `from` | `*Unit` | any | The unit to convert from. | Same dimension as `to`. Affine units are allowed. |
  | `to` | `*Unit` | any | The unit to convert to. | Same dimension as `from`. |

- **Result:** a `Conversion`. It holds `Ratio()` and `Zero()` (both `Rational`) and `Pi()` (`int32`, the power of pi). A source value `v` becomes `(v - zero) * ratio * pi^pi`.
- **Errors:** `*DimensionMismatchError` when the dimensions differ: pick units of the same kind. `*NoValueError` when a part is too large, or the powers of pi differ and one unit is affine.
- **Example:**

  ```go
  degF, _ := unitsglue.FindUnit("degF")
  degC, _ := unitsglue.FindUnit("degC")
  c, _ := unitsglue.NewConversion(&degF, &degC)
  fmt.Printf("ratio %s, zero %s\n", c.Ratio(), c.Zero())
  ```

  ```text
  ratio 5/9, zero 32/1
  ```

- **Method:** It divides the factors of the two units and finds the zero point with exact fractions.

### `FindUnit`
- **In plain words:** Finds the unit for one symbol, for example `km` or `psi`. Use it when you have a name from the user and you need the unit.
- **Call:** `func FindUnit(symbol string) (Unit, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `symbol` | `string` | none | One unit symbol, with an SI prefix or without. | Capital letters count. Not empty. |

- **Result:** a `Unit`. Use `Value()` for its factor as a `float64`.
- **Errors:** `*UnknownUnitError` (`ErrUnknownUnit`) when the symbol is empty or unknown: check the spelling. `*PrefixNotAllowedError` (`ErrPrefixNotAllowed`) when a prefix stands before a unit that takes no prefix, for example `kft`: remove the prefix. `*NoValueError` when the factor of the prefixed unit is too large.
- **Example:**

  ```go
  km, _ := unitsglue.FindUnit("km")
  fmt.Printf("%.10g\n", km.Value())
  ```

  ```text
  1000
  ```

- **Method:** It looks for the whole symbol in the unit table first, and then tries each prefix before a table symbol.

### `FindPrefix`
- **In plain words:** Finds an SI prefix by its symbol, for example `k` or `m`. Use it when you need the power of ten and the name of the prefix.
- **Call:** `func FindPrefix(symbol string) (*Prefix, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `symbol` | `string` | none | The prefix symbol. | It must match the whole symbol. |

- **Result:** a `*Prefix` with the fields `Symbol`, `Name` and `Exponent` (`int32`, the power of ten).
- **Errors:** `*UnknownUnitError` when the symbol is empty or not in the prefix table: check the spelling.
- **Example:**

  ```go
  p, _ := unitsglue.FindPrefix("k")
  fmt.Printf("%s %d\n", p.Name, p.Exponent)
  ```

  ```text
  kilo 3
  ```

- **Method:** It looks for the exact symbol in the prefix table.

### `Convert`
- **In plain words:** Changes a number from one unit to another unit of the same kind. Use it for a single value, for example feet to metres or Fahrenheit to Celsius.
- **Call:** `func Convert[T Float](value T, from, to *Unit) (T, error)`. The type of `value` sets the type of the result: `float64` for double precision, `float32` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `value` | `T` | `from` | The number to convert. | Finite. |
  | `from` | `*Unit` | none | The unit of `value`. | Same dimension as `to`. |
  | `to` | `*Unit` | none | The unit of the result. | Same dimension as `from`. |

- **Result:** a `T`. It is the value in the unit `to`.
- **Errors:** `*InvalidInputError` when `value` is not a finite number: pass a real number. `*DimensionMismatchError` when the dimensions differ: pick units of the same kind. `*NoValueError` when the factor or the result is too large or too small for the type: use `float64` or other units.
- **Example:**

  ```go
  psi, _ := unitsglue.FindUnit("psi")
  pa, _ := unitsglue.FindUnit("Pa")
  value, _ := unitsglue.Convert(30.0, &psi, &pa)
  fmt.Printf("%.10g\n", value)
  ```

  ```text
  206842.7188
  ```

- **Method:** It subtracts the zero point and multiplies by the conversion factor, which the library first computes exactly.

### `ConvertExact`
- **In plain words:** Changes a number from one unit to another with no rounding error. Use it when you need the exact fraction as the answer.
- **Call:** `func ConvertExact(value Rational, from, to *Unit) (Rational, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `value` | `Rational` | `from` | The number as an exact fraction. Make it with `NewRational` or `RationalFromInt`. | Fraction limits of 128 bits. |
  | `from` | `*Unit` | none | The unit of `value`. | Same dimension as `to`; no difference in the power of pi. |
  | `to` | `*Unit` | none | The unit of the result. | Same dimension as `from`. |

- **Result:** a `Rational`. It is the value in the unit `to`. Print it with `String()` (`num/den`).
- **Errors:** `*DimensionMismatchError` when the dimensions differ. `*NoValueError` when a step needs a number that is too large, or the conversion includes pi (for example degrees to radians): use `Convert` for that case.
- **Example:**

  ```go
  ft, _ := unitsglue.FindUnit("ft")
  m, _ := unitsglue.FindUnit("m")
  three, _ := unitsglue.RationalFromInt(big.NewInt(3))
  result, _ := unitsglue.ConvertExact(three, &ft, &m)
  fmt.Println(result)
  ```

  ```text
  1143/1250
  ```

- **Method:** It subtracts the zero point and multiplies by the exact conversion factor.

### `FormatBase`
- **In plain words:** Writes a dimension as text in SI base units, for example `kg*m^-1*s^-2` for pressure. Use it to show a person what a unit is made of.
- **Call:** `func FormatBase(d Dimension, buf []uint8) (string, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `Dimension` | none | The dimension. Get it with `u.Dimension()`. | None. |
  | `buf` | `[]uint8` | none | A byte slice that you own. The function writes the text in it. | Long enough for the text; 32 bytes is enough for all units that the table holds. |

- **Result:** a `string`. A dimension with no exponents gives `1`.
- **Errors:** `*InvalidInputError` with `Name` equal to `buf` when `buf` is too short. Give a longer slice. The slice stays unchanged.
- **Example:**

  ```go
  pressure, _ := unitsglue.ParseUnit("Pa")
  buf := make([]uint8, 32)
  text, _ := unitsglue.FormatBase(pressure.Dimension(), buf)
  fmt.Println(text)
  ```

  ```text
  kg*m^-1*s^-2
  ```

- **Method:** It writes the SI base symbols that have an exponent, joined by `*`, with `^` and the exponent when it is not 1.

### `SymbolOf`
- **In plain words:** Gives you the symbol of a unit from the table. Use it to find the name that you show for a unit that you computed.
- **Call:** `func SymbolOf(u *Unit) (string, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | `*Unit` | any | The unit. | It must be equal to a unit of the table. |

- **Result:** a `string`, the first symbol of the table that matches.
- **Errors:** `*InvalidInputError` with `Name` equal to `u` when no unit in the table is equal to `u`. Show the unit in another way, for example with `FormatBase`.
- **Example:**

  ```go
  l, _ := unitsglue.FindUnit("L")
  symbol, _ := unitsglue.SymbolOf(&l)
  fmt.Println(symbol)
  ```

  ```text
  L
  ```

- **Method:** It returns the first table row that equals the unit in dimension, factor, power of pi and offset.

### `ParseUnit`
- **In plain words:** Reads a unit written as text, for example `kg*m/s^2` or `lbf/in^2`, and gives you the unit. Use it when a person types the unit.
- **Call:** `func ParseUnit(text string) (Unit, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `text` | `string` | none | The unit text. It can use `*`, `/`, `^`, brackets and spaces. | Exponent: whole number, size at most 99. Brackets: at most 8 levels. Use `degC` and `degF` alone. |

- **Result:** a `Unit`.
- **Errors:** `*SyntaxError` (`ErrSyntax`) when the text breaks the rules of unit text; read `Position` and `Reason`. `*UnknownUnitError` when a symbol is unknown. `*PrefixNotAllowedError` when a prefix is not allowed. `*AffineInCompoundError` (`ErrAffineInCompound`) when `degC` or `degF` is part of a longer formula: use `delta_degC` or `delta_degF`. `*NoValueError` when the exact value is too large.
- **Example:**

  ```go
  u, _ := unitsglue.ParseUnit("lbf/in^2")
  fmt.Printf("%v %.10g\n", u.Dimension().Exponents, u.Value())
  ```

  ```text
  [1 -1 -2 0 0 0 0] 6894.757293
  ```

- **Method:** It reads the text from left to right, finds each symbol with `FindUnit`, and combines the units as it goes.

### `ConvertText`
- **In plain words:** Changes a number from one unit text to another. Use it when both units come as text from a person, for example `"m"` and `"km"`.
- **Call:** `func ConvertText[T Float](value T, from, to string) (T, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `value` | `T` | `from` | The number to convert. | Finite. |
  | `from` | `string` | none | The unit text of `value`. | As for `ParseUnit`. |
  | `to` | `string` | none | The unit text of the result. | As for `ParseUnit`. |

- **Result:** a `T`. It is the value in the unit `to`. A `float32` value gives a single-precision result.
- **Errors:** `*InvalidInputError` when `value` is not finite. The errors of `ParseUnit` when a text is not a valid unit. The errors of `Convert` when the conversion fails.
- **Example:**

  ```go
  fahrenheit, _ := unitsglue.ConvertText(100.0, "degC", "degF")
  fmt.Println(fahrenheit)
  ```

  ```text
  212
  ```

- **Method:** It reads both texts with `ParseUnit` and then calls `Convert`.

### `Arguments`
- **In plain words:** Lists the arguments of one function of another ricemath library, with the unit that its spec states for each. Use it to know which units that function expects.
- **Call:** `func Arguments(krate, function, variant string) ([]Argument, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `krate` | `string` | none | The package name of the library, for example `ricemath-psychro`. | Capital letters and spaces count. |
  | `function` | `string` | none | The function name. | As above. |
  | `variant` | `string` | none | The variant, for example `si` or `ip`. | As above. |

- **Result:** a slice of `Argument`. Each one has `Krate`, `Function`, `Variant`, `Role` (input or output), `Name`, `Stated` (the unit as the spec states it), `Expression` and `Unit`.
- **Errors:** `*InvalidInputError` when the package, the function or the variant is not in the table. Its `Name` field says which one. Correct that name.
- **Example:**

  ```go
  list, _ := unitsglue.Arguments("ricemath-psychro", "calc_from_rel_hum", "si")
  for _, a := range list {
  	fmt.Printf("%s %s %s\n", a.Role, a.Name, a.Stated)
  }
  ```

  ```text
  input t_dry_bulb degC
  input rel_hum 1
  input pressure Pa
  output hum_ratio kg/kg
  output t_wet_bulb degC
  output t_dew_point degC
  output vap_pres Pa
  output moist_air_enthalpy J/kg
  output moist_air_volume m3/kg
  output degree_of_saturation 1
  ```

- **Method:** It looks for the package, the function and the variant in the table, in this order.

### `FindArgument`
- **In plain words:** Finds one argument of a function of another ricemath library by its name. Use it when you need the unit of one input.
- **Call:** `func FindArgument(krate, function, variant, name string) (*Argument, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `krate`, `function`, `variant` | `string` | none | As for `Arguments`. | As for `Arguments`. |
  | `name` | `string` | none | The argument name. | It must exist in the function. |

- **Result:** a `*Argument`, with its stated unit.
- **Errors:** `*InvalidInputError` when the package, the function or the variant is not in the table, or the function has no argument with that name. Its `Name` field says which one.
- **Example:**

  ```go
  a, _ := unitsglue.FindArgument("ricemath-psychro", "calc_from_rel_hum", "si", "t_dry_bulb")
  fmt.Printf("%s %s\n", a.Name, a.Stated)
  ```

  ```text
  t_dry_bulb degC
  ```

- **Method:** It calls `Arguments` and takes the first argument with that name.

### `CheckArgument`
- **In plain words:** Tells you if the unit of your value fits an argument, and how to convert it. Use it before you pass a value to a function of another library.
- **Call:** `func CheckArgument(argument *Argument, unit *Unit) (Conversion, error)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `argument` | `*Argument` | none | One argument from `Arguments` or `FindArgument`. | None. |
  | `unit` | `*Unit` | any | The unit of your value. | Same dimension as the argument. |

- **Result:** a `Conversion`: the exact rule to change your unit to the unit of the argument.
- **Errors:** `*DimensionMismatchError` when the dimensions differ: your value is of another kind. `*NoValueError` when a part of the rule is too large.
- **Example:**

  ```go
  a, _ := unitsglue.FindArgument("ricemath-psychro", "calc_from_rel_hum", "si", "t_dry_bulb")
  degF, _ := unitsglue.FindUnit("degF")
  c, _ := unitsglue.CheckArgument(a, &degF)
  fmt.Printf("ratio %s, zero %s\n", c.Ratio(), c.Zero())
  ```

  ```text
  ratio 5/9, zero 32/1
  ```

- **Method:** It calls `NewConversion` from your unit to the unit of the argument.

## Errors

Each function returns an `error`. Test the kind of an error with `errors.Is` and a sentinel (a fixed error value). Read the fields of an error with `errors.As` and a pointer to the concrete type.

```go
_, err := unitsglue.ParseUnit("furlong")
if errors.Is(err, unitsglue.ErrUnknownUnit) {
	var detail *unitsglue.UnknownUnitError
	if errors.As(err, &detail) {
		fmt.Println("unknown unit at byte", detail.Position)
	}
}
```

Positions are zero-based UTF-8 byte offsets (counted in bytes, not characters).

| Sentinel (for `errors.Is`) | Type (for `errors.As`) | Fields | Text |
|---|---|---|---|
| `ErrInvalidInput` | `*InvalidInputError` | `Name`, `Reason` | `invalid input {name}: {reason}` |
| `ErrSyntax` | `*SyntaxError` | `Position`, `Reason` | `syntax error at byte {position}: {reason}` |
| `ErrUnknownUnit` | `*UnknownUnitError` | `Position` | `unknown unit at byte {position}` |
| `ErrPrefixNotAllowed` | `*PrefixNotAllowedError` | `Position` | `the unit at byte {position} takes no prefix` |
| `ErrAffineInCompound` | `*AffineInCompoundError` | `Position` | `the affine unit at byte {position} is in a compound expression (use delta_degC or delta_degF)` |
| `ErrDimensionMismatch` | `*DimensionMismatchError` | `From`, `To` (dimension text) | `dimension mismatch: {from} and {to}` |
| `ErrNoValue` | `*NoValueError` | `Reason` | `no value: {reason}` |

A number that is not finite (infinity or not-a-number) is an invalid input. A result that the type cannot hold is `ErrNoValue`. A conversion factor that is not zero must be a normal number in the chosen type. A result that is subnormal (very close to zero) is accepted.

## Number types

- `Float` is the type set `~float32 | ~float64`. It accepts `float32`, `float64` and defined types with one of them as underlying type.
- `float64` is double precision. `float32` is single precision. The type of the input, or the type in brackets, picks the precision.
- `Rational` is an exact fraction. It uses `math/big`, and it keeps the limit of 128-bit signed integers for the numerator and the denominator. Make it with `NewRational` or `RationalFromInt`; read it with `Numer()` and `Denom()`. They return copies.
- `Dimension` holds `Exponents`, seven whole numbers: the powers of kg, m, s, A, K, mol and cd, in this order. `NewDimension` makes one.
- `Unit` maps a value to SI as `(value + offset) * factor * pi^pi`. Its methods are `Dimension`, `Factor`, `Pi`, `Offset`, `Value` and `IsAffine`. An affine unit has an offset that is not zero (`degC`, `degF`).
- `Conversion` maps a source value to a target value as `(value - zero) * ratio * pi^pi`.

## Accuracy

The Go tests replay the reference results of the Rust library. They compare each Go result with a result that was computed with exact fractions or with high-precision numbers, and with values from `scipy.constants`. Each Go result is inside the limit of its row. Exact functions (`Product`, `Quotient`, `Power`, `Root`, `NewConversion`, `ConvertExact`, `FormatBase`, `SymbolOf`) have an error of 0 in the report.

The largest error of a float result is 1.299. This number is in units of `eps * scale + tiny`, where `eps` is the rounding step of the float type. It is not a relative error.

Go and Rust can differ in the last bits, because the `math` functions of Go use other algorithms. The library does not promise bit-identical results.

## Release notes

Newest first. This list holds only what a user of Go can see. The [full release notes](https://github.com/ricemath/ricemath-units-glue/blob/main/CHANGELOG.md) list all changes.

- **Not released yet.** The Go package is in the repository. It has 17 functions, the same as the Rust library. `go get` does not work yet. Build it from a checkout, as the Install section shows.
- This page, with a plain-language section for each function.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-units-glue/issues).

## Technical notes

This section is for maintainers.

- The module has no `require` line and no `go.sum` file. The package uses only the Go standard library.
- The version of the Go package is the version of the Rust crate. A release is a git tag of the form `go/vX.Y.Z`. Version 0 makes no promise of a stable API. See the [Go changelog](https://github.com/ricemath/ricemath-units-glue/blob/main/go/CHANGELOG.md).
- Rust batch functions and the generated table exports have no Go port.
- Go tests replay `tests/fixtures/exact.tsv`, `values.tsv` and `values_f32.tsv`. Route O checks `abs(y - o) <= k * (eps * scale + tiny)`. Route X checks `abs(y - x) <= bound + abs(x - o)`. Exact results compare as text, and error rows check the specified error.
- A product that feeds a sum is written `T(x*y) + z`. The explicit conversion forces rounding, so no architecture fuses the operations into an FMA.
- The generated pi-power bits are kept and not recomputed with `math.Pow`.
- Check the package from the repository root with `nice -n 10 tools/gate.sh`. The gate builds and vets the module, runs the tests with the race detector when a C compiler exists, and cross builds for `linux/arm64`, `darwin/arm64`, `windows/amd64`, `js/wasm` and `linux/s390x`.
- `readme_functions_test.go` replays each function example of this page through the package and compares the printed result with the block on the page. `docs_test.go` compares the Quick start with `example_test.go`.
- The details of the binding are in [docs/go.md](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/go.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
