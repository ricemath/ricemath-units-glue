# unitsglue, for COBOL

<<<<<<< HEAD
**Languages:** [Rust](https://github.com/ricemath/ricemath-units-glue/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-units-glue/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-units-glue/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-units-glue/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-units-glue/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-units-glue/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-units-glue/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-units-glue/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#php) | [Swift](https://github.com/ricemath/ricemath-units-glue/blob/main/swift/README.md) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-units-glue/blob/main/cobol/README.md)
=======
**Languages:** [Rust](https://github.com/ricemath/ricemath-units-glue/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-units-glue/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-units-glue/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-units-glue/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-units-glue/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-units-glue/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-units-glue/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-units-glue/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-units-glue/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-units-glue/blob/main/php/README.md) | [Swift (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-units-glue/blob/main/cobol/README.md)
>>>>>>> origin/dev-001

Numbers in engineering have units: metres, feet, pounds, pascals, degrees. A mistake with a unit can ruin a result. This library helps you to avoid that mistake.
It knows many units and how they relate to each other. You give it a number and two units, and it gives you the number in the second unit.
It also refuses a conversion that makes no sense, for example feet into kilograms.
This page is for COBOL programs. You use GnuCOBOL 3 or later (`cobc`) and call the C library of this project with `CALL`.

## Install

1. Install GnuCOBOL 3 or later, so that the command `cobc` works.
2. Get the source folder: https://github.com/ricemath/ricemath-units-glue/tree/main/cobol and the C library of the folder `capi`. Build the C library with `cargo build --release -p ricemath-units-glue-capi`. You get `libricemath_units_glue_capi.a` (static) and `libricemath_units_glue_capi.so` (shared).
3. Copy the file `cobol/copy/RMGLUE.cpy` to a folder of your program. It holds the status codes, the detail bits and the data layouts of the library.
4. Compile your program and link the library:

```text
cobc -x -free -fstatic-call -I cobol/copy -o myprog myprog.cob libricemath_units_glue_capi.a -ldl -lpthread -lm
```

For the shared library, link `libricemath_units_glue_capi.so` and leave out `-fstatic-call`.

## Example

The program `cobol/examples/example.cob` converts 30 psi to pascals. Then it asks for a conversion that makes no sense, psi to kg.

```cobol
       COPY RMGLUE.
       01 AMOUNT        USAGE COMP-2.
       01 RESULT        USAGE COMP-2.
       01 STATUS-CODE   USAGE BINARY-LONG.
       01 FROM-TEXT     PIC X(3) VALUE "psi".
       01 TO-TEXT       PIC X(2) VALUE "Pa".
       01 FROM-LEN      USAGE BINARY-DOUBLE UNSIGNED.
       01 TO-LEN        USAGE BINARY-DOUBLE UNSIGNED.
           MOVE 30 TO AMOUNT
           MOVE 3 TO FROM-LEN
           MOVE 2 TO TO-LEN
           CALL STATIC "rm_unitsglue_convert_text"
               USING BY VALUE AMOUNT
                     BY REFERENCE FROM-TEXT
                     BY VALUE FROM-LEN
                     BY REFERENCE TO-TEXT
                     BY VALUE TO-LEN
                     BY REFERENCE RESULT
                     BY REFERENCE DETAIL-AREA
               RETURNING STATUS-CODE
           END-CALL
```

The full program is in the file. It prints this:

<!-- expected output of cobol/examples/example.cob -->
```text
30 psi in Pa:     206842.719
30 psi in kg: status +0000000006 kind +0000000006
```

## How to give arguments

- A `double` is `USAGE COMP-2`. A `float` is `USAGE COMP-1` (the functions with the ending `_f32`).
- A whole number has the width of the C type: `int32_t` is `USAGE BINARY-LONG`, `size_t` and `uint64_t` are `USAGE BINARY-DOUBLE UNSIGNED`.
- A number that C takes by value goes `BY VALUE`. A text, a unit or a result goes `BY REFERENCE`.
- A text is given as the address of its bytes and its length in bytes. It does not end with a zero byte.
- A unit is the group `UNIT-A` of `RMGLUE.cpy` (104 bytes). The detail is the group `DETAIL-AREA` (208 bytes). You can pass `BY VALUE NULL` for the detail when you do not need it.
- Each function returns a status in `RETURNING`. Use a `USAGE BINARY-LONG` field for it.

## How to read an error

A function returns `RM-OK` (0) when it works. Any other number is an error, and the program goes on: the library never stops your run. The number is the kind of error. Sometimes it also holds the place of the fault: it is `kind + 256 * (position + 1)`. The position counts the parameters of the call from 0. Call `rm_unitsglue_error_kind` with the status to get the kind, or `rm_unitsglue_error_kind_name` to get its name.

| Kind | Name in `RMGLUE.cpy` | Meaning |
|---|---|---|
| 0 | `RM-OK` | It worked. |
| 1 | `RM-INVALID-INPUT` | An input is not allowed, for example a number that is not finite. |
| 2 | `RM-SYNTAX` | The unit text breaks the rules. |
| 3 | `RM-UNKNOWN-UNIT` | A symbol is not in the table. |
| 4 | `RM-PREFIX-NOT-ALLOWED` | A prefix stands before a unit that takes none. |
| 5 | `RM-AFFINE-IN-COMPOUND` | `degC` or `degF` is part of a longer formula. |
| 6 | `RM-DIMENSION-MISMATCH` | The units measure different things. |
| 7 | `RM-NO-VALUE` | The result is too large or too small. |
| 8 | `RM-NULL-POINTER` | An address is null. |
| 9 | `RM-PANIC` | The library failed inside. |
| 10 | `RM-UNKNOWN-ERROR` | A kind that this version does not know. |

The group `DETAIL-AREA` gets the field name in `DETAIL-FIELD` and the reason in `DETAIL-REASON` (text, filled with spaces). The bits of `DETAIL-SET` (`RM-DETAIL-EXPECTED`, `RM-DETAIL-FOUND`, `RM-DETAIL-INDEX`, `RM-DETAIL-EXPECTED-VALUE`, `RM-DETAIL-FOUND-VALUE`) tell which number fields hold a value.

## Numbers with an uncertainty

The call `rm_unitsglue_convert_text_u` converts a value together with its standard deviation. The plain `rm_unitsglue_convert_text` does not change. See [the guide](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/guide/numbers-with-an-uncertainty.md).

- `std_dev` is a `USAGE COMP-2` that goes `BY VALUE`, after the value. It has the unit of the value. 0 means exact.
- The result is the group `MEASURED-OUT` of `RMGLUE.cpy` (16 bytes): `MEAS-VALUE` and `MEAS-STD-DEV`, both `COMP-2`. The value has the bits of the plain call.
- A temperature `std_dev` is a difference: it is multiplied by the absolute value of the factor, and the offset is never added.
- A `std_dev` that is negative, infinite or NaN gives `RM-INVALID-INPUT`, and `DETAIL-FIELD` is `std_dev`.

```cobol
           CALL STATIC "rm_unitsglue_convert_text_u"
               USING BY VALUE AMOUNT
                     BY VALUE STD-DEV
                     BY REFERENCE FROM-TEXT
                     BY VALUE FROM-LEN
                     BY REFERENCE TO-TEXT
                     BY VALUE TO-LEN
                     BY REFERENCE MEASURED-OUT
                     BY REFERENCE DETAIL-AREA
               RETURNING STATUS-CODE
           END-CALL
```

The test `cobol/tests/replay_measured.cob` replays the rows that the Rust library computes, and the edge cases.

## Functions

Each function has the C name `rm_unitsglue_` and the name below. Each returns a status. Results are written to the fields that you pass `BY REFERENCE`.

Not in this language: converter, convert_slice

The C library has no batch functions for COBOL. To convert many numbers, call `rm_unitsglue_convert` in a loop with `PERFORM`. No function of the library takes a callback, so every function can be called from COBOL, except the batch functions above that the C library does not have. If a later version adds a callback, pass a `PROCEDURE-POINTER` that you set with `SET ... TO ENTRY "program"`.

### `product`

**In plain words:** Tells you the unit that you get when you multiply two units. Use it to build a new unit, for example force times length gives energy.

- **Call:** `rm_unitsglue_product` with `UNIT-A` and a second unit by reference, the unit for the result and the detail.
- **Inputs:** two units that are not affine (not `degC` and not `degF`).
- **Result:** The new unit.

### `quotient`

**In plain words:** Tells you the unit that you get when you divide one unit by another. Use it for rates, for example metres divided by seconds gives a speed.

- **Call:** `rm_unitsglue_quotient`, with the same arguments as `product`.
- **Inputs:** two units that are not affine (not `degC` and not `degF`).
- **Result:** The new unit.

### `power`

**In plain words:** Tells you the unit that you get when you multiply a unit by itself several times. Use it for area (length squared) or volume (length cubed).

- **Call:** `rm_unitsglue_power` with a unit by reference, the exponent `BY VALUE` as `BINARY-LONG`, the result unit and the detail.
- **Inputs:** a unit that is not affine, and a whole number, positive, zero or negative.
- **Result:** The new unit.

### `root`

**In plain words:** Tells you the unit whose power is the unit that you give. Use it to go back from an area unit to a length unit.

- **Call:** `rm_unitsglue_root` with a unit by reference, the root `BY VALUE` as `BINARY-LONG`, the result unit and the detail.
- **Inputs:** a unit that is not affine, and a whole number of 1 or more.
- **Result:** The new unit.

### `find_unit`

**In plain words:** Finds the unit for one symbol, for example `km` or `psi`. Use it when you have a name from the user and you need the unit.

- **Call:** `rm_unitsglue_find_unit` with the symbol and its length in bytes, the result unit and the detail.
- **Inputs:** the text of one unit symbol, with an SI prefix or without. Capital letters count.
- **Result:** The unit.

### `find_prefix`

**In plain words:** Finds an SI prefix by its symbol, for example `k` or `m`. Use it when you need the power of ten and the name of the prefix.

- **Call:** `rm_unitsglue_find_prefix` with the symbol and its length in bytes, a result prefix and the detail.
- **Inputs:** the prefix symbol as text.
- **Result:** The prefix, with its symbol, name and power of ten.

### `parse_unit`

**In plain words:** Reads a unit written as text, for example `kg*m/s^2` or `lbf/in^2`, and gives you the unit. Use it when a person types the unit.

- **Call:** `rm_unitsglue_parse_unit` with the text and its length in bytes, the result unit and the detail.
- **Inputs:** unit text. It can use `*`, `/`, `^` with a whole-number exponent up to 99, spaces, and up to 8 levels of brackets.
- **Result:** The unit.

### `convert`

**In plain words:** Changes a number from one unit to another unit of the same kind. Use it for a single value, for example feet to metres or Fahrenheit to Celsius.

- **Call:** `rm_unitsglue_convert` with the value `BY VALUE` as `COMP-2`, the two units, the result `COMP-2` and the detail. The ending `_f32` uses `COMP-1`.
- **Inputs:** a finite number, and two units with the same dimension.
- **Result:** The value in the second unit.

### `convert_exact`

**In plain words:** Changes a number from one unit to another with no rounding error. Use it when you need the exact fraction as the answer.

- **Call:** `rm_unitsglue_convert_exact` with the fraction (`RATIONAL`), the two units, the result fraction and the detail.
- **Inputs:** a rational number, and two units with the same dimension, with no difference in the power of pi.
- **Result:** The value in the second unit, as an exact fraction.

### `convert_text`

**In plain words:** Changes a number from one unit text to another. Use it when both units come as text from a person, for example `"m"` and `"km"`.

- **Call:** `rm_unitsglue_convert_text` as in the example above.
- **Inputs:** a finite number, and two unit texts with their lengths in bytes.
- **Result:** The value in the second unit.

### `factor_value`

**In plain words:** Gives you the number that you multiply by to change a unit to its SI unit. Use it when you want to show the scale of a unit, for example 0.0254 for the inch.

- **Call:** `rm_unitsglue_factor_value` with a unit, a result `COMP-2` and the detail.
- **Inputs:** a unit.
- **Result:** The factor as a number.

### `conversion`

**In plain words:** Tells you the exact rule to change one unit to another. Use it when you want to see the factor and the zero point, and not change a value yet.

- **Call:** `rm_unitsglue_conversion` with the two units, a result conversion and the detail.
- **Inputs:** two units with the same dimension. Affine units are allowed.
- **Result:** The rule: a factor, a zero point and a power of pi.

### `format_base`

**In plain words:** Writes a dimension as text in SI base units, for example `kg*m^-1*s^-2` for pressure. Use it to show a person what a unit is made of.

- **Call:** `rm_unitsglue_format_base` with the seven exponents (`UA-EXPONENT`), a buffer of bytes, its size, the length written and the detail.
- **Inputs:** a dimension, and a buffer that you own, long enough for the text.
- **Result:** The text, in the buffer, with its length. A dimension with no exponents gives `1`.

### `symbol_of`

**In plain words:** Gives you the symbol of a unit from the table. Use it to find the name that you show for a unit that you computed.

- **Call:** `rm_unitsglue_symbol_of` with a unit, `TEXT-OUT` and the detail.
- **Inputs:** a unit.
- **Result:** The symbol, for example `L` for the litre, as an address and a length in `TEXT-OUT`.

### `arguments`

**In plain words:** Lists the arguments of one function of another ricemath library, with the unit that its spec states for each. Use it to know which units that function expects.

- **Call:** `rm_unitsglue_arguments` with the three texts (package, function, variant) and their lengths, a buffer for the rows, its size, the row count and the detail.
- **Inputs:** the package name, the function name and the variant, for example `si` or `ip`. Capital letters and spaces count.
- **Result:** The list of arguments of that function and variant.

### `find_argument`

**In plain words:** Finds one argument of a function of another ricemath library by its name. Use it when you need the unit of one input.

- **Call:** `rm_unitsglue_find_argument` with the three texts, the argument name, a result row and the detail.
- **Inputs:** package, function and variant as for `arguments`, and the argument name.
- **Result:** The argument, with its stated unit.

### `check_argument`

**In plain words:** Tells you if the unit of your value fits an argument, and how to convert it. Use it before you pass a value to a function of another library.

- **Call:** `rm_unitsglue_check_argument` with one argument row, your unit, a result conversion and the detail.
- **Inputs:** one argument from `arguments` or `find_argument`, and the unit of your value.
- **Result:** The exact rule to change your unit to the unit of the argument.

Two more functions help you: `rm_unitsglue_error_kind` and `rm_unitsglue_error_kind_name` (see the errors above), and `rm_unitsglue_version`, which returns the version of the library as text that ends with a zero byte.

## Release notes

Newest first. These are the changes that a COBOL user can see.

- **Not released yet.** The COBOL files exist in the repository. Build them from a checkout. They call the same functions as the C library: 17 functions and the helpers above.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-units-glue/issues).

## Technical notes

- The source folder is https://github.com/ricemath/ricemath-units-glue/tree/main/cobol .
- The layouts of `RMGLUE.cpy` follow the header `ricemath_unitsglue.h` of the folder `capi/include`. A 128-bit number is a pair of 64-bit numbers: low half unsigned, high half signed.
- The tests replay the `convert_text` rows of the fixture files and compare other functions with the C library, with GnuCOBOL.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

