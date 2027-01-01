# ricemath-units-glue

**Languages:** [Rust](https://github.com/ricemath/ricemath-units-glue/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-units-glue/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-units-glue/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-units-glue/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-units-glue/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-units-glue/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-units-glue/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-units-glue/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-units-glue/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-units-glue/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-units-glue/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-units-glue/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-units-glue/blob/main/cobol/README.md)

## In plain words

This library changes a number from one [unit of measurement](https://en.wikipedia.org/wiki/Unit_of_measurement) to another, for example from feet to metres. It also refuses a conversion that makes no sense, for example feet into kilograms.

For R, see the [R page](https://github.com/ricemath/ricemath-units-glue/blob/main/r/README.md): it now has `convert_exact`, `arguments`, `find_argument` and `check_argument`, each with its units, errors and an example with its real output. The C library rejects degC and degF as unit objects, so use `convert_text` for them in R.

<<<<<<< HEAD
Bulk call: one call for a whole column, in Rust, C, Python, R (`call_batch`), MATLAB (`ricemath_unitsglue_call_batch`) Fortran (`rm_bulk_convert`, `rm_bulk_convert_u`, `rm_bulk_factor_value`), Go (`CallBatch`), Java (`callBatch`) C# (`CallBatch`) and JavaScript (wasm) (`bulk.convert`, `bulk.convertU`, `bulk.factorValue`); see [the bulk guide](../guide/bulk-data.md). Statistics in the same call: R (`call_batch` with `summary`, `limits`, `histogram`), MATLAB (`ricemath_unitsglue_call_batch` with `'Summary'`), Fortran (`stats` of `rm_bulk_convert`), Go (`CallBatchStats`), Java (`callBatchStats`), C# (`CallBatch` with `statistics`) and JavaScript (wasm) (`bulk.convert` with `{ statistics: true }`). Ada, Perl and COBOL list the statistics names as missing. Excel exposes `UNITSGLUE.BULK_FIND` and `UNITSGLUE.BULK_SHAPE` for bulk metadata; bulk result records and opaque summaries are excluded from its cell API (see [language coverage](../language-coverage.md)).
=======
Bulk call: one call for a whole column, in Rust, C, Python, R (`call_batch`), MATLAB (`ricemath_unitsglue_call_batch`) Fortran (`rm_bulk_convert`, `rm_bulk_convert_u`, `rm_bulk_factor_value`), Go (`CallBatch`), Java (`callBatch`) C# (`CallBatch`) Perl (`call_batch`) and JavaScript (wasm) (`bulk.convert`, `bulk.convertU`, `bulk.factorValue`); see [the bulk guide](../guide/bulk-data.md). Statistics in the same call: R (`call_batch` with `summary`, `limits`, `histogram`), MATLAB (`ricemath_unitsglue_call_batch` with `'Summary'`), Fortran (`stats` of `rm_bulk_convert`), Go (`CallBatchStats`), Java (`callBatchStats`), C# (`CallBatch` with `statistics`) Perl (`call_batch_stats`) and JavaScript (wasm) (`bulk.convert` with `{ statistics: true }`). Ada offers `Bulk.Call_Batch`, `Bulk.Call_Batch_Stats`, the `Summary_*` accessors and `Stats_Merge`; `Whole_Task.Convert_Table` handles mixed unit texts. COBOL and Excel list the statistics names as missing.
>>>>>>> b50abab9d6a4a757f39c7450914ca126128c9dc9

**What you can do with it:**

- Convert one value between two units: [convert](#convert). Convert many values in a row: [convert_slice](#convert_slice) or [converter](#converter).
- Convert text that a person typed, for example `"psi"` to `"Pa"`: [convert_text](#convert_text), [parse_unit](#parse_unit).
- Build a new unit from known units, for example force times length gives energy: [product](#product), [quotient](#quotient), [power](#power), [root](#root).
- Look up a unit or an SI prefix by its symbol: [find_unit](#find_unit), [find_prefix](#find_prefix).
- Show what a unit is made of, in SI base units: [format_base](#format_base), [symbol_of](#symbol_of).
- See the exact rule between two units, with no rounding: [conversion](#conversion), [convert_exact](#convert_exact).
- Check that your value has the unit that a function of another ricemath library expects: [arguments](#arguments), [find_argument](#find_argument), [check_argument](#check_argument).

**Who uses it:**

- Mechanical and structural engineers, who read loads in pounds-force and pressures in psi and need pascals.
- Heating and cooling (HVAC) engineers, who write a unit such as `BTU_IT/(h*ft^2*delta_degF)` and need it in SI units.
- Programmers of calculators and engineering tools, who must not mix units by mistake.
- Data analysts, who change a whole column of measurements from one unit to another.

**Main topics:**

- [Unit of measurement](https://en.wikipedia.org/wiki/Unit_of_measurement): a fixed amount that you use to measure. The table of the library has 58 unit symbols.
- [International System of Units](https://en.wikipedia.org/wiki/International_System_of_Units) (SI): the metric system. Every unit in the library relates to the SI units.
- [Dimensional analysis](https://en.wikipedia.org/wiki/Dimensional_analysis): the check that both sides of a formula have the same kind of unit. The library uses it to refuse bad conversions and to build new units.
- [Conversion of units](https://en.wikipedia.org/wiki/Conversion_of_units): the rule that turns a value in one unit into a value in another unit.
- [Metric prefix](https://en.wikipedia.org/wiki/Metric_prefix): the letter before a unit symbol, such as `k` in `km`. The library holds 24 SI prefixes.
- [Rational number](https://en.wikipedia.org/wiki/Rational_number): the library keeps each factor as an exact fraction, so a unit has no rounding error. Only the final number is rounded.
- [Fahrenheit](https://en.wikipedia.org/wiki/Fahrenheit) and [Celsius](https://en.wikipedia.org/wiki/Celsius): temperature scales that do not start at zero kelvin. They need a zero point as well as a factor.

**Example:** you have a pressure of 30 psi (<abbr title="pound-force per square inch: the pressure of a force of one pound on one square inch">psi</abbr>). The call `convert(30.0_f64, &psi, &pascal)` gives `206842.7` (this is the example in the README, and a test checks it). The library will not turn 30 psi into metres: it returns a `DimensionMismatch` error.

## Words to know

- **[Unit](https://en.wikipedia.org/wiki/Unit_of_measurement)**: a fixed amount that you use to measure, for example the [metre](https://en.wikipedia.org/wiki/Metre), the [foot](https://en.wikipedia.org/wiki/Foot_(unit)) or the [pascal](https://en.wikipedia.org/wiki/Pascal_(unit)).
- **Unit symbol**: the short text for a unit, for example `m`, `ft` or `Pa`.
- **Unit text**: a symbol or a formula of symbols, for example `kg*m/s^2`. The library reads it with a [parser](https://en.wikipedia.org/wiki/Parsing).
- **[Dimension](https://en.wikipedia.org/wiki/Dimensional_analysis)**: the kind of thing that a unit measures, for example length, mass or time. Feet and metres have the same dimension. The library stores a dimension as seven whole-number exponents, one for each SI base unit.
- **[SI](https://en.wikipedia.org/wiki/International_System_of_Units)**: the international system of units. Its [base units](https://en.wikipedia.org/wiki/SI_base_unit) are the metre, kilogram, second, ampere, kelvin, mole and candela.
- **[Prefix](https://en.wikipedia.org/wiki/Metric_prefix)**: a letter that goes before a symbol and multiplies it by a power of ten. `k` means 1000, so `km` is a kilometre.
- **[Conversion factor](https://en.wikipedia.org/wiki/Conversion_of_units)**: the number that you multiply by to change one unit to another.
- **Zero point**: the value in one unit that is zero in another unit. Temperature scales have one: 32 degrees Fahrenheit is 0 degrees Celsius.
- **Affine unit**: a unit with a zero point that differs from the other units. Degree Celsius (`degC`) and degree Fahrenheit (`degF`) are affine units. A conversion with an <abbr title="affine: the new value is the old value times a factor, plus a shift">affine</abbr> unit needs a shift as well as a factor.
- **Exact value**: a number kept as a fraction, so it has no rounding error.
- **[Rational number](https://en.wikipedia.org/wiki/Rational_number)**: a fraction of two whole numbers, for example 5/9. The library holds a rational number in two 128-bit whole numbers (`i128`).
- **Power of pi**: the degree of angle (`deg`) is pi/180 of a radian. The library keeps the pi as a whole-number power next to the exact fraction, because pi is not a fraction. A unit may carry a power of pi from -4 to 4.
- **[Floating-point number](https://en.wikipedia.org/wiki/Floating-point_arithmetic)**: the usual computer number with a decimal part. The library works with the types `f32` and `f64`, and it rounds a result once.
- **Slice**: a list of numbers in a row that you convert together. In some languages it is an [array](https://en.wikipedia.org/wiki/Array_(data_structure)).
- **Converter**: an object that holds the factor and the zero point of one conversion, so that you can use it again and again.
- **Spec**: the written rules of a function in another ricemath library, with the unit of each argument.
- **Argument**: an input value of a function.

## How the parts fit together

![The usual order of calls: text goes to a unit, the algebra builds units, and the conversion functions change values](../images/call-map.svg)

- **Get a unit.** Call [find_unit](#find_unit) for one symbol (`km`). Call [parse_unit](#parse_unit) for a formula (`kg*m/s^2`). [find_prefix](#find_prefix) gives the power of ten of a prefix.
- **Build a unit.** [product](#product) and [quotient](#quotient) join two units. [power](#power) and [root](#root) raise a unit to a whole power and go back. The usual alternative: write the formula as text and call [parse_unit](#parse_unit).
- **Convert values.** [convert](#convert) changes one number. [converter](#converter) prepares the rule once, and [convert_slice](#convert_slice) changes a whole list. [convert_text](#convert_text) does both steps for unit text. Use [convert_exact](#convert_exact) when you need a fraction, not a rounded number.
- **Inspect.** [conversion](#conversion) shows the exact rule between two units. [factor_value](#factor_value) shows the scale of one unit. [format_base](#format_base) and [symbol_of](#symbol_of) turn a unit back into text.
- **Check other libraries.** [arguments](#arguments) and [find_argument](#find_argument) list what a function of another ricemath library expects. [check_argument](#check_argument) gives the rule to change your unit to that one.

![A dimension is a list of seven exponents, one for each SI base unit](../images/dimension-exponents.svg)

Two units can convert into each other only when their seven exponents match. Force (kg\*m\*s^-2) and pressure (kg\*m^-1\*s^-2) differ in the exponent of the metre, so the library refuses to convert one into the other.

![A temperature conversion subtracts the zero point and then multiplies by the ratio](../images/temperature-zero-point.svg)

A temperature in degrees Fahrenheit needs a zero point (32) and a ratio (5/9) to become degrees Celsius. The functions [conversion](#conversion), [convert](#convert) and [converter](#converter) all do this.

Each function `name` takes `f64`. The form `name_f32` takes `f32` and rounds the result one time. The form `name_u` takes measured numbers, each with its standard deviation. The form `name_ratio` takes integers and exact ratios.

The `name_ratio` result is exact when the exact result is a number that `f64` holds. Otherwise it is rounded one time. A 64-bit integer that `f64` cannot hold, such as 9007199254740993, is an error, not a rounded number. The file `docs/number-forms.tsv` has the list of all forms.

Examples, with `from` = `parse_unit("degF")` and `to` = `parse_unit("degC")`:

- `f64`: `convert(32.0, &from, &to)` gives `Ok(0.0)`.
- `f32`: `convert(32.0_f32, &from, &to)` gives `Ok(0.0)`.
- `ratio`: `convert_ratio(32, &from, &to)` gives `Ok(0.0)`.

## Combine units

### `product`
**In plain words:** Tells you the unit that you get when you multiply two units. Use it to build a new unit, for example force times length gives energy.
- **Inputs:** `a` and `b`: two units that are not affine (not `degC` and not `degF`). Use a temperature difference unit when you need a temperature.
- **Result:** The new unit.
- **It fails when:** `a` or `b` is an affine unit, a dimension exponent does not fit a 32-bit whole number, the factor is too large, or the power of pi is outside -4 to 4.
- **Method:** It adds the exponents of the dimensions and multiplies the factors, with exact fractions.
- **More detail:** It adds the exponents of each dimension, as in [dimensional analysis](https://en.wikipedia.org/wiki/Dimensional_analysis). For example, force (kg\*m\*s^-2) times length (m) gives energy (kg\*m^2\*s^-2), the joule. It multiplies the two exact factors as fractions, so the new unit has no rounding error. Degrees of angle carry a power of pi, and the powers add too. The result must keep every exponent inside a 32-bit whole number, the factor inside `i128`, and the power of pi from -4 to 4.
- **How it fits:** Get `a` and `b` from [find_unit](#find_unit) or [parse_unit](#parse_unit). Use [quotient](#quotient) to divide, and [symbol_of](#symbol_of) or [format_base](#format_base) to show the result.
- **Sources:** docs/methods/algebra.md#product.

### `quotient`
**In plain words:** Tells you the unit that you get when you divide one unit by another. Use it for rates, for example metres divided by seconds gives a speed.
- **Inputs:** `a` and `b`: two units that are not affine (not `degC` and not `degF`).
- **Result:** The new unit.
- **It fails when:** `a` or `b` is an affine unit, a dimension exponent does not fit a 32-bit whole number, the factor is too large, or the power of pi is outside -4 to 4.
- **Method:** It subtracts the exponents of the dimensions and divides the factors, with exact fractions.
- **More detail:** It subtracts the exponents of the second unit from those of the first. Metres divided by seconds gives metres per second, a speed. It divides the exact factors as fractions. The same limits as for [product](#product) apply: 32-bit exponents, a factor inside `i128`, and a power of pi from -4 to 4. A power of -1 with [power](#power) gives the reciprocal of one unit.
- **How it fits:** Get the units from [find_unit](#find_unit) or [parse_unit](#parse_unit). Use [product](#product) to multiply. The text `m/s` given to [parse_unit](#parse_unit) gives the same unit.
- **Sources:** docs/methods/algebra.md#quotient.

### `power`
**In plain words:** Tells you the unit that you get when you multiply a unit by itself several times. Use it for area (length squared) or volume (length cubed).
- **Inputs:** `u`: a unit that is not affine. `k`: a whole number, positive, zero or negative. The result must stay inside the limits of the exponents.
- **Result:** The new unit.
- **It fails when:** `u` is an affine unit, the exponent of a dimension does not fit a 32-bit whole number, the factor is too large, or the power of pi is outside -4 to 4.
- **Method:** It multiplies the exponents of the dimension by `k` and raises the factor to the power `k`, with exact fractions.
- **More detail:** The new unit has the dimension exponents of `u` times `k`, and its factor is the factor of `u` to the power `k`. A foot squared is the area unit with the factor (0.3048)^2 as an exact fraction. A negative `k` gives a reciprocal unit, and `k` = 0 gives the unit with no dimension (`Unit::ONE`). A temperature unit like `degC` is refused even for `k` = 0. The limits are the same as for [product](#product).
- **How it fits:** Use [root](#root) to go back from a power to the base unit. Use [product](#product) when the factors differ. The text `ft^2` given to [parse_unit](#parse_unit) gives the same unit.
- **Sources:** docs/methods/algebra.md#power.

### `root`
**In plain words:** Tells you the unit whose power is the unit that you give. Use it to go back from an area unit to a length unit.
- **Inputs:** `u`: a unit that is not affine. `n`: a whole number of 1 or more.
- **Result:** The new unit.
- **It fails when:** `u` is an affine unit, `n` is less than 1, or the root is not exact: an exponent or the power of pi is not a multiple of `n`, or the factor has no exact root.
- **Method:** It divides the exponents by `n` and takes the exact root of the factor.
- **More detail:** The root is the opposite of [power](#power). The `n`-th root of the unit `u` has every dimension exponent divided by `n`, so each exponent must be a multiple of `n`. The numerator and the denominator of the factor must each be an exact `n`-th power of a whole number. The cube root of the litre (volume, factor 1/1000) works: it is a length with the factor 1/10 of a metre. The cube root of `gal` does not, because its factor is not a perfect cube. Then the call fails and does not round.
- **How it fits:** Call it after [power](#power) to undo it. Use [quotient](#quotient) when you divide two different units.
- **Sources:** docs/methods/algebra.md#root.

## Find and read units

### `find_unit`
**In plain words:** Finds the unit for one symbol, for example `km` or `psi`. Use it when you have a name from the user and you need the unit.
- **Inputs:** `symbol`: text of one unit symbol, with an SI prefix or without. Capital letters count.
- **Result:** The unit.
- **It fails when:** the symbol is empty or unknown, a prefix stands before a unit that takes no prefix (for example `kft`), or the factor of the prefixed unit is too large.
- **Method:** It looks for the whole symbol in the unit table first, and then tries each prefix before a table symbol.
- **More detail:** A symbol such as `km` has two parts: the prefix `k` (a thousand) and the table unit `m`. The library looks for the whole symbol in its table first. This is why `min` is the minute and not milli-inch. Only then does it try the [SI prefixes](https://en.wikipedia.org/wiki/Metric_prefix), the two-letter `da` first. Upper and lower case differ: `Pa` is the pascal. A prefix multiplies the exact factor by a power of ten. The kilogram is a table unit of its own, so the prefixes go on `g` (`mg`, `Mg`).
- **How it fits:** Use the result as input to [product](#product), [convert](#convert) and the other functions. For a formula, call [parse_unit](#parse_unit), which calls this function for each symbol. [find_prefix](#find_prefix) looks up the prefix alone.
- **Sources:** docs/methods/lookup.md#find_unit; bipm2019 (not read), thompson2008 (not read); listed as a gap.

### `find_prefix`
**In plain words:** Finds an SI prefix by its symbol, for example `k` or `m`. Use it when you need the power of ten and the name of the prefix.
- **Inputs:** `symbol`: the prefix symbol as text. It must match the whole symbol.
- **Result:** The prefix, with its symbol, name and power of ten.
- **It fails when:** the symbol is not in the prefix table, or it is empty.
- **Method:** It looks for the exact symbol in the prefix table.
- **More detail:** An [SI prefix](https://en.wikipedia.org/wiki/Metric_prefix) is a letter that multiplies a unit by a power of ten. The `Prefix` that you get holds the symbol, the name and the exponent of ten. For example, `k` has the exponent 3, so `km` is 10^3 metres. The match is exact and case-sensitive. `da` (deca), `u` and `µ` (both micro) are in the table. The table has 24 prefixes.
- **How it fits:** [find_unit](#find_unit) uses the same table when it reads a symbol such as `km`. Call this function only when you need the prefix itself.
- **Sources:** docs/methods/lookup.md#find_prefix; bipm2019 (not read); listed as a gap.

### `parse_unit`
**In plain words:** Reads a unit written as text, for example `kg*m/s^2` or `lbf/in^2`, and gives you the unit. Use it when a person types the unit.
- **Inputs:** `text`: unit text. It can use `*`, `/`, `^` with a whole-number exponent up to 99, spaces, and up to 8 levels of brackets.
- **Result:** The unit.
- **It fails when:** the text breaks the rules of unit text, a symbol is unknown, a prefix is not allowed, `degC` or `degF` is part of a longer formula, or the exact value is too large.
- **Method:** It reads the text from left to right, finds each symbol with `find_unit`, and combines the units as it goes.
- **More detail:** The text is a small formula. `*` and `/` work from left to right. `^` takes a whole-number exponent, for example `s^-2`. Brackets group, so `W/(m^2*K)` works. A symbol has letters, `_` and `µ`, but no digits, so `m2` is an error. The function is a left-to-right [parser](https://en.wikipedia.org/wiki/Parsing) in the style of [recursive descent](https://en.wikipedia.org/wiki/Recursive_descent_parser). Each `*`, `/` or `^` calls [product](#product), [quotient](#quotient) or [power](#power) at once. Error `Syntax` gives the byte position of the first bad character. `degC` and `degF` work only alone, never inside a formula; use `delta_degC` or `delta_degF` for a difference.
- **How it fits:** It calls [find_unit](#find_unit) for each symbol. Give its result to [convert](#convert). [convert_text](#convert_text) does both steps for two texts.
- **Sources:** docs/methods/parse.md#parse_unit.

## Convert values

### `convert`
**In plain words:** Changes a number from one unit to another unit of the same kind. Use it for a single value, for example feet to metres or Fahrenheit to Celsius.
- **Inputs:** `value`: a finite number (`f32` or `f64`). `from` and `to`: units with the same dimension.
- **Result:** The value in the unit `to`.
- **It fails when:** `value` is not a finite number, the dimensions of `from` and `to` differ, or the factor or the result is too large or too small for the number type.
- **Method:** It subtracts the zero point and multiplies by the conversion factor, which the library first computes exactly.
- **More detail:** The result is the value in the new unit. The formula is `(value - zero) * ratio`. The zero point is 0 for units like feet and metres, and 32 for `degF` to `degC`. The library finds the exact ratio and zero point as fractions with [conversion](#conversion), rounds each one time to `f32` or `f64`, and then does two [floating-point](https://en.wikipedia.org/wiki/Floating-point_arithmetic) steps. This form gives exactly 0 at the zero point: 32 `degF` is 0 `degC`. A result that is not finite is an error. The name of the rule is [conversion of units](https://en.wikipedia.org/wiki/Conversion_of_units).
- **How it fits:** Get `from` and `to` with [find_unit](#find_unit) or [parse_unit](#parse_unit). For many values with the same two units, use [converter](#converter) or [convert_slice](#convert_slice). For unit text, call [convert_text](#convert_text). For an exact fraction, call [convert_exact](#convert_exact).
- **Sources:** docs/methods/convert.md#convert; thompson2008 (read directly).

### `convert_exact`
**In plain words:** Changes a number from one unit to another with no rounding error. Use it when you need the exact fraction as the answer.
- **Inputs:** `value`: a rational number. `from` and `to`: units with the same dimension, with no difference in the power of pi.
- **Result:** The value in the unit `to`, as an exact fraction.
- **It fails when:** the dimensions differ, a step needs a number that is too large, or the conversion includes pi (for example from degrees to radians), which is not a fraction.
- **Method:** It subtracts the zero point and multiplies by the exact conversion factor.
- **More detail:** A [rational number](https://en.wikipedia.org/wiki/Rational_number) is a fraction of two whole numbers, so the answer has no rounding. For example, 1 atm is exactly 760 torr. The formula is `(value - zero) * ratio`, with every step checked so that no number leaves the `i128` range. A unit with a power of pi, such as the degree of angle, is refused, because the result with pi is not a fraction. This holds even when the value is zero.
- **How it fits:** Use [convert](#convert) when you want a `f32` or `f64` number. Use [conversion](#conversion) to see the ratio and the zero point alone.
- **Sources:** docs/methods/convert.md#convert_exact; thompson2008 (read directly).

### `convert_text`
**In plain words:** Changes a number from one unit text to another. Use it when both units come as text from a person, for example `"m"` and `"km"`.
- **Inputs:** `value`: a finite number. `from` and `to`: unit text as for `parse_unit`.
- **Result:** The value in the unit `to`.
- **It fails when:** `value` is not finite, either text is not a valid unit, or the conversion fails as for `convert`.
- **Method:** It reads both texts with `parse_unit` and then calls `convert`.
- **More detail:** It is a short way to write two calls. It reads each text with [parse_unit](#parse_unit), then it calls [convert](#convert). The checks run in this order: first the value, then the `from` text, then the `to` text, and then the conversion. A syntax error reports its position in the text that has the error. For example, `convert_text(1000.0, "m", "km")` gives 1.0, with a rounding difference below 1e-12.
- **How it fits:** Use it for input from a person. Use [convert](#convert) when you already hold the units, and [converter](#converter) for many values.
- **Sources:** same method as `convert`.

### `converter`
**In plain words:** Prepares one conversion that you use many times. Use it when you convert a large amount of numbers between the same two units.
- **Inputs:** `from` and `to`: units with the same dimension.
- **Result:** A converter. It keeps the factor and the zero point.
- **It fails when:** the dimensions differ, or the factor or the zero point is too large or too small for the number type.
- **Method:** It computes the exact conversion once and rounds the factor and the zero point once.
- **More detail:** The conversion of a value is `(value - zero) * ratio`. This function finds the ratio and the zero point one time with [conversion](#conversion), and rounds each to the number type `T` one time. You then call `apply` for each number. A converter gives the same bits as [convert](#convert). A ratio with a power of pi gets that power rounded too, and the product must be a finite, normal number. The `Converter` is a small value: two numbers.
- **How it fits:** Use it for loops where [convert](#convert) would repeat the same work. [convert_slice](#convert_slice) does the loop for you on a list. Read the stored numbers with [ratio](#ratio-method-of-the-converter) and [zero](#zero-method-of-the-converter).
- **Sources:** docs/methods/batch.md#converter; thompson2008 (read directly).

### `ratio` (method of the converter)
**In plain words:** Gives you the factor of a prepared converter. Use it when you want to show or check the factor.
- **Inputs:** None. You call it on a converter.
- **Result:** The factor as a number.
- **It fails when:** it never fails.
- **Method:** It returns the factor that `converter` stored.
- **More detail:** The factor is the number that you multiply by after you remove the zero point. For `ft` to `m` it is 0.3048. It is already rounded to the number type, and a power of pi, if any, is part of it. A `Converter` made for the same unit on both sides has the ratio 1.
- **How it fits:** Get the converter from [converter](#converter). The pair [ratio](#ratio-method-of-the-converter) and [zero](#zero-method-of-the-converter) is all that [apply](#apply-method-of-the-converter) uses.

### `zero` (method of the converter)
**In plain words:** Gives you the zero point of a prepared converter. Use it when you want to show or check the zero point.
- **Inputs:** None. You call it on a converter.
- **Result:** The zero point as a number. It is 0 for units that have no offset.
- **It fails when:** it never fails.
- **Method:** It returns the zero point that `converter` stored.
- **More detail:** The zero point is the value in the unit `from` that is 0 in the unit `to`. For `degF` to `degC` it is 32. Applying this number gives exactly 0. For most pairs of units it is 0, because most units start at the same place.
- **How it fits:** Get the converter from [converter](#converter). Read the factor with [ratio](#ratio-method-of-the-converter). [apply](#apply-method-of-the-converter) subtracts this number first.

### `apply` (method of the converter)
**In plain words:** Converts one number with a prepared converter. Use it in a loop, after you call `converter` once.
- **Inputs:** `value`: a finite number.
- **Result:** The converted number, with the same bits as `convert`.
- **It fails when:** `value` is not finite, or the result is not finite.
- **Method:** It subtracts the zero point and multiplies by the factor.
- **More detail:** The formula is `(value - zero) * ratio`, in that order, with two [floating-point](https://en.wikipedia.org/wiki/Floating-point_arithmetic) steps. The order makes the result exactly 0 at the zero point. The function checks the input before it works, and the result after. A function that works on a converter you built does no search in the unit table, so it is cheap to call in a loop.
- **How it fits:** Call [converter](#converter) one time, then call this function for each value. [convert_slice](#convert_slice) loops over a whole list for you.
- **Sources:** docs/methods/batch.md#converterapply.

### `convert_slice`
**In plain words:** Converts a whole list of numbers in place. Use it for a column of data. Either all numbers change or none changes.
- **Inputs:** `values`: a list of finite numbers (it can be empty). `from` and `to`: units with the same dimension.
- **Result:** Nothing. The numbers in the list have the new unit.
- **It fails when:** one number is not finite, the dimensions differ, the factor is too large or too small, or one result is not finite. In each case no number changes.
- **Method:** It checks all numbers and all results first, and then writes the results.
- **More detail:** The function works in three passes. First it checks that every input is finite. Then it builds the converter and checks every result, without a write. Only then does it write the new values. This is why a list never ends half converted. An empty list still checks that the two units match. The function allocates no memory.
- **How it fits:** It uses [converter](#converter) inside. For one value, use [convert](#convert). The list type is a mutable slice of `f32` or `f64`.
- **Sources:** same method as `converter`.

## Values with a standard deviation

### `convert_u`
**In plain words:** `convert_u` and `convert_text_u` change a value together with its standard deviation (the usual size of its error) to another unit. The plain `convert` does not change. The value is the same number as the plain call gives. The standard deviation has the unit of its number. It is multiplied by the size of the factor. The offset of a temperature unit is never added to it, because a standard deviation is a difference: 68 degF with 1.8 gives 20 degC with 1. A standard deviation of 0 means an exact value.
- **Sources:** same method as `Converter::apply_u`; listed as a gap.

- **Inputs:** a `Measured` value made with `Measured::new(value, std_dev)` or `Measured::exact(value)`, and two units or two unit texts.
- **Result:** a `Measured` value in the unit `to`. Read it with `value()` and `std_dev()`. `Converter::apply_u` does the same for a prepared converter.
- **It fails when:** `std_dev` is negative, infinite or NaN, the new `std_dev` is too large to hold, or the conversion fails as for `convert`. The error names `std_dev`.
- **How it fits:** Use it where you hold a value with an error. Use [convert](#convert) for a plain number.

## Whole tasks

### `convert_table`
**In plain words:** Changes a table of values, each with its own unit text, to one target unit in one call.
- **Inputs:** `values`: numbers (`f32` or `f64`). `from_units`: one unit text for each value. `to_unit`: the target unit text. `out` and `errors`: lists with the length of `values`.
- **Result:** A summary: `converted`, `failed`, `first_failed` and `dimension` (the dimension of the target unit). `out` has the converted values; a bad row has NaN and its error is in `errors`.
- **It fails when:** `from_units`, `out` or `errors` has another length than `values`, or `to_unit` is not a valid unit. A bad row (a value that is not finite, a bad unit text, other dimension) does not stop the table.
- **Method:** It parses `to_unit` one time, then calls `parse_unit` and `convert` for each row; a row text equal to the row before uses the parsed unit again.
- **More detail:** This function is in Rust (module `whole_task`, not at the crate root), in C (`rm_unitsglue_convert_table`), in WebAssembly (`convertTable`), in Python (`convert_table`) and in Go (`ConvertTable`). Go returns `TableSummary` with `Converted`, `Failed`, `FirstFailed` (-1 when no row failed) and `Dimension`; it writes per-row errors to a caller-owned slice. Fortran (`rm_convert_table`), MATLAB/Octave (`ricemath_unitsglue_convert_table`) and R (`convert_table`) also expose the double precision table call with row statuses and a summary. C, WebAssembly and Python take plain numbers; a caller with measured inputs uses `convert_text_u`, one call for each value. 12 in, 3 ft and 250 cm to `m` give 0.3048, 0.9144 and 2.5. Temperature units with an offset (`degF`, `degC`) work as in [convert_text](#convert_text).
- **How it fits:** For one value use [convert_text](#convert_text). For values with a standard deviation use [convert_table_u](#convert_table_u).
- **Sources:** docs/methods/whole_task.md#convert_table.

### `convert_table_u`
**In plain words:** The same as `convert_table` for values with a standard deviation. This function is in Rust now (module `whole_task`).
- **Inputs:** `values`: `Measured` numbers; the other arguments as for `convert_table`.
- **Result:** The same summary. A bad row has a `Measured` of value NaN and standard deviation 0. The standard deviation has the scale factor only, never the offset.
- **It fails when:** as for `convert_table`.
- **Method:** It calls `convert_u` for each row.
- **How it fits:** See [convert_table](#convert_table).
- **Sources:** docs/methods/whole_task.md#convert_table_u.

## Inspect units

### `factor_value`
**In plain words:** Gives you the number that you multiply by to change a unit to its SI unit. Use it when you want to show the scale of a unit, for example 0.0254 for the inch.
- **Inputs:** `u`: a unit.
- **Result:** The factor as a number (`f32` or `f64`).
- **It fails when:** the factor or the power of pi is outside the range of the number type, or too small to be a normal number (for `f32`, below about 1.18e-38).
- **Method:** It rounds the exact fraction once to the number type.
- **More detail:** The factor is the number of coherent SI units in one of this unit. The inch has the factor 0.0254 (the doc test checks it). The function rounds the exact fraction one time to `f32` or `f64`. A unit with a power of pi, such as `deg`, also gets its pi value, rounded. The function does not apply a zero point, so it is not a way to convert a temperature.
- **How it fits:** Use [convert](#convert) to change a measured value. Use [conversion](#conversion) for the exact rule between two units. [find_unit](#find_unit) gives the unit to pass here.
- **Sources:** docs/methods/algebra.md#factor_value; listed as a gap.

### `conversion`
**In plain words:** Tells you the exact rule to change one unit to another. Use it when you want to see the factor and the zero point, and not change a value yet.
- **Inputs:** `from` and `to`: units with the same dimension. Affine units are allowed.
- **Result:** The rule: a factor, a zero point and a power of pi.
- **It fails when:** the dimensions differ, a part is too large, or the powers of pi differ and one unit is affine.
- **Method:** It divides the factors of the two units and finds the zero point with exact fractions.
- **More detail:** The result has three parts: a `ratio` (a fraction), a `zero` (a fraction) and a power of pi. The map is `value_to = (value_from - zero) * ratio * pi^pi`. For `degF` to `degC` the ratio is 5/9 and the zero is 32 (the doc test checks both). For `atm` to `torr` the ratio is exactly 760. The library finds the zero point from the offsets of the two units as fractions. A difference of the powers of pi between -8 and 8 is allowed. Two units that differ in pi and include an affine unit are refused, because the zero point would not be a fraction.
- **How it fits:** [convert](#convert), [convert_exact](#convert_exact) and [converter](#converter) all start from this rule. [check_argument](#check_argument) calls it for you. [factor_value](#factor_value) shows the scale of a single unit.
- **Sources:** docs/methods/algebra.md#conversion; thompson2008 (read directly).

### `format_base`
**In plain words:** Writes a dimension as text in SI base units, for example `kg*m^-1*s^-2` for pressure. Use it to show a person what a unit is made of.
- **Inputs:** `d`: a dimension. `buf`: a list of bytes that you own, long enough for the text.
- **Result:** The text, a part of `buf`. A dimension with no exponents gives `1`.
- **It fails when:** `buf` is too short for the text.
- **Method:** It writes the SI base symbols that have an exponent, joined by `*`, with `^` and the exponent when it is not 1.
- **More detail:** The [SI base unit](https://en.wikipedia.org/wiki/SI_base_unit) symbols always come in the same order: `kg`, `m`, `s`, `A`, `K`, `mol`, `cd`. A symbol with the exponent 0 is not written. An exponent of 1 has no `^`. A negative exponent has a minus sign. For pressure the text is `kg*m^-1*s^-2`. The text is written into your buffer without any allocation. [parse_unit](#parse_unit) can read this text back.
- **How it fits:** Use [symbol_of](#symbol_of) when you want the short table symbol and not the base form. The input `d` comes from the `dimension()` method of a unit.
- **Sources:** docs/methods/format.md#format_base.

### `symbol_of`
**In plain words:** Gives you the symbol of a unit from the table. Use it to find the name that you show for a unit that you computed.
- **Inputs:** `u`: a unit.
- **Result:** The symbol, for example `L` for the litre.
- **It fails when:** no unit in the table is equal to `u`.
- **Method:** It returns the first table row that equals the unit in dimension, factor, power of pi and offset.
- **More detail:** It checks the table in order and returns the first unit that is equal in dimension, factor, power of pi and offset. A few units have two symbols, so the first one wins: `L` (not `l`), `BTU_IT` (not `Btu`) and `lb` (not `lbm`). If you built a unit that no table row equals, for example `m^5`, the function fails.
- **How it fits:** Call it on the result of [product](#product), [quotient](#quotient) or [power](#power). It does the reverse of [find_unit](#find_unit). Use [format_base](#format_base) when no table symbol exists.
- **Sources:** docs/methods/format.md#symbol_of; bipm2019 (not read); listed as a gap.

## Check units of other ricemath libraries

### `arguments`
**In plain words:** Lists the arguments of one function of another ricemath library, with the unit that its spec states for each. Use it to know which units that function expects.
- **Inputs:** `krate`: the package name of the library, as text. `function`: the function name. `variant`: the variant, for example `si` or `ip`. Capital letters and spaces count.
- **Result:** The list of arguments of that function and variant.
- **It fails when:** the package, the function or the variant is not in the table. The error names which one.
- **Method:** It looks for the package, the function and the variant in the table, in this order.
- **More detail:** The ricemath libraries state, in each spec, the unit of every argument of each function. This library keeps those stated units in a table. A function can have several variants, for example `si` and `ip`. The table states `pressure` in `psi` and `t_dry_bulb` in `degF` for the `ip` variant of `calc_from_rel_hum` in `ricemath-psychro`. The function returns the rows for one library, one function and one variant, as a view into the table, with no copy. The lookup goes in this order: library, function, variant. The error names the first part that is missing.
- **How it fits:** Use [find_argument](#find_argument) for one name. Pass an item of the result to [check_argument](#check_argument).
- **Sources:** docs/methods/signature.md#arguments.

### `find_argument`
**In plain words:** Finds one argument of a function of another ricemath library by its name. Use it when you need the unit of one input.
- **Inputs:** `krate`, `function`, `variant`: as for `arguments`. `name`: the argument name.
- **Result:** The argument, with its stated unit.
- **It fails when:** the package, the function or the variant is not in the table, or the function has no argument with that name.
- **Method:** It calls `arguments` and takes the first argument with that name.
- **More detail:** It takes the list from [arguments](#arguments) and returns the first argument with the given name. The name must match exactly, with the same capital letters. The `Argument` holds its name, its role and its stated unit.
- **How it fits:** It calls [arguments](#arguments) first, so it has the same errors. Then pass the result to [check_argument](#check_argument).
- **Sources:** docs/methods/signature.md#find_argument.

### `check_argument`
**In plain words:** Tells you if the unit of your value fits an argument, and how to convert it. Use it before you pass a value to a function of another library.
- **Inputs:** `argument`: one argument from `arguments` or `find_argument`. `unit`: the unit of your value.
- **Result:** The exact rule to change your unit to the unit of the argument.
- **It fails when:** the dimensions differ, or a part of the rule is too large.
- **Method:** It calls `conversion` from your unit to the unit of the argument.
- **More detail:** The answer is the [conversion](https://en.wikipedia.org/wiki/Conversion_of_units) rule from your unit to the stated unit of the argument. It is the same exact rule that [conversion](#conversion) gives, so you can apply it to a value yourself or use [convert](#convert). If the dimensions differ, you have the wrong kind of quantity, and the error says so. If your unit is already the stated unit, the ratio is 1 and the zero point is 0.
- **How it fits:** Get the argument from [find_argument](#find_argument) or [arguments](#arguments). Then convert your value with [convert](#convert).
- **Sources:** same method as `conversion`.

## Statistics of a bulk call

These Rust functions run a bulk call and give statistics of the results in the same pass. The statistics describe the results of the formula, not the uncertainty of the inputs. A failed row is counted and left out of the mean, the limits and the histogram. A percentile from a histogram is a range between two bin edges, not one number.

### `call_batch_stats`
**In plain words:** Converts a whole column and gives a summary of the results, for example the mean, the smallest and the largest value with their rows, the rows below and above limits, a histogram and a summary for each group. The result column need not be stored.
- **Inputs:** the same as `call_batch`, and `rows`, `first_row` (the number of the first row of this call in the whole file), optional `outputs` and `row_status`, and one optional `BulkStatistics` for each result column.
- **Result:** nothing, or a `StatsCallError`. The statistics are filled.
- **It fails when:** the call is wrong (as `call_batch`), a group number is too large, or the list of group numbers is too short. Nothing is written then.
- **Method:** each row is calculated as in `call_batch`; each good result is added to the statistics by the update of Welford; a failed row is only counted.
- **More detail:** call it for each chunk of a large file with the right `first_row`, and the same statistics objects continue over the chunks. It does not allocate; an absent result column is not stored.
- **How it fits:** `call_batch_stats_f32` is the `f32` form. `merge_statistics` joins the statistics of separate threads. In Python, `call_array` and `call_batch` give the same statistics with keywords (`summary`, `limits`, `histogram`, `groups`, `values`, `first_row`, `stats`) and a `merge` method; Sources: see the Sources line of `call_batch_stats`.

### `call_batch_stats_f32`
**In plain words:** The same as `call_batch_stats` for `f32` columns.
- **Inputs:** the same as `call_batch_stats`, with `f32` columns.
- **Result:** nothing, or a `StatsCallError`.
- **It fails when:** the same as `call_batch_stats`.
- **Method:** each result is widened to `f64` (exact) and then recorded.
- **More detail:** the statistics describe the results, not the uncertainty of the inputs.
- **How it fits:** see [call_batch_stats](#call_batch_stats).

### `merge_statistics`
**In plain words:** Joins the statistics of two parts, for example of two threads.
- **Inputs:** `into` and `other`: statistics with the same parts (limits, histogram edges, number of groups).
- **Result:** nothing, or a `BulkError`.
- **It fails when:** the parts do not fit. Some parts may be merged already then.
- **Method:** the pairwise merge of two means and sums of squares; the other parts add their counts.
- **More detail:** after a merge the last bits of the mean and the variance can differ from one pass in order; the counts and the extreme rows stay equal.
- **How it fits:** use it after `call_batch_stats` on each thread.

## Statistics in a C call

These C functions give the statistics of the Rust `call_batch_stats` to a C user, in the same pass. The statistics describe the results of the formula, not the uncertainty of the inputs. A failed row is counted and left out of the mean, the limits and the histogram. A percentile from a histogram is a range between two bin edges, not one number. The structure `RmUnitsglueStats` has its own size as the first field, so that it can grow later. A part that is NULL or zero is not wanted.

### `rm_unitsglue_call_batch_stats`
**In plain words:** Converts a whole column in C and gives the summary, the rows below and above limits, a histogram and a summary for each group in the same pass. The result column can be NULL when only the statistics are wanted.
- **Inputs:** as `rm_unitsglue_call_batch`, and `first_row` (the number of the first row of this call in the whole file), and `stats`: NULL, or one pointer to an `RmUnitsglueStats` for each result column (a NULL entry means none for that column).
- **Result:** 0, or a negative code: -1 to -5 as `rm_unitsglue_call_batch`, -6 for a size field that is not valid, -7 for a statistics part that is wrong (group number too large, too few group numbers, bad histogram, more than 16 limits or 512 bins).
- **It fails when:** the call is wrong, the size field is smaller than the struct of version 1, larger than 4096 or not a multiple of 8, or a part is wrong. Nothing is written outside the size that the caller gave, and nothing is recorded.
- **Method:** the call runs `call_batch_stats` of the Rust library; the histogram bin counts, the limit counts and the summaries continue over chunks.
- **More detail:** with `stats` NULL the status and the result bits are those of `rm_unitsglue_call_batch`, which is unchanged. Make each summary with `rm_unitsglue_summary_init`.
- **How it fits:** read a summary with `rm_unitsglue_summary_count`, `rm_unitsglue_summary_failed`, `rm_unitsglue_summary_mean`, `rm_unitsglue_summary_std_dev`, `rm_unitsglue_summary_min` and `rm_unitsglue_summary_max`; join threads with `rm_unitsglue_stats_merge`.
- **Sources:** same method as `call_batch_stats` of the Rust library (src/bulk.rs); the running mean and variance follow Welford 1962 (doi:10.1080/00401706.1962.10490022, not read) and the merge follows Chan, Golub and LeVeque 1983 (doi:10.1080/00031305.1983.10483115, not read); locator missing

### `rm_unitsglue_stats_merge`
**In plain words:** Joins the statistics of two parts in C, for example of four threads that each had its own first row.
- **Inputs:** `into` and `other`: statistics structures with the same parts (the same limits, histogram edges and bins, number of groups).
- **Result:** 0, -5 for a null pointer, -6 for a size field that is not valid, -7 when the parts do not fit.
- **It fails when:** the parts do not fit or a size field is not valid.
- **Method:** the summaries and the limits are merged by `merge_statistics` of the Rust library; the histogram counts add.
- **More detail:** the counts and the smallest and largest value with their rows agree with one call; the last bits of the mean and the standard deviation can differ.
- **How it fits:** use it after `rm_unitsglue_call_batch_stats` on each thread.
- **Sources:** same method as `merge_statistics` of the Rust library (src/bulk.rs); Chan, Golub and LeVeque 1983 (doi:10.1080/00031305.1983.10483115, not read); locator missing

### `rm_unitsglue_summary_init`
**In plain words:** Makes an empty summary in a block that the caller owns.
- **Inputs:** a pointer to a summary made by `rm_unitsglue_summary_init`.
- **Result:** 0, or -5 for a null pointer.
- **It fails when:** a pointer is null, or there is no value to give.
- **Method:** it reads the state that `rm_unitsglue_call_batch_stats` fills; the statistics describe the results of the formula, not the uncertainty of the inputs.
- **How it fits:** see [rm_unitsglue_call_batch_stats](#rm_unitsglue_call_batch_stats).
- **Sources:** reads or joins the summary that `call_batch_stats` of the Rust library fills (src/bulk.rs); Welford 1962 (doi:10.1080/00401706.1962.10490022, not read) and Chan, Golub and LeVeque 1983 (doi:10.1080/00031305.1983.10483115, not read); locator missing

### `rm_unitsglue_summary_merge`
**In plain words:** Joins one summary into another.
- **Inputs:** a pointer to a summary made by `rm_unitsglue_summary_init`.
- **Result:** 0, or -5 for a null pointer.
- **It fails when:** a pointer is null, or there is no value to give.
- **Method:** it reads the state that `rm_unitsglue_call_batch_stats` fills; the statistics describe the results of the formula, not the uncertainty of the inputs.
- **How it fits:** see [rm_unitsglue_call_batch_stats](#rm_unitsglue_call_batch_stats).
- **Sources:** reads or joins the summary that `call_batch_stats` of the Rust library fills (src/bulk.rs); Welford 1962 (doi:10.1080/00401706.1962.10490022, not read) and Chan, Golub and LeVeque 1983 (doi:10.1080/00031305.1983.10483115, not read); locator missing

### `rm_unitsglue_summary_count`
**In plain words:** Gives the number of good rows of a summary.
- **Inputs:** a pointer to a summary made by `rm_unitsglue_summary_init`.
- **Result:** The count.
- **It fails when:** a pointer is null, or there is no value to give.
- **Method:** it reads the state that `rm_unitsglue_call_batch_stats` fills; the statistics describe the results of the formula, not the uncertainty of the inputs.
- **How it fits:** see [rm_unitsglue_call_batch_stats](#rm_unitsglue_call_batch_stats).
- **Sources:** reads or joins the summary that `call_batch_stats` of the Rust library fills (src/bulk.rs); Welford 1962 (doi:10.1080/00401706.1962.10490022, not read) and Chan, Golub and LeVeque 1983 (doi:10.1080/00031305.1983.10483115, not read); locator missing

### `rm_unitsglue_summary_failed`
**In plain words:** Gives the number of failed rows of a summary. A failed row is counted and left out.
- **Inputs:** a pointer to a summary made by `rm_unitsglue_summary_init`.
- **Result:** The count.
- **It fails when:** a pointer is null, or there is no value to give.
- **Method:** it reads the state that `rm_unitsglue_call_batch_stats` fills; the statistics describe the results of the formula, not the uncertainty of the inputs.
- **How it fits:** see [rm_unitsglue_call_batch_stats](#rm_unitsglue_call_batch_stats).
- **Sources:** reads or joins the summary that `call_batch_stats` of the Rust library fills (src/bulk.rs); Welford 1962 (doi:10.1080/00401706.1962.10490022, not read) and Chan, Golub and LeVeque 1983 (doi:10.1080/00031305.1983.10483115, not read); locator missing

### `rm_unitsglue_summary_mean`
**In plain words:** Gives the mean of the good rows.
- **Inputs:** a pointer to a summary made by `rm_unitsglue_summary_init`.
- **Result:** 0, -7 when there is no good row, -5 for a null pointer.
- **It fails when:** a pointer is null, or there is no value to give.
- **Method:** it reads the state that `rm_unitsglue_call_batch_stats` fills; the statistics describe the results of the formula, not the uncertainty of the inputs.
- **How it fits:** see [rm_unitsglue_call_batch_stats](#rm_unitsglue_call_batch_stats).
- **Sources:** reads or joins the summary that `call_batch_stats` of the Rust library fills (src/bulk.rs); Welford 1962 (doi:10.1080/00401706.1962.10490022, not read) and Chan, Golub and LeVeque 1983 (doi:10.1080/00031305.1983.10483115, not read); locator missing

### `rm_unitsglue_summary_std_dev`
**In plain words:** Gives the sample standard deviation of the good rows.
- **Inputs:** a pointer to a summary made by `rm_unitsglue_summary_init`.
- **Result:** 0, -7 when there are fewer than two good rows, -5 for a null pointer.
- **It fails when:** a pointer is null, or there is no value to give.
- **Method:** it reads the state that `rm_unitsglue_call_batch_stats` fills; the statistics describe the results of the formula, not the uncertainty of the inputs.
- **How it fits:** see [rm_unitsglue_call_batch_stats](#rm_unitsglue_call_batch_stats).
- **Sources:** reads or joins the summary that `call_batch_stats` of the Rust library fills (src/bulk.rs); Welford 1962 (doi:10.1080/00401706.1962.10490022, not read) and Chan, Golub and LeVeque 1983 (doi:10.1080/00031305.1983.10483115, not read); locator missing

### `rm_unitsglue_summary_min`
**In plain words:** Gives the smallest result and its row in the whole file.
- **Inputs:** a pointer to a summary made by `rm_unitsglue_summary_init`.
- **Result:** 0, -7 when there is no good row, -5 for a null pointer.
- **It fails when:** a pointer is null, or there is no value to give.
- **Method:** it reads the state that `rm_unitsglue_call_batch_stats` fills; the statistics describe the results of the formula, not the uncertainty of the inputs.
- **How it fits:** see [rm_unitsglue_call_batch_stats](#rm_unitsglue_call_batch_stats).
- **Sources:** reads or joins the summary that `call_batch_stats` of the Rust library fills (src/bulk.rs); Welford 1962 (doi:10.1080/00401706.1962.10490022, not read) and Chan, Golub and LeVeque 1983 (doi:10.1080/00031305.1983.10483115, not read); locator missing

### `rm_unitsglue_summary_max`
**In plain words:** Gives the largest result and its row in the whole file.
- **Inputs:** a pointer to a summary made by `rm_unitsglue_summary_init`.
- **Result:** 0, -7 when there is no good row, -5 for a null pointer.
- **It fails when:** a pointer is null, or there is no value to give.
- **Method:** it reads the state that `rm_unitsglue_call_batch_stats` fills; the statistics describe the results of the formula, not the uncertainty of the inputs.
- **How it fits:** see [rm_unitsglue_call_batch_stats](#rm_unitsglue_call_batch_stats).
- **Sources:** reads or joins the summary that `call_batch_stats` of the Rust library fills (src/bulk.rs); Welford 1962 (doi:10.1080/00401706.1962.10490022, not read) and Chan, Golub and LeVeque 1983 (doi:10.1080/00031305.1983.10483115, not read); locator missing


## Release notes

See the [release notes](https://github.com/ricemath/ricemath-units-glue/blob/main/CHANGELOG.md) for what is new in each release.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### Go statistics and bulk shapes

Go uses `BulkFunctions()` for `bulk_shape`: each entry gives its `ID`, `Name`,
`Inputs` and `Outputs`; the column counts are their lengths.
`NewBulkStats(columns)` initializes running summaries. `CallBatchStats` fills them,
and `BulkStats.Column(i)` returns `Count`, `Failed`, `Mean`, `StdDev`, `Min`,
`MinRow`, `Max` and `MaxRow`. Failed rows are excluded from the other statistics;
undefined statistics are NaN and undefined extreme row indices are 0.
`MergeBulkStats(a, b)` merges the summaries into a new value without changing either input;
it returns nil if the column counts differ. Use one column for the C single-summary operations.
