# Methods: uncertain

## Measured::new

**Definition.** A value with its standard deviation. `std_dev` must be finite (`InvalidInput`) and not negative; the stored standard deviation is its absolute value.

## Measured::value

**Definition.** The accessors `value`, `std_dev` and the constructor `exact(value)` (standard deviation 0) return or set the two stored floats and do no calculation.

## Converter::apply_u

Equation: `y = (x - zero) * ratio`, `sd(y) = |ratio| sd(x)`.

Steps in the code: `Converter::apply` for the value; the product `sd(x) * |ratio|`; a standard deviation that is not finite gives `InvalidInput`.

Source: the linear propagation rule is in JCGM 100:2008; the text was not read. Listed as a gap.

## convert_u

Builds `converter(from, to)` and calls `Converter::apply_u`. The value must be finite. Same method as `Converter::apply_u`.

## convert_text_u

Parses both unit texts with `parse_unit` and calls `convert_u`. Same method as `convert_u`.
