# UNITSGLUE, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-units-glue/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-units-glue/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-units-glue/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-units-glue/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-units-glue/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-units-glue/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-units-glue/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-units-glue/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-units-glue/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-units-glue/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-units-glue/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-units-glue/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-units-glue/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-units-glue/blob/main/blood/README.md)

Numbers in engineering have units: metres, feet, pounds, pascals, degrees. A mistake with a unit can ruin a result. This library helps you to avoid that mistake.
It knows many units and how they relate to each other. You give it a number and two units, and it gives you the number in the second unit.
It also refuses a conversion that makes no sense, for example feet into kilograms.

In Excel, you use the library as worksheet functions with the prefix `UNITSGLUE`. For example, type `=UNITSGLUE.CONVERT_TEXT(3,"ft","m")` in a cell. The cell shows 0.9144.
Build the add-in from a checkout of the repository, as described below.

## Install

There are two add-ins. Both give the same 17 functions with the same names. **Load only one of them** in an Excel session. If you load both, the function names clash.

- **Office add-in** (this page). It works in Excel on the web, on Mac and on Windows. It needs a small local web server for the sideload (a sideload is a manual install of an add-in that is not from a store). Choose it if you do not use 64-bit Excel for Windows.
- **XLL add-in** (an XLL is a native Excel add-in file). It works in 64-bit Excel for Windows only. It needs no web server and is faster for large sheets. Choose it if you use 64-bit Excel for Windows. Install steps are in the [XLL page](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/excel-xll.md).

To install the Office add-in, you need Node 22, Rust with the `wasm32-unknown-unknown` target, and an Excel that supports `CustomFunctionsRuntime` 1.1 and `SharedRuntime` 1.1. Run these steps from the repository root.

1. Build the WebAssembly module (the compiled library that the add-in uses):

   ```sh
   cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-units-glue-wasm
   ```

2. Build the add-in. The built manifest (the file that tells Excel about the add-in) is `target/excel/dist/manifest.xml`.

   ```sh
   node excel/tools/addin.mjs build target/excel/dist
   ```

3. Serve `target/excel/dist` as the web root over HTTPS on `localhost:3000`, with a local certificate that the browser and Excel trust.
4. In Excel, choose **Insert > Add-ins > Upload My Add-in** and select the built manifest. The menu name depends on your Excel version and account policy.

There is no import line. After step 4, type the formulas in a cell.

## Quick start

A formula that gets a result. Type this in a cell:

```text
=UNITSGLUE.CONVERT_TEXT(3,"ft","m")
```

The cell shows 0.9144. Excel can show fewer decimal places, depending on the cell format.

A formula that shows an error. A foot is a length and a second is a time, so the cell shows `#VALUE!`:

```text
=UNITSGLUE.CONVERT_TEXT(1,"m","s")
```

Hover the pointer over the error cell to read the message: `dimension_mismatch`.

If your Excel uses `;` as the list separator, write `;` in place of each `,` in the formulas.

## Functions

Each function is `=UNITSGLUE.<NAME>(...)`.

Not in this language: convert_slice, converter

| Function | What it does |
|---|---|
| [`UNITSGLUE.BULK_FIND`](#bulk_find) | Bulk function id from its exact name. |
| [`UNITSGLUE.BULK_SHAPE`](#bulk_shape) | Packed bulk input and output column counts. |
| [`UNITSGLUE.PRODUCT`](#product) | Unit from two units multiplied. |
| [`UNITSGLUE.QUOTIENT`](#quotient) | Unit from one unit divided by another. |
| [`UNITSGLUE.POWER`](#power) | Unit raised to a whole-number power. |
| [`UNITSGLUE.ROOT`](#root) | Exact root of a unit. |
| [`UNITSGLUE.FACTOR_VALUE`](#factor_value) | Factor of a unit in SI base units. |
| [`UNITSGLUE.CONVERSION`](#conversion) | Exact rule to change one unit to another. |
| [`UNITSGLUE.CONVERT`](#convert) | One value from one unit to another. |
| [`UNITSGLUE.CONVERT_EXACT`](#convert_exact) | One exact fraction from one unit to another. |
| [`UNITSGLUE.CONVERT_TEXT`](#convert_text) | One value between two unit texts. |
| [`UNITSGLUE.CONVERT_TEXT_U`](#convert_text_u) | One value with its standard deviation between two unit texts. |
| [`UNITSGLUE.FORMAT_BASE`](#format_base) | Dimension as text in SI base units. |
| [`UNITSGLUE.SYMBOL_OF`](#symbol_of) | Table symbol of a unit. |
| [`UNITSGLUE.FIND_UNIT`](#find_unit) | Unit from a symbol. |
| [`UNITSGLUE.FIND_PREFIX`](#find_prefix) | SI prefix from a symbol. |
| [`UNITSGLUE.PARSE_UNIT`](#parse_unit) | Unit from unit text. |
| [`UNITSGLUE.ARGUMENTS`](#arguments) | Argument list of a function of another ricemath library. |
| [`UNITSGLUE.FIND_ARGUMENT`](#find_argument) | One argument of such a function. |
| [`UNITSGLUE.CHECK_ARGUMENT`](#check_argument) | Check of your unit against an argument. |

Words used in the tables:

- A **unit** is unit text, or a unit row of 13 cells. Unit text has case-sensitive symbols, `*` and `/` (left to right), `^` with a whole number from -99 to 99, and up to eight open brackets. `degC` and `degF` stand alone. In a longer formula, write `delta_degC` and `delta_degF`. To convert absolute temperatures, use `CONVERT_TEXT`.
- A **linear unit** has no zero point. `degC` and `degF` are not linear.
- A **unit row** is 13 cells that spill to the right: the exponents of kg, m, s, A, K, mol and cd, then the power of pi, `factor_num`, `factor_den`, `offset_num`, `offset_den` and `value` (the factor in SI base units). The exact fields are digit text, so Excel does not round them. Pass the whole spill range back to a function, for example `A1#`.
- A **conversion row** is 5 cells: ratio numerator, ratio denominator, power of pi, zero numerator and zero denominator. The rule is `target = (source - zero) * ratio * pi^pi`.
- An **argument row** is 20 cells: `krate`, `function`, `variant`, `name`, `stated`, `expression` and `role` (0 is input, 1 is output), then the 13 unit cells.

All numbers use double precision. There is no single-precision function in Excel.

### `PRODUCT`

- **In plain words:** Tells you the unit that you get when you multiply two units. Use it to build a new unit, for example force times length gives energy.
- **Call:** `=UNITSGLUE.PRODUCT(a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | text, or range of 13 cells | none | First unit. | Linear unit. |
  | `b` | text, or range of 13 cells | none | Second unit. | Linear unit. |

- **Result:** A unit row (13 cells that spill to the right).
- **Errors:** `#NUM!` when a unit has a zero point, or when an exponent, the factor or the power of pi is too large (the power of pi must stay from -4 to 4). `#VALUE!` when the text is not a unit. Correct the unit.
- **Example:** `=UNITSGLUE.PRODUCT("N","m")` spills a unit row. The printed rows of this page do not include it.
- **Method:** It adds the exponents of the dimensions and multiplies the factors, with exact fractions.

### `QUOTIENT`

- **In plain words:** Tells you the unit that you get when you divide one unit by another. Use it for rates, for example metres divided by seconds gives a speed.
- **Call:** `=UNITSGLUE.QUOTIENT(a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | text, or range of 13 cells | none | The unit to divide. | Linear unit. |
  | `b` | text, or range of 13 cells | none | The unit to divide by. | Linear unit. |

- **Result:** A unit row.
- **Errors:** As for `PRODUCT`: `#NUM!` for a zero point or a number that is too large; `#VALUE!` for text that is not a unit.
- **Example:** `=UNITSGLUE.QUOTIENT("m","s")` spills the unit row of a speed.
- **Method:** It subtracts the exponents of the dimensions and divides the factors, with exact fractions.

### `POWER`

- **In plain words:** Tells you the unit that you get when you multiply a unit by itself several times. Use it for area (length squared) or volume (length cubed).
- **Call:** `=UNITSGLUE.POWER(u, k)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | text, or range of 13 cells | none | The unit to raise. | Linear unit. |
  | `k` | number | none | The exponent. | Whole number from -2147483648 to 2147483647. The result must stay inside the unit limits. |

- **Result:** A unit row.
- **Errors:** `#NUM!` when `k` is not a whole number, the unit has a zero point, or the result is too large. `#VALUE!` for text that is not a unit.
- **Example:** `=UNITSGLUE.FACTOR_VALUE(UNITSGLUE.POWER("ft",2))` gives the factor of a square foot:

  ```text
  =UNITSGLUE.FACTOR_VALUE(UNITSGLUE.POWER("ft",2))                 | 0.0929030400000
  ```

- **Method:** It multiplies the exponents of the dimension by `k` and raises the factor to the power `k`, with exact fractions.

### `ROOT`

- **In plain words:** Tells you the unit whose power is the unit that you give. Use it to go back from an area unit to a length unit.
- **Call:** `=UNITSGLUE.ROOT(u, n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | text, or range of 13 cells | none | The unit to take the root of. | Linear unit. |
  | `n` | number | none | The degree of the root. | Whole number from 1 to 2147483647. The exponents and the power of pi must divide by `n`. The factor must have an exact root. |

- **Result:** A unit row.
- **Errors:** `#NUM!` when `n` is less than 1, the unit has a zero point, or the root is not exact. Correct `n` or the unit.
- **Example:** A root of degree 0 is an error. The hover message follows the cell code:

  ```text
  =UNITSGLUE.ROOT("m",0)                                           | #NUM!: invalid_input (n): invalid record
  ```

- **Method:** It divides the exponents by `n` and takes the exact root of the factor.

### `FACTOR_VALUE`

- **In plain words:** Gives you the number that you multiply by to change a unit to its SI unit. Use it when you want to show the scale of a unit, for example 0.0254 for the inch.
- **Call:** `=UNITSGLUE.FACTOR_VALUE(u)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | text, or range of 13 cells | none | The unit to measure. | Linear unit. The factor must be a normal `f64` number. |

- **Result:** A number: the factor to SI base units. It has no unit.
- **Errors:** `#NUM!` when the unit has a zero point or the factor does not fit. Use another unit.
- **Example:** See the example of `POWER`: `=UNITSGLUE.FACTOR_VALUE(UNITSGLUE.POWER("ft",2))` gives 0.0929030400000.
- **Method:** It rounds the exact factor of the unit once to a double-precision number.

### `CONVERSION`

- **In plain words:** Tells you the exact rule to change one unit to another. Use it when you want to see the factor and the zero point, and not change a value yet.
- **Call:** `=UNITSGLUE.CONVERSION(from, to)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `from` | text, or range of 13 cells | none | The unit you have. | Same dimension as `to`. |
  | `to` | text, or range of 13 cells | none | The unit you want. | Same dimension as `from`. |

- **Result:** A conversion row of 5 cells. The exact fields fit signed 128-bit integers; the power of pi is from -8 to 8.
- **Errors:** `#VALUE!` when the dimensions differ or the text is not a unit; `#NUM!` when the exact numbers are too large. Choose units of the same kind.
- **Example:** `=UNITSGLUE.CONVERSION("ft","m")` spills a conversion row.
- **Method:** It computes the ratio and the zero point from the exact factors and offsets of both units.

### `CONVERT`

- **In plain words:** Changes a number from one unit to another unit of the same kind. Use it for a single value, for example feet to metres or Fahrenheit to Celsius.
- **Call:** `=UNITSGLUE.CONVERT(value, from, to)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `value` | number | `from` | The number to change. | Finite. |
  | `from` | text, or range of 13 cells | none | The unit you have. | Zero offset. For `degC` and `degF` use `CONVERT_TEXT`. |
  | `to` | text, or range of 13 cells | none | The unit you want. | Same dimension as `from`. |

- **Result:** A number in `to` units.
- **Errors:** `#NUM!` when `value` is not finite, or the factor or result is too large or too small. `#VALUE!` when the dimensions differ or the text is not a unit.
- **Example:** `=UNITSGLUE.CONVERT(3,"ft","m")` gives 0.9144.
- **Method:** It subtracts the zero point and multiplies by the conversion factor, which the library first computes exactly.

### `CONVERT_EXACT`

- **In plain words:** Changes a number from one unit to another with no rounding error. Use it when you need the exact fraction as the answer.
- **Call:** `=UNITSGLUE.CONVERT_EXACT(value, from, to)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `value` | text `numerator/denominator` | `from` | The fraction to change. | Whole numbers that fit signed 128-bit integers. The denominator is not zero. |
  | `from` | text, or range of 13 cells | none | The unit you have. | Same dimension as `to`. |
  | `to` | text, or range of 13 cells | none | The unit you want. | The ratio has no pi. |

- **Result:** Two cells of digit text: numerator and denominator, in `to` units.
- **Errors:** `#NUM!` when the arithmetic is too large, or the conversion includes pi. `#VALUE!` when the dimensions differ. Use `CONVERT` for pi.
- **Example:** `=UNITSGLUE.CONVERT_EXACT("3/1","ft","m")` spills two cells.
- **Method:** It subtracts the zero point and multiplies by the exact conversion factor.

### `CONVERT_TEXT`

- **In plain words:** Changes a number from one unit text to another. Use it when both units come as text from a person, for example `"m"` and `"km"`.
- **Call:** `=UNITSGLUE.CONVERT_TEXT(value, from, to)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `value` | number | `from` | The number to change. | Finite. |
  | `from` | text | none | Unit text of the unit you have. | Rules as for `PARSE_UNIT`. |
  | `to` | text | none | Unit text of the unit you want. | Same dimension as `from`. `degC` and `degF` work. |

- **Result:** A number in `to` units.
- **Errors:** `#NUM!` when `value` is not finite or the result is too large or too small. `#VALUE!` when a text is not a unit or the dimensions differ (the hover message names the cause).
- **Example:** Three results, from the checked example. The last one is an error:

  ```text
  =UNITSGLUE.CONVERT_TEXT(3,"ft","m")                              | 0.914400000000
  =UNITSGLUE.CONVERT_TEXT(32,"degF","degC")                        | 0.00000000000
  =UNITSGLUE.CONVERT_TEXT(1,"m","s")                               | #VALUE!: dimension_mismatch
  ```

- **Method:** It reads both texts as `PARSE_UNIT` does and then converts as `CONVERT` does.

### `CONVERT_TEXT_U`

- **In plain words:** Changes a number and its standard deviation (its uncertainty) from one unit text to another. The plain `CONVERT_TEXT` does not change.
- **Call:** `=UNITSGLUE.CONVERT_TEXT_U(value, std_dev, from, to)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `value` | number | `from` | The number to change. | Finite. |
  | `std_dev` | number | `from` | The standard deviation of `value`. 0 means exact. | Not negative, finite. |
  | `from` | text | none | Unit text of the unit you have. | Rules as for `PARSE_UNIT`. |
  | `to` | text | none | Unit text of the unit you want. | Same dimension as `from`. `degC` and `degF` work. |

- **Result:** One row of two cells: the value and the `std_dev`, in `to` units. The value has the bits of `CONVERT_TEXT`.
- **Errors:** `#NUM!` when `std_dev` is negative, infinite or NaN (the hover message names `std_dev`), or when `value` is not finite or the result is too large. `#VALUE!` when a text is not a unit or the dimensions differ.
- **Example:** `=UNITSGLUE.CONVERT_TEXT_U(68,1.8,"degF","degC")` spills 20 and 1.
- **Method:** The value is converted as `CONVERT_TEXT` does. A temperature `std_dev` is a difference: it is multiplied by the absolute value of the factor, and the offset is never added.

### `FORMAT_BASE`

- **In plain words:** Writes a dimension as text in SI base units, for example `kg*m^-1*s^-2` for pressure. Use it to show a person what a unit is made of.
- **Call:** `=UNITSGLUE.FORMAT_BASE(d, buf)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | range of 7 cells, or `{1,1,-2,0,0,0,0}` | none | The exponents of kg, m, s, A, K, mol, cd. | Whole numbers, read row by row. |
  | `buf` | number | bytes | Size of the text buffer. | Whole number from 0 to 2147483647. The text must fit. |

- **Result:** Text.
- **Errors:** `#NUM!` when `d` is not seven whole numbers or `buf` is too small. Give a larger `buf`.
- **Example:**

  ```text
  =UNITSGLUE.FORMAT_BASE({1,1,-2,0,0,0,0},64)                      | kg*m*s^-2
  ```

- **Method:** It writes each non-zero exponent in the order kg, m, s, A, K, mol, cd.

### `SYMBOL_OF`

- **In plain words:** Gives you the symbol of a unit from the table. Use it to find the name that you show for a unit that you computed.
- **Call:** `=UNITSGLUE.SYMBOL_OF(u)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `u` | text, or range of 13 cells | none | The unit to name. | Must equal an entry of the unit table. |

- **Result:** Text: the first matching symbol.
- **Errors:** `#VALUE!` when no table entry matches. Show `FORMAT_BASE` text instead.
- **Example:**

  ```text
  =UNITSGLUE.SYMBOL_OF("kg*m/s^2")                                 | N
  ```

- **Method:** It compares the unit with each entry of the unit table and returns the first match.

### `FIND_UNIT`

- **In plain words:** Finds the unit for one symbol, for example `km` or `psi`. Use it when you have a name from the user and you need the unit.
- **Call:** `=UNITSGLUE.FIND_UNIT(symbol)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `symbol` | text | none | One unit symbol, with an SI prefix or without. | Capital letters count. No formula. |

- **Result:** A unit row.
- **Errors:** `#VALUE!` for an empty or unknown symbol, or a prefix before a unit that takes none (for example `kft`). `#NUM!` when the prefixed factor is too large.
- **Example:** `=UNITSGLUE.FIND_UNIT("km")` spills a unit row. Its last cell is 1000.
- **Method:** It looks for the whole symbol in the unit table first, and then tries each prefix before a table symbol.

### `FIND_PREFIX`

- **In plain words:** Finds an SI prefix by its symbol, for example `k` or `m`. Use it when you need the power of ten and the name of the prefix.
- **Call:** `=UNITSGLUE.FIND_PREFIX(symbol)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `symbol` | text | none | The prefix symbol. | Must match the whole symbol, for example `da`, `µ` or `u`. |

- **Result:** Three cells: symbol, name and the power of ten.
- **Errors:** `#VALUE!` when the symbol is not in the prefix table, or it is empty.
- **Example:** `=UNITSGLUE.FIND_PREFIX("k")` spills three cells.
- **Method:** It looks for the exact symbol in the prefix table.

### `PARSE_UNIT`

- **In plain words:** Reads a unit written as text, for example `kg*m/s^2` or `lbf/in^2`, and gives you the unit. Use it when a person types the unit.
- **Call:** `=UNITSGLUE.PARSE_UNIT(text)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `text` | text | none | The unit text. | `*`, `/`, `^` with a whole number from -99 to 99, and up to eight open brackets. |

- **Result:** A unit row.
- **Errors:** `#VALUE!` when the text breaks the rules, a symbol is unknown, a prefix is not allowed, or `degC` or `degF` is part of a longer formula. `#NUM!` when the exact value is too large.
- **Example:** `=UNITSGLUE.PARSE_UNIT("kg*m/s^2")` spills a unit row. The formula `=UNITSGLUE.SYMBOL_OF("kg*m/s^2")` gives N (see `SYMBOL_OF`).
- **Method:** It reads the text from left to right, finds each symbol as `FIND_UNIT` does, and combines the units as it goes.

### `ARGUMENTS`

- **In plain words:** Lists the arguments of one function of another ricemath library, with the unit that its spec states for each. Use it to know which units that function expects.
- **Call:** `=UNITSGLUE.ARGUMENTS(krate, fn, variant)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `krate` | text | none | The library (Rust crate) name, for example `ricemath-psychro`. | Exact name in the table. |
  | `fn` | text | none | The function name. | Exact name in the table. |
  | `variant` | text | none | The variant: `si` or `ip`. | Exact name in the table. |

- **Result:** A column. Each cell holds one 20-cell argument record as JSON text.
- **Errors:** `#VALUE!` when a name is not in the table. Correct the names.
- **Example:** `=UNITSGLUE.ARGUMENTS("ricemath-psychro","calc_from_rel_hum","si")` spills a column of records.
- **Method:** It reads the signature table of the other libraries. The table checks stated units. It does not calculate properties.

### `FIND_ARGUMENT`

- **In plain words:** Finds one argument of a function of another ricemath library by its name. Use it when you need the unit of one input.
- **Call:** `=UNITSGLUE.FIND_ARGUMENT(krate, fn, variant, name)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `krate` | text | none | The library name. | Exact name in the table. |
  | `fn` | text | none | The function name. | Exact name in the table. |
  | `variant` | text | none | The variant. | Exact name in the table. |
  | `name` | text | none | The argument name. | Exact name in the table. |

- **Result:** One argument row of 20 cells.
- **Errors:** `#VALUE!` when no argument has these names. Correct the names.
- **Example:** `=UNITSGLUE.FIND_ARGUMENT("ricemath-psychro","calc_from_rel_hum","si","t_dry_bulb")` spills the argument row.
- **Method:** It looks for the four names in the signature table.

### `CHECK_ARGUMENT`

- **In plain words:** Tells you if the unit of your value fits an argument, and how to convert it. Use it before you pass a value to a function of another library.
- **Call:** `=UNITSGLUE.CHECK_ARGUMENT(argument, unit)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `argument` | range of 20 cells | none | The result of `FIND_ARGUMENT`, for example `A1#`. | Whole row. |
  | `unit` | text, or range of 13 cells | none | The unit of your value. | Same dimension as the argument. The exact map fits 128-bit integers. |

- **Result:** A conversion row of 5 cells, from your unit to the stated unit.
- **Errors:** `#VALUE!` when your unit measures another kind of thing than the argument. `#NUM!` when the exact map is too large.
- **Example:** Put `=UNITSGLUE.FIND_ARGUMENT(...)` in `A1`, and `=UNITSGLUE.CHECK_ARGUMENT(A1#,"K")` in another cell.
- **Method:** It computes the conversion from your unit to the stated unit of the argument.


### `BULK_FIND`

`UNITSGLUE.BULK_FIND` reads bulk metadata.

- **In plain words:** Finds a bulk function id by its exact name. This is metadata; it does not run a bulk call.
- **Call:** `=UNITSGLUE.BULK_FIND(name)`
- **Inputs:** `name` is `convert`, `convert_u` or `factor_value` (case sensitive).
- **Result:** The numeric id, or -1 when the name is unknown.
- **Example:** `=UNITSGLUE.BULK_FIND("convert")` returns 0.
- **Method:** Looks up the name in the bulk ABI table.

### `BULK_SHAPE`

`UNITSGLUE.BULK_SHAPE` reads bulk column counts.

- **In plain words:** Reads the number of input and output columns for a bulk function id.
- **Call:** `=UNITSGLUE.BULK_SHAPE(functionId)`
- **Inputs:** `functionId` is an unsigned 32-bit integer, such as the result of `UNITSGLUE.BULK_FIND`.
- **Result:** Input count plus 256 times output count. An unknown id gives -1.
- **Errors:** `#NUM!` for a fractional, negative, nonfinite or out-of-range id.
- **Example:** `=UNITSGLUE.BULK_SHAPE(0)` returns 259 (three inputs and one output).
- **Method:** Reads column counts from the bulk ABI table.

Bulk execution and table conversion return records with several result columns and per-row status.
The cell API exposes the individual conversion functions instead. Running summaries require opaque
blocks or handles with a lifetime tied to the module instance; those are not worksheet values.
The exact exclusions are listed in [language coverage](language-coverage.md).

## Errors

A failed function shows a cell error. Hover the pointer over the cell to read the message. It has the error name, the input field when there is one, and the cause.

| Cause | Cell |
|---|---|
| A number that is not finite, a bad whole number, a bad record or an inexact root | `#NUM!` |
| A result that is too large or too small, or has no value | `#NUM!` |
| Text that is not a unit: wrong syntax, unknown unit, a prefix that is not allowed, `degC` or `degF` in a longer formula | `#VALUE!` |
| Units of different kinds (`dimension_mismatch`) | `#VALUE!` |
| Any other failure, including a wrong call | `#VALUE!` |

If your Excel uses `;` as the list separator, write `;` in place of the commas.

## Number types

- All calculations use double precision (`f64`).
- Exact fields (numerators, denominators, factors) are digit text of up to 128 bits, so Excel does not round them.
- A result that has several cells spills into the cells next to it. Leave these cells empty. To use a spill range as an input, write its first cell with `#`, for example `A1#`.
- Excel shows only some decimal places. The cell holds more.

## Accuracy

The tests compare the result of each function with the result of the Rust library, for 2,186 exact and double-precision cases, including expected errors. The largest error is zero: the numbers are the same bit for bit. The add-in uses no conversion formula of its own.

## Release notes

Newest first. The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-units-glue/blob/main/CHANGELOG.md).

- **Unreleased:** The Excel add-ins are new: the Office add-in (this page) and the [XLL add-in](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/excel-xll.md). You build them from a checkout of the repository.
- **0.1.1 and 0.1.0:** No Excel change. These releases are for other languages.

## Help

Ask questions and report problems on the [issues page](https://github.com/ricemath/ricemath-units-glue/issues).
## Technical notes

**Item units checklist**
Each row names one scalar operation. Dimension exponents use kg, m, s, A, K, mol, cd.
Control names, counts, roles and byte capacities are dimensionless metadata.

| Item | Units and dimension meaning |
|---|---|
| **`PRODUCT`** | Linear units in; unit out with added dimension exponents and multiplied scales. |
| **`QUOTIENT`** | Linear units in; unit out with subtracted dimension exponents and divided scales. |
| **`POWER`** | Linear unit and dimensionless integer exponent; unit out with scaled exponents. |
| **`ROOT`** | Linear unit and positive dimensionless integer degree; exact unit root out. |
| **`FACTOR_VALUE`** | Unit in; linear scale to coherent SI base units out, excluding the offset. |
| **`CONVERSION`** | Matching source and target dimensions; exact ratio, pi power and source-unit zero out. |
| **`CONVERT`** | Value in source units; value in target units out; dimensions must match. |
| **`CONVERT_EXACT`** | Exact rational in source units; exact rational in target units out. |
| **`FORMAT_BASE`** | Seven dimension exponents in SI order and byte capacity; base-unit text out. |
| **`SYMBOL_OF`** | Unit in; first equal table symbol out; text carries no numeric dimension. |
| **`FIND_UNIT`** | Case-sensitive symbol in; unit with seven SI dimension exponents out. |
| **`FIND_PREFIX`** | Prefix symbol in; symbol, name and dimensionless decimal exponent out. |
| **`PARSE_UNIT`** | Unit expression in; unit with dimensions, scale and offset out. |
| **`CONVERT_TEXT`** | Value and source/target unit text in; value in target units out. |
| **`ARGUMENTS`** | Crate, function and variant names in; stated SI/IP argument-unit metadata out. |
| **`FIND_ARGUMENT`** | Signature keys and argument name in; one stated argument-unit record out. |
| **`CHECK_ARGUMENT`** | Argument record and caller unit in; exact caller-to-stated-unit map out. |
| **`CONVERT_TEXT_U`** | Source value and standard deviation in source units; target value and standard deviation in target units. |

Unit, conversion, prefix and argument records retain the dimensions and units stated above; status codes, errors and version strings are dimensionless metadata.


These notes are for people who work on the add-in. The XLL add-in has [its own page](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/excel-xll.md).

### How it works

The private `excel/` package exposes the WebAssembly wrapper as Excel custom functions. The manifest selects the long-lived shared runtime page `excel/src/functions.html`. That page loads Office.js and `register.js`. After `Office.onReady`, the runtime fetches the adjacent `ricemath_units_glue_wasm.wasm`, calls `load` and `setEngine`, installs the Excel error factory and associates all 17 IDs with `CustomFunctions`.

`excel/tools/addin.mjs functions-json` generates `excel/generated/functions.json` from the function JSDoc. Its `--check` mode checks the committed metadata. The manifest points Excel to that file for names, parameter help and result shapes. The add-in build checks metadata and manifest, compiles erasable TypeScript, and copies the HTML, metadata, manifest, JavaScript wrapper and built wasm module.

The Rust `wasm/` member uses the C ABI and error detail from `capi/`, calling the core crate. It needs no wasm-bindgen or WASI imports. See [the wasm guide](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/wasm.md) for that ABI. The add-in uses its `f64` members only.

The runtime sets `CustomFunctions.Error` with the mapped code and the message of the wrapper. `#N/A` is in the error factory of the runtime, but the dispatcher does not select it. Unexpected JavaScript exceptions pass up; the error mapping does not convert them. The signature table has 314 rows for the library `ricemath-psychro`, with the variants `si` and `ip`.

### Build and sideload

These are **owner steps**, not sideload operations that the gate runs. The build must find the wasm output. A `SKIPPED` module-copy message means the add-in cannot calculate yet. Keep this layout on the web root: `/excel/src/functions.html`, `/excel/src/register.js`, `/excel/generated/functions.json`, `/excel/src/ricemath_units_glue_wasm.wasm` and `/wasm/js/units-glue.js`.

The `https://localhost:3000/` URLs are sideload placeholders. The offline manifest checker validates the XML subset, resource paths, namespace and version. The online `office-addin-manifest validate` is a separate owner check, outside the gate. The gate does not start HTTPS or Excel.

### Lint and tests

Install the host tools outside the checkout (owner setup, not a gate operation):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

The gate uses that prefix, or `RICEMATH_JS_TOOLS` when set. It never runs `npm install`. Run `nice -n 10 tools/gate.sh` from the repository root. The Excel steps are:

- `functions-json --check`: metadata equals the JSDoc.
- `tsc --strict --noEmit`: source and tests type-check, with erasable syntax only.
- ESLint with typescript-eslint strict rules and `prettier --check excel`.
- `check-manifest`: local manifest checks without network access.
- `node --experimental-strip-types --test excel/tests/*.test.ts`: dispatch, runtime registration, build checks, all 2,186 f64 and exact native transcript rows, error mapping, and the checks of this page.
- `node excel/tools/addin.mjs build target/excel/dist`: build the browser layout.

Under `excel/tests/`, `dispatch.test.ts` checks dispatch and error handling. `replay.test.ts` checks native transcript equality. `addin.test.ts` checks metadata, manifest, build and runtime registration. `docs.test.ts` checks this page: every function has a section, the printed rows in the sections are lines of the output of the checked example (a replay through the binding code), and the example output and source match. Missing host tools or the wasm Rust target print `SKIPPED`. A complete run ends with `GATE GREEN`. Lint exceptions use only `// eslint-disable-next-line <rule> -- <reason>`. The tests need no Excel and take less than a minute. With the wasm and native transcript outputs of the gate, run the Node step alone:

```sh
RICEMATH_UNITS_GLUE_WASM="$PWD/target/wasm/ricemath_units_glue_wasm.wasm" RICEMATH_UNITS_GLUE_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
```

### Checked example

The [checked example](https://github.com/ricemath/ricemath-units-glue/blob/main/excel/examples/example.ts) loads the module path from its first argument. It prints five successful formulas that span conversion, algebra, formatting and parsing, then two error cells with their hover messages. Numeric cells use 12 significant digits. Run it from the repository root after the wasm build:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm32-unknown-unknown/release/ricemath_units_glue_wasm.wasm
```

The Node test compares the output line by line and names the page line of a mismatch. It also checks that the source block below equals the example file.

<!-- expected output of excel/examples/example.ts -->
```text
Formula                                                          | Value / hover message
=UNITSGLUE.CONVERT_TEXT(3,"ft","m")                              | 0.914400000000
=UNITSGLUE.FACTOR_VALUE(UNITSGLUE.POWER("ft",2))                 | 0.0929030400000
=UNITSGLUE.SYMBOL_OF("kg*m/s^2")                                 | N
=UNITSGLUE.FORMAT_BASE({1,1,-2,0,0,0,0},64)                      | kg*m*s^-2
=UNITSGLUE.CONVERT_TEXT(32,"degF","degC")                        | 0.00000000000
=UNITSGLUE.ROOT("m",0)                                           | #NUM!: invalid_input (n): invalid record
=UNITSGLUE.CONVERT_TEXT(1,"m","s")                               | #VALUE!: dimension_mismatch
```

```ts
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { load } from "../../wasm/js/units-glue.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

export function formatCell(value: number | string): string {
  return typeof value === "number" ? value.toPrecision(12) : value;
}

function print(formula: string, evaluate: () => number | string): void {
  let cell: string;
  try {
    cell = formatCell(evaluate());
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    cell = error.message;
  }
  console.log(`${formula.padEnd(64)} | ${cell}`);
}

async function main(): Promise<void> {
  const path = process.argv[2];
  if (!path) throw new Error("Usage: example.ts <wasm module>");
  setEngine(await load(readFileSync(path)));
  console.log(`${"Formula".padEnd(64)} | Value / hover message`);
  print('=UNITSGLUE.CONVERT_TEXT(3,"ft","m")', (): number => functions.convert_text(3, "ft", "m"));
  print('=UNITSGLUE.FACTOR_VALUE(UNITSGLUE.POWER("ft",2))', (): number =>
    functions.factor_value(functions.power("ft", 2)),
  );
  print('=UNITSGLUE.SYMBOL_OF("kg*m/s^2")', (): string => functions.symbol_of("kg*m/s^2"));
  print("=UNITSGLUE.FORMAT_BASE({1,1,-2,0,0,0,0},64)", (): string =>
    functions.format_base([[1, 1, -2, 0, 0, 0, 0]], 64),
  );
  print('=UNITSGLUE.CONVERT_TEXT(32,"degF","degC")', (): number =>
    functions.convert_text(32, "degF", "degC"),
  );
  print('=UNITSGLUE.ROOT("m",0)', (): string => functions.root("m", 0).flat().join(","));
  print('=UNITSGLUE.CONVERT_TEXT(1,"m","s")', (): number => functions.convert_text(1, "m", "s"));
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  await main();
}
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
