package unitsglue_test

import (
	"errors"
	"fmt"

	unitsglue "github.com/ricemath/ricemath-units-glue-rust/go"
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
	metres, err := unitsglue.FindUnit("m")
	if err != nil {
		panic(err)
	}
	feet, err := unitsglue.FindUnit("ft")
	if err != nil {
		panic(err)
	}
	value, err := unitsglue.Convert(0.0, &metres, &feet)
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
	metres, err := unitsglue.FindUnit("m")
	if err != nil {
		panic(err)
	}
	feet, err := unitsglue.FindUnit("ft")
	if err != nil {
		panic(err)
	}
	_, err = unitsglue.Convert(1.7e308, &metres, &feet)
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
