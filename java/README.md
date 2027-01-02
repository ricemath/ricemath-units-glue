# Java: com.ricemath.unitsglue

**Languages:** [Rust](https://github.com/ricemath/ricemath-units-glue/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-units-glue/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-units-glue/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-units-glue/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-units-glue/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-units-glue/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-units-glue/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-units-glue/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-units-glue/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-units-glue/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-units-glue/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-units-glue/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-units-glue/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-units-glue/blob/main/blood/README.md)

Convert engineering values between units. Read unit expressions such as `kg*m/s^2`.
Check that a value has the units a function expects. Incompatible dimensions raise an exception.
The package uses the C library through Java's Foreign Function and Memory API. It has no third-party dependency.

## Install

Use a 64-bit JDK 22 or later.

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-units-glue</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle:

```groovy
implementation 'com.ricemath:ricemath-units-glue:0.1.2'
```

If the registry does not have this version, build it from the source. From a copy of this repository (the
[Java source](https://github.com/ricemath/ricemath-units-glue/tree/main/java) is in `java/`), run these steps:

```sh
cargo build --release -p ricemath-units-glue-capi
mkdir -p target/java
javac --release 22 -Xlint:all -Werror -d target/java java/src/main/java/com/ricemath/unitsglue/*.java
jar --create --file target/unitsglue.jar -C target/java com/ricemath/unitsglue
```

Put `target/unitsglue.jar` on the class path of your program. Set the system property
`-Dricemath.units-glue.lib=` to the full path of the C library in `target/release/`.

Platforms in the jar (`native/<os>-<arch>/<file>`): linux-x86_64, linux-aarch64, macos-x86_64,
macos-aarch64 and windows-x86_64. On another platform the loader error names the platform and the
property `ricemath.units-glue.lib`; set that property to the path of a C library that you built.

The native file is `libricemath_units_glue_capi.so` on Linux,
`libricemath_units_glue_capi.dylib` on macOS, or `ricemath_units_glue_capi.dll` on Windows.
The JDK and the native file must use the same CPU architecture.

The loader tries these locations in order:

1. The file named by `-Dricemath.units-glue.lib=/absolute/path/to/library`.
2. The file named by `RICEMATH_UNITS_GLUE_LIB`.
3. The jar resource `/com/ricemath/unitsglue/native/` followed by the native file name.
4. The system loader path, then `java.library.path`.

An unavailable location falls through to the next location. If all fail, the error names
the expected file and the system property. A jar resource is extracted to a temporary file
for the system loader. The process keeps the library loaded until it exits.
Enable native access with `--enable-native-access=ALL-UNNAMED` when you run your program.

## Example and errors

Save this complete program as `Example.java`:

```java
import com.ricemath.unitsglue.UnitsGlue;
import com.ricemath.unitsglue.UnitsGlueException;
import java.util.Locale;

/** Convert a length and a temperature, then handle an incompatible unit. */
public final class Example {
    private Example() { }

    /** Run the example.
     * @param args unused
     */
    public static void main(String[] args) {
        System.out.printf(Locale.ROOT, "3 ft in m: %.4f%n", UnitsGlue.convertText(3.0, "ft", "m"));
        System.out.printf(Locale.ROOT, "32 degF in degC: %.0f%n", UnitsGlue.convertText(32.0, "degF", "degC"));
        try {
            UnitsGlue.convertText(1.0, "m", "kg");
        } catch (UnitsGlueException error) {
            System.out.println("Error: " + error.kind());
        }
    }
}
```

Compile and run it on Linux. Change the native file name for your platform.

```sh
javac --release 22 -cp target/unitsglue.jar -d target/java Example.java
java --enable-native-access=ALL-UNNAMED -Dricemath.units-glue.lib="$PWD/target/release/libricemath_units_glue_capi.so" -cp target/unitsglue.jar:target/java Example
```

Output:

```text
3 ft in m: 0.9144
32 degF in degC: 0
Error: DIMENSION_MISMATCH
```

Every rejected C call throws `UnitsGlueException`, an unchecked exception.
Use `error.kind()` for its `Kind` enum and `error.detail()` for the copied C fields:
`code`, `set`, `expected`, `found`, `index`, `expectedValue`, `foundValue`, `field` and `reason`.
The message includes the kind and fields. `set` is a presence mask:
1 means expected, 2 found, 4 index, 8 expectedValue, and 16 foundValue.
Counts and indices are unsigned C 64-bit values stored as Java `long` bits.
Use `Long.toUnsignedString` to display them. Text positions are UTF-8 byte positions.
A failure leaves the process usable; it does not return a numeric status to your program.

## Values and precision

`Unit`, `UnitF32`, `Dimension`, `Rational`, `Conversion`, `Prefix`, `Argument`
and `ArgumentF32` are immutable records nested in `UnitsGlue`.
A `Rational` holds `BigInteger` numerator and denominator values that fit signed 128-bit integers.
Dimensions use the order kg, m, s, A, K, mol, cd. Units retain exact fractions and a power of pi.
Use the records returned by the library when you pass units to an operation.
Use `convertText` for absolute temperatures. The C boundary rejects an affine unit record
when it is passed back as a unit or argument parameter. Temperature difference units,
such as `delta_degC`, work with record operations.

Methods with `double` and `Unit` parameters use double precision.
Overloads with `float` and `UnitF32` parameters use single precision.
When input types cannot distinguish the overload, the single precision name ends in `F32`:
`findUnitF32`, `parseUnitF32`, `findPrefixF32`, `formatBaseF32`, `argumentsF32`, and `findArgumentF32`.
`findPrefixF32` and `formatBaseF32` return the same kinds of Java values as their double precision forms.
Each call uses a confined arena and returns Java-owned values. Calls may run on multiple threads.

## Functions

Not in this language: converter

The C header has no prepared-converter export. Use `convert` repeatedly for a fixed pair of units.
Every function in the C header has a Java method. The bulk functions `callBatch`, `bulkFind` and `bulkShape` make one call of the C library for a whole column.
The header has no callback or solve function, so this API takes no callbacks.
It has no C slice function; `convertSlice` accepts `double[]` or `float[]` and uses checked scalar calls.

### `callBatch`

`callBatch(int function, double[][] inputs, double[][] outputs, int[] status)` runs a bulk function on a column with one call of the C library. The number of rows is `status.length`; an input of length 1 is used for every row. A bad row is NaN in each result with its code in `status`. It returns 0, or a negative code of the C call (-4 for a column of a wrong length). `bulkFind(name)` gives the function id (-1 if unknown); `bulkShape(id)` gives inputs + 256 * results.

```java
int id = UnitsGlue.bulkFind("convert");
double[] out = new double[3]; int[] status = new int[3];
UnitsGlue.callBatch(id, new double[][]{{1, 2, Double.NaN}, {ft}, {m}}, new double[][]{out}, status);
```

### `bulkFind`

Find the id of a bulk function from its name. See `callBatch`.

### `bulkShape`

Give the number of inputs plus 256 times the number of results of a bulk function. See `callBatch`.

### `product`

**In plain words:** Tells you the unit that you get when you multiply two units. Use it to build a new unit, for example force times length gives energy.
- **Inputs:** `a` and `b`: two units that are not affine (not `degC` and not `degF`). Use a temperature difference unit when you need a temperature.
- **Result:** The new unit.
- **It fails when:** `a` or `b` is an affine unit, a dimension exponent does not fit a 32-bit whole number, the factor is too large, or the power of pi is outside -4 to 4.

### `quotient`

**In plain words:** Tells you the unit that you get when you divide one unit by another. Use it for rates, for example metres divided by seconds gives a speed.
- **Inputs:** `a` and `b`: two units that are not affine (not `degC` and not `degF`).
- **Result:** The new unit.
- **It fails when:** `a` or `b` is an affine unit, a dimension exponent does not fit a 32-bit whole number, the factor is too large, or the power of pi is outside -4 to 4.

### `power`

**In plain words:** Tells you the unit that you get when you multiply a unit by itself several times. Use it for area (length squared) or volume (length cubed).
- **Inputs:** `u`: a unit that is not affine. `k`: a whole number, positive, zero or negative. The result must stay inside the limits of the exponents.
- **Result:** The new unit.
- **It fails when:** `u` is an affine unit, the exponent of a dimension does not fit a 32-bit whole number, the factor is too large, or the power of pi is outside -4 to 4.

### `root`

**In plain words:** Tells you the unit whose power is the unit that you give. Use it to go back from an area unit to a length unit.
- **Inputs:** `u`: a unit that is not affine. `n`: a whole number of 1 or more.
- **Result:** The new unit.
- **It fails when:** `u` is an affine unit, `n` is less than 1, or the root is not exact: an exponent or the power of pi is not a multiple of `n`, or the factor has no exact root.

### `findUnit`

**In plain words:** Finds the unit for one symbol, for example `km` or `psi`. Use it when you have a name from the user and you need the unit.
- **Inputs:** `symbol`: text of one unit symbol, with an SI prefix or without. Capital letters count.
- **Result:** The unit.
- **It fails when:** the symbol is empty or unknown, a prefix stands before a unit that takes no prefix (for example `kft`), or the factor of the prefixed unit is too large.

### `findPrefix`

**In plain words:** Finds an SI prefix by its symbol, for example `k` or `m`. Use it when you need the power of ten and the name of the prefix.
- **Inputs:** `symbol`: the prefix symbol as text. It must match the whole symbol.
- **Result:** The prefix, with its symbol, name and power of ten.
- **It fails when:** the symbol is not in the prefix table, or it is empty.

### `parseUnit`

**In plain words:** Reads a unit written as text, for example `kg*m/s^2` or `lbf/in^2`, and gives you the unit. Use it when a person types the unit.
- **Inputs:** `text`: unit text. It can use `*`, `/`, `^` with a whole-number exponent up to 99, spaces, and up to 8 levels of brackets.
- **Result:** The unit.
- **It fails when:** the text breaks the rules of unit text, a symbol is unknown, a prefix is not allowed, `degC` or `degF` is part of a longer formula, or the exact value is too large.

### `convert`

**In plain words:** Changes a number from one unit to another unit of the same kind. Use it for a single value, for example feet to metres or Fahrenheit to Celsius.
- **Inputs:** `value`: a finite number (`f32` or `f64`). `from` and `to`: units with the same dimension.
- **Result:** The value in the unit `to`.
- **It fails when:** `value` is not a finite number, the dimensions of `from` and `to` differ, or the factor or the result is too large or too small for the number type.

### `convertExact`

**In plain words:** Changes a number from one unit to another with no rounding error. Use it when you need the exact fraction as the answer.
- **Inputs:** `value`: a rational number. `from` and `to`: units with the same dimension, with no difference in the power of pi.
- **Result:** The value in the unit `to`, as an exact fraction.
- **It fails when:** the dimensions differ, a step needs a number that is too large, or the conversion includes pi (for example from degrees to radians), which is not a fraction.

### `convertText`

**In plain words:** Changes a number from one unit text to another. Use it when both units come as text from a person, for example `"m"` and `"km"`.
- **Inputs:** `value`: a finite number. `from` and `to`: unit text as for `parse_unit`.
- **Result:** The value in the unit `to`.
- **It fails when:** `value` is not finite, either text is not a valid unit, or the conversion fails as for `convert`.

### `convertSlice`

**In plain words:** Converts a whole list of numbers in place. Use it for a column of data. Either all numbers change or none changes.
- **Inputs:** `values`: a list of finite numbers (it can be empty). `from` and `to`: units with the same dimension.
- **Result:** Nothing. The numbers in the list have the new unit.
- **It fails when:** one number is not finite, the dimensions differ, the factor is too large or too small, or one result is not finite. In each case no number changes.

### `factorValue`

**In plain words:** Gives you the number that you multiply by to change a unit to its SI unit. Use it when you want to show the scale of a unit, for example 0.0254 for the inch.
- **Inputs:** `u`: a unit.
- **Result:** The factor as a number (`f32` or `f64`).
- **It fails when:** the factor or the power of pi is outside the range of the number type, or too small to be a normal number (for `f32`, below about 1.18e-38).

### `conversion`

**In plain words:** Tells you the exact rule to change one unit to another. Use it when you want to see the factor and the zero point, and not change a value yet.
- **Inputs:** `from` and `to`: units with the same dimension. Affine units are allowed.
- **Result:** The rule: a factor, a zero point and a power of pi.
- **It fails when:** the dimensions differ, a part is too large, or the powers of pi differ and one unit is affine.

### `formatBase`

**In plain words:** Writes a dimension as text in SI base units, for example `kg*m^-1*s^-2` for pressure. Use it to show a person what a unit is made of.
- **Inputs:** `d`: a dimension. `buf`: a list of bytes that you own, long enough for the text.
- **Result:** The text, a part of `buf`. A dimension with no exponents gives `1`.
- **It fails when:** `buf` is too short for the text.

Java inputs: a `Dimension` and a nonnegative byte capacity. The result is a `String`.

### `symbolOf`

**In plain words:** Gives you the symbol of a unit from the table. Use it to find the name that you show for a unit that you computed.
- **Inputs:** `u`: a unit.
- **Result:** The symbol, for example `L` for the litre.
- **It fails when:** no unit in the table is equal to `u`.

### `arguments`

**In plain words:** Lists the arguments of one function of another ricemath library, with the unit that its spec states for each. Use it to know which units that function expects.
- **Inputs:** `krate`: the package name of the library, as text. `function`: the function name. `variant`: the variant, for example `si` or `ip`. Capital letters and spaces count.
- **Result:** The list of arguments of that function and variant.
- **It fails when:** the package, the function or the variant is not in the table. The error names which one.

The result is an immutable `List<Argument>`, or `List<ArgumentF32>` for `argumentsF32`.

### `findArgument`

**In plain words:** Finds one argument of a function of another ricemath library by its name. Use it when you need the unit of one input.
- **Inputs:** `krate`, `function`, `variant`: as for `arguments`. `name`: the argument name.
- **Result:** The argument, with its stated unit.
- **It fails when:** the package, the function or the variant is not in the table, or the function has no argument with that name.

### `checkArgument`

**In plain words:** Tells you if the unit of your value fits an argument, and how to convert it. Use it before you pass a value to a function of another library.
- **Inputs:** `argument`: one argument from `arguments` or `find_argument`. `unit`: the unit of your value.
- **Result:** The exact rule to change your unit to the unit of the argument.
- **It fails when:** the dimensions differ, or a part of the rule is too large.

### `errorKind`

Input: an encoded C error code. Result: the `UnitsGlueException.Kind` enum.

### `errorKindName`

Input: an encoded C error code. Result: its C kind name as a `String`.

### `version`

No inputs. Result: the C library version as a `String`.

### `callBatchStats`

**In plain words:** Converts a whole column and gives a summary of the results, for example the mean, the smallest and the largest value with their rows, the rows below and above limits, a histogram and a summary for each group. The result column need not be stored.

Inputs: as `callBatch`, then a `BulkStatistics` object and the number of the first row. Result: the code of the C call. The statistics are made in the C library; read them with `BulkStatistics.column`.

### `statsMerge`

Inputs: two `BulkStatistics` objects. Result: the code of the C call; the first object holds the merge. `BulkStatistics.merge` gives a new object.

Unavailable: `rm_unitsglue_convert_table` — It gives a record of several results; the single functions that it joins are in this language.

Unavailable: `rm_unitsglue_convert_table_f32` — It gives a record of several results; the single functions that it joins are in this language.

Unavailable: `rm_unitsglue_summary_init` — the statistics are read through the class `BulkStatistics`, not through a method of the same name.

Unavailable: `rm_unitsglue_summary_merge` — the statistics are read through the class `BulkStatistics`, not through a method of the same name.

Unavailable: `rm_unitsglue_summary_count` — the statistics are read through the class `BulkStatistics`, not through a method of the same name.

Unavailable: `rm_unitsglue_summary_failed` — the statistics are read through the class `BulkStatistics`, not through a method of the same name.

Unavailable: `rm_unitsglue_summary_mean` — the statistics are read through the class `BulkStatistics`, not through a method of the same name.

Unavailable: `rm_unitsglue_summary_std_dev` — the statistics are read through the class `BulkStatistics`, not through a method of the same name.

Unavailable: `rm_unitsglue_summary_min` — the statistics are read through the class `BulkStatistics`, not through a method of the same name.

Unavailable: `rm_unitsglue_summary_max` — the statistics are read through the class `BulkStatistics`, not through a method of the same name.

## Release notes

Version 0.1.2 adds Java 22 bindings for all C functions, both floating-point precisions,
exact fractions, error details and atomic array conversion.

Unavailable: `rm_unitsglue_convert_ratio` — the forms of this language come with its own task.

Unavailable: `rm_unitsglue_convert_i64` — the forms of this language come with its own task.

Unavailable: `rm_unitsglue_convert_text_ratio` — the forms of this language come with its own task.

Unavailable: `rm_unitsglue_convert_text_i64` — the forms of this language come with its own task.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
