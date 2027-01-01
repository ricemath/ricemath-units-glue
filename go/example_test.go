package unitsglue_test

import (
	"errors"
	"fmt"
	"math/big"

	unitsglue "ricemath.com/units-glue"
)

func ExampleProduct() {
	// docs:start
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
	// docs:end

	// Output:
	// SI pressure factor: 6894.757293
}

func ExampleConvert() {
	meters, err := unitsglue.FindUnit("m")
	if err != nil {
		panic(err)
	}
	feet, err := unitsglue.FindUnit("ft")
	if err != nil {
		panic(err)
	}
	value, err := unitsglue.Convert(0.0, &meters, &feet)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Feet: %.10g\n", value)
	// Output:
	// Feet: 0
}

func ExampleParseUnit() {
	force, err := unitsglue.ParseUnit("kg*m/s^2")
	if err != nil {
		panic(err)
	}
	fmt.Printf("SI exponents: %v; factor: %.10g\n", force.Dimension().Exponents, force.Value())
	// Output:
	// SI exponents: [1 1 -2 0 0 0 0]; factor: 1
}

func Example_errors() {
	// docs:start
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
	// docs:end

	// Output:
	// NoValue: true
	// Reason: the result is not a finite normal value of the type
}

func ExampleQuotient() {
	m, err := unitsglue.FindUnit("m")
	if err != nil {
		panic(err)
	}
	u, err := unitsglue.Quotient(&m, &m)
	if err != nil {
		panic(err)
	}
	fmt.Println(u.Value())
	// Output: 1
}

func ExamplePower() {
	m, err := unitsglue.FindUnit("m")
	if err != nil {
		panic(err)
	}
	u, err := unitsglue.Power(&m, 2)
	if err != nil {
		panic(err)
	}
	fmt.Println(u.Dimension().Exponents)
	// Output: [0 2 0 0 0 0 0]
}

func ExampleRoot() {
	a, err := unitsglue.ParseUnit("m^2")
	if err != nil {
		panic(err)
	}
	u, err := unitsglue.Root(&a, 2)
	if err != nil {
		panic(err)
	}
	fmt.Println(u.Dimension().Exponents)
	// Output: [0 1 0 0 0 0 0]
}

func ExampleFactorValue() {
	m, err := unitsglue.FindUnit("m")
	if err != nil {
		panic(err)
	}
	v, err := unitsglue.FactorValue[float32](&m)
	if err != nil {
		panic(err)
	}
	fmt.Println(v)
	// Output: 1
}

func ExampleNewConversion() {
	m, err := unitsglue.FindUnit("m")
	if err != nil {
		panic(err)
	}
	c, err := unitsglue.NewConversion(&m, &m)
	if err != nil {
		panic(err)
	}
	fmt.Println(c.Pi(), c.Zero().IsZero())
	// Output: 0 true
}

func ExampleConvertExact() {
	m, err := unitsglue.FindUnit("m")
	if err != nil {
		panic(err)
	}
	r, err := unitsglue.RationalFromInt(big.NewInt(3))
	if err != nil {
		panic(err)
	}
	v, err := unitsglue.ConvertExact(r, &m, &m)
	if err != nil {
		panic(err)
	}
	fmt.Println(v.Numer(), v.Denom())
	// Output: 3 1
}

func ExampleFindPrefix() {
	p, err := unitsglue.FindPrefix("k")
	if err != nil {
		panic(err)
	}
	fmt.Println(p.Symbol, p.Exponent)
	// Output: k 3
}

func ExampleFormatBase() {
	m, err := unitsglue.FindUnit("m")
	if err != nil {
		panic(err)
	}
	text, err := unitsglue.FormatBase(m.Dimension(), make([]byte, 32))
	if err != nil {
		panic(err)
	}
	fmt.Println(text)
	// Output: m
}

func ExampleSymbolOf() {
	m, err := unitsglue.FindUnit("m")
	if err != nil {
		panic(err)
	}
	text, err := unitsglue.SymbolOf(&m)
	if err != nil {
		panic(err)
	}
	fmt.Println(text)
	// Output: m
}

func ExampleConvertText() {
	v, err := unitsglue.ConvertText(float32(32), "degF", "degC")
	if err != nil {
		panic(err)
	}
	fmt.Println(v)
	// Output: 0
}

func ExampleArguments() {
	rows, err := unitsglue.Arguments("ricemath-psychro", "calc_from_rel_hum", "si")
	if err != nil {
		panic(err)
	}
	fmt.Println(len(rows) > 0)
	// Output: true
}

func ExampleFindArgument() {
	a, err := unitsglue.FindArgument("ricemath-psychro", "calc_from_rel_hum", "si", "pressure")
	if err != nil {
		panic(err)
	}
	fmt.Println(a.Stated)
	// Output: Pa
}

func ExampleCheckArgument() {
	a, err := unitsglue.FindArgument("ricemath-psychro", "calc_from_rel_hum", "si", "pressure")
	if err != nil {
		panic(err)
	}
	c, err := unitsglue.CheckArgument(a, &a.Unit)
	if err != nil {
		panic(err)
	}
	fmt.Println(c.Pi(), c.Zero().IsZero())
	// Output: 0 true
}
