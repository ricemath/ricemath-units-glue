# Ada library ricemath_units_glue
**Languages:** [Rust](https://github.com/ricemath/ricemath-units-glue/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-units-glue/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-units-glue/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-units-glue/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-units-glue/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-units-glue/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-units-glue/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-units-glue/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-units-glue/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-units-glue/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-units-glue/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-units-glue/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-units-glue/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-units-glue/blob/main/blood/README.md)
## In plain words
Convert a number from one unit to another, such as feet to metres.
Read unit text, combine units, and check argument units. Conversions need matching dimensions.
Use GNAT with Ada 2022 and signed 128-bit integers. No C or Rust library is needed at runtime.
## Install
If the Alire index does not have this version, build it from the source. Use a copy of this repository. In your own crate, run
`alr with ricemath_units_glue --use=<path of the copy>/ada`.
Or use the project file in `ada/` with `gprbuild`, as below.
Add `with "ricemath_units_glue";` to your project file.
From a clone, add `with "path/to/ada/ricemath_units_glue.gpr";` instead.
Build with `gprbuild -P your_project.gpr -XRICEMATH_ADA_OBJ=/absolute/build/path`.
To run the example, use `gprbuild -P ada/examples/example.gpr -XRICEMATH_ADA_OBJ="$PWD/target/ada"`, then `target/ada/examples/units_glue_example`.
## Types and limits
Instantiate Algebra with Float or Long_Float, then pass that instance to each generic package, as below.
Real means that chosen floating type. Use the same instance for all unit values.
A.Rational has Num and positive Den of type A.Int128 (up to 2**127 - 1 in magnitude).
A.Unit holds Dims, Factor, Pi and Offset: SI = (value + Offset) * Factor * pi**Pi.
Dimension holds seven Integer exponents: kg, m, s, A, K, mol, cd.
A.Conversion_Map holds Ratio, Pi and Zero: target = (value - Zero) * Ratio * pi**Pi.
Every procedure returns E: out Error. Use other outputs only when E.Kind = Ok.
Message (E) gives error text. Positions count UTF-8 bytes from zero.
Use delta_degC or delta_degF in compounds; degC and degF must stand alone.
Text holds up to 128 bytes. Floating results can round; exact fractions do not.
Not in this language: converter convert_slice
Loop over C.Convert to convert a list of values.
## Functions
### `Product`
**In plain words:** Tells you the unit that you get when you multiply two units. Use it to build a new unit, for example force times length gives energy.
Call and example: `A.Product (U, V, W, E);`
Parameters, units and result: U, V: A.Unit; W: out A.Unit. Limits and errors: Use linear units. Invalid_Input: affine input; No_Value: overflow or pi limit.
### `Quotient`
**In plain words:** Tells you the unit that you get when you divide one unit by another. Use it for rates, for example metres divided by seconds gives a speed.
Call and example: `A.Quotient (U, V, W, E);`
Parameters, units and result: U, V: A.Unit; W: out A.Unit. Limits and errors: Use linear units. Invalid_Input: affine input; No_Value: overflow or pi limit.
### `power` (Ada `Power_Unit`)
**In plain words:** Tells you the unit that you get when you multiply a unit by itself several times. Use it for area (length squared) or volume (length cubed).
Call and example: `A.Power_Unit (U, 2, W, E);`
Parameters, units and result: U: A.Unit; K: Integer; W: out A.Unit. Limits and errors: Invalid_Input: affine input; No_Value: exponent, factor or pi overflow.
### `Root`
**In plain words:** Tells you the unit whose power is the unit that you give. Use it to go back from an area unit to a length unit.
Call and example: `A.Root (W, 2, U, E);`
Parameters, units and result: W: A.Unit; N: Integer; U: out A.Unit. Limits and errors: N >= 1. Invalid_Input: affine input or an inexact root; No_Value: overflow.
### `Factor_Value`
**In plain words:** Gives you the number that you multiply by to change a unit to its SI unit. Use it when you want to show the scale of a unit, for example 0.0254 for the inch.
Call and example: `A.Factor_Value (U, Y, E);`
Parameters, units and result: U: A.Unit; Y: out Real, SI scale per input unit. Limits and errors: No_Value: pi outside -4 to 4, or scale outside the normal range of Real.
### `Conversion`
**In plain words:** Tells you the exact rule to change one unit to another. Use it when you want to see the factor and the zero point, and not change a value yet.
Call and example: `A.Conversion (U, V, Map, E);`
Parameters, units and result: U, V: A.Unit; Map: out A.Conversion_Map, from U to V. Limits and errors: Dimension_Mismatch: different dimensions; No_Value: overflow or affine pi map.
### `Convert_Exact`
**In plain words:** Changes a number from one unit to another with no rounding error. Use it when you need the exact fraction as the answer.
Call and example: `C.Convert_Exact ((1, 1), U, V, R, E);`
Parameters, units and result: Value: A.Rational in U; U, V: A.Unit; R: out A.Rational in V. Limits and errors: Dimension_Mismatch: different dimensions; No_Value: overflow or nonzero pi power.
### `Convert`
**In plain words:** Changes a number from one unit to another unit of the same kind. Use it for a single value, for example feet to metres or Fahrenheit to Celsius.
Call and example: `C.Convert (1.0, U, V, Y, E);`
Parameters, units and result: Value: Real in U; U, V: A.Unit; Y: out Real in V. Limits and errors: Invalid_Input: nonfinite value; Dimension_Mismatch; No_Value: bad map or nonfinite result.
### `Find_Unit`
**In plain words:** Finds the unit for one symbol, for example `km` or `psi`. Use it when you have a name from the user and you need the unit.
Call and example: `L.Find_Unit ("ft", U, E);`
Parameters, units and result: Symbol: String; U: out A.Unit with its SI mapping. Limits and errors: Case counts. Unknown_Unit, Prefix_Not_Allowed or No_Value on factor overflow.
### `Find_Prefix`
**In plain words:** Finds an SI prefix by its symbol, for example `k` or `m`. Use it when you need the power of ten and the name of the prefix.
Call and example: `L.Find_Prefix ("k", Prefix, E);`
Parameters, units and result: Symbol: String; Prefix: out L.Prefix (name, symbol, decimal exponent). Limits and errors: Unknown_Unit: unknown or empty symbol. No physical units.
### `Parse_Unit`
**In plain words:** Reads a unit written as text, for example `kg*m/s^2` or `lbf/in^2`, and gives you the unit. Use it when a person types the unit.
Call and example: `P.Parse_Unit ("kg*m/s^2", U, E);`
Parameters, units and result: Text: String; U: out A.Unit with its SI mapping. Limits and errors: Exponent magnitude <= 99; nesting <= 8. Syntax, Unknown_Unit, Prefix_Not_Allowed, Affine_In_Compound or No_Value.
### `Convert_Text`
**In plain words:** Changes a number from one unit text to another. Use it when both units come as text from a person, for example `"m"` and `"km"`.
Call and example: `P.Convert_Text (32.0, "degF", "degC", Y, E);`
Parameters, units and result: Value: Real in From; From, To: String; Y: out Real in To. Limits and errors: Invalid_Input: nonfinite value; parser errors, Dimension_Mismatch or No_Value.
### `Format_Base`
**In plain words:** Writes a dimension as text in SI base units, for example `kg*m^-1*s^-2` for pressure. Use it to show a person what a unit is made of.
Call and example: `F.Format_Base (U.Dims, Buf, Last, E);`
Parameters, units and result: D: Dimension; Buf: in out String; Last: out Natural, final character index. Limits and errors: SI base symbols. Invalid_Input: buffer too short; buffer stays unchanged.
### `Symbol_Of`
**In plain words:** Gives you the symbol of a unit from the table. Use it to find the name that you show for a unit that you computed.
Call and example: `F.Symbol_Of (U, Symbol, E);`
Parameters, units and result: U: A.Unit; Symbol: out Text. Read it with Image (Symbol). Limits and errors: Invalid_Input: no equal table unit. The first equal SI mapping wins.
### `Arguments`
**In plain words:** Lists the arguments of one function of another ricemath library, with the unit that its spec states for each. Use it to know which units that function expects.
Call and example: `S.Arguments ("ricemath-psychro", "calc_from_rel_hum", "si", First, Last, E);`
Parameters, units and result: Krate, Func, Variant: String; First, Last: out Natural, inclusive S.Data.Table indices. Limits and errors: Case counts. Invalid_Input: unknown krate, function or variant. Rows state the units.
### `Find_Argument`
**In plain words:** Finds one argument of a function of another ricemath library by its name. Use it when you need the unit of one input.
Call and example: `S.Find_Argument ("ricemath-psychro", "calc_from_rel_hum", "si", "t_dry_bulb", Index, E);`
Parameters, units and result: Krate, Func, Variant, Name: String; Index: out Natural in S.Data.Table. Limits and errors: Invalid_Input: unknown krate, function, variant or name. Row.Value is the stated unit.
### `Check_Argument`
**In plain words:** Tells you if the unit of your value fits an argument, and how to convert it. Use it before you pass a value to a function of another library.
Call and example: `S.Check_Argument (S.Data.Table (First), U, Map, E);`
Parameters, units and result: Arg: S.Argument; U: A.Unit; Map: out A.Conversion_Map, caller to stated units. Limits and errors: Dimension_Mismatch: wrong dimension; No_Value: overflow or affine pi map.
### `Exact_Conversion`
A.Exact_Conversion is the same operation as C.Convert_Exact above.
Example and call: `A.Exact_Conversion ((1, 1), U, V, R, E);` uses the same types, units and errors.
## Text and error helpers
### `To_Text`
Example and call: `To_Text ("ft")`. String to Text; at most 128 bytes; a longer input violates its precondition (Assertion_Error with checks). No units.
### `Image`
Example and call: `Image (To_Text ("ft"))`. Text to String; no units or errors.
### `Message`
Example and call: `Message (E)`. Error to String; Ok gives empty text; no units or errors.
### `Invalid`
Example and call: `Invalid ("value", "must be finite")`. Two String inputs to Error; each at most 128 bytes; Assertion_Error if longer with checks; no units.
### `Too_Large`
Example and call: `Too_Large`. No inputs; returns the No_Value error for exact overflow; no units.
### `Not_Finite`
Example and call: `Not_Finite`. No inputs; returns the No_Value error for a bad floating result; no units.
## Float helpers
Float_Ops is generic over Real. These numerical helpers have no physical units.
Instantiate `package Ops is new Ricemath_Units_Glue.Float_Ops (Long_Float);`.
### `Epsilon`
Example and call: `Ops.Epsilon`. No inputs; returns Real machine epsilon. No physical units. No status error.
### `Tiny`
Example and call: `Ops.Tiny`. No inputs; returns the smallest normal Real. No physical units. No status error.
### `From_Long`
Example and call: `Ops.From_Long (1.0)`. Long_Float to Real; Constraint_Error if out of range. No physical units. No status error.
### `To_Long`
Example and call: `Ops.To_Long (1.0)`. Real to Long_Float; Constraint_Error if out of range. No physical units. No status error.
### `From_Mantissa`
Example and call: `Ops.From_Mantissa (1)`. Interfaces.Unsigned_64 to Real; rounds the value. No physical units. No status error.
### `Abs_Of`
Example and call: `Ops.Abs_Of (-1.0)`. Real to its absolute Real value. No physical units. No status error.
### `Ldexp`
Example and call: `Ops.Ldexp (1.0, 2)`. Real and Integer to Real scaled by 2**E; Constraint_Error can report overflow. No physical units. No status error.
### `Is_Finite`
Example and call: `Ops.Is_Finite (1.0)`. Real to Boolean; rejects infinity and NaN. No physical units. No status error.
### `Pi_Power`
Example and call: `Ops.Pi_Power (1, Y)`. Integer and out Real to Boolean; false outside -8 to 8. No physical units. No status error.
## Checked example
<!-- ada-example-source -->
```ada
with Ada.Text_IO; use Ada.Text_IO;
with Ricemath_Units_Glue; use Ricemath_Units_Glue;
with Ricemath_Units_Glue.Algebra, Ricemath_Units_Glue.Lookup;
with Ricemath_Units_Glue.Convert, Ricemath_Units_Glue.Parse;
with Ricemath_Units_Glue.Format, Ricemath_Units_Glue.Signature;
procedure Units_Glue_Example is
   package A is new Ricemath_Units_Glue.Algebra (Long_Float);
   use type A.Int128;
   package L is new Ricemath_Units_Glue.Lookup (A);
   package C is new Ricemath_Units_Glue.Convert (A);
   package P is new Ricemath_Units_Glue.Parse (A);
   package F is new Ricemath_Units_Glue.Format (A);
   package S is new Ricemath_Units_Glue.Signature (A);
   U, V, W : A.Unit;
   E : Error;
   R : A.Rational;
   Map : A.Conversion_Map;
   Y : Long_Float;
   Buf : String (1 .. 64);
   Last, First : Natural;
   procedure Check is
   begin
      if E.Kind /= Ok then
         raise Program_Error with Message (E);
      end if;
   end Check;
begin
   L.Find_Unit ("ft", U, E); Check;
   L.Find_Unit ("m", V, E); Check;
   C.Convert_Exact ((1, 1), U, V, R, E); Check;
   Put_Line ("Foot in metres:" & R.Num'Image & "/" & R.Den'Image);
   P.Convert_Text (32.0, "degF", "degC", Y, E); Check;
   Put_Line ("Freezing is zero Celsius: " & Boolean'Image (Y = 0.0));
   P.Parse_Unit ("kg*m/s^2", W, E); Check;
   F.Format_Base (W.Dims, Buf, Last, E); Check;
   Put_Line ("Force: " & Buf (1 .. Last));
   S.Arguments ("ricemath-psychro", "calc_from_rel_hum", "si", First, Last, E); Check;
   S.Check_Argument (S.Data.Table (First), S.Data.Table (First).Value, Map, E); Check;
   Put_Line ("Argument map is identity: " & Boolean'Image (Map.Ratio.Num = Map.Ratio.Den));
   C.Convert (1.0, U, W, Y, E);
   Put_Line ("Error: " & Status_Kind'Image (E.Kind));
end Units_Glue_Example;
```
<!-- ada-example-output -->
```text
Foot in metres: 381/ 1250
Freezing is zero Celsius: TRUE
Force: kg*m*s^-2
Argument map is identity: TRUE
Error: DIMENSION_MISMATCH
```
## Release notes
Version 0.1.1 provides the native Ada scalar API, parser and argument checks.
See the [release notes](https://github.com/ricemath/ricemath-units-glue/blob/main/CHANGELOG.md).
## Bulk and table functions
Instantiate `Ricemath_Units_Glue.Bulk (A)` as B and `Ricemath_Units_Glue.Whole_Task (A)` as W. Both use the same Algebra instance A as scalar calls. Arrays and records belong to the caller; no C library is needed.

### `Bulk_Find`
**In plain words:** Finds the id of convert, convert_u or factor_value.
Call and example: `Id := B.Bulk_Find ("convert");`
Parameters, units, limits and errors: Names are case sensitive; an unknown name gives -1. No physical units.

### `Bulk_Shape`
**In plain words:** Gives the input and output column counts for a bulk function.
Call and example: `Shape := B.Bulk_Shape (Id);`
Parameters, units, limits and errors: The value is inputs + 256 * outputs; an unknown id gives -1. No physical units.

### `Call_Batch`
**In plain words:** Converts many rows in one call, with one status per row.
Call and example: `B.Call_Batch (Id, Rows, Inputs, Outputs, Row_Status, Code);`
Parameters, units, limits and errors: Inputs have one broadcast value or Rows values. Unit inputs are zero-based indices in Lookup.Units. Results have the target units. Negative codes are call errors; row codes are 0 success, 1 invalid input, 2 dimension mismatch, 3 no value, 4 bad unit index, 5 other error. Failed rows contain NaN. Call errors leave outputs unchanged.

### `Call_Batch_Stats`
**In plain words:** Converts a whole column and gives a summary of the results, for example the mean, the smallest and the largest value with their rows, the rows below and above limits, a histogram and a summary for each group. The result column need not be stored.
Call and example: `B.Call_Batch_Stats (Id, Rows, Inputs, Outputs, Row_Status, First_Row, Stats, Code);`
Parameters, units, limits and errors: Units are those of Call_Batch. Null output columns and row status omit those results. Each statistics column may be null. First_Row is the absolute zero-based row number. Statistics discriminants give the number of limits, histogram bins and groups; zero omits that part. Group_Ids has one zero-based group per absolute row. Histogram bins include the lower edge and exclude the upper edge. Invalid parts give -7 before any output changes. Statistics describe computed results, not input uncertainty.

### `Summary_Init`
**In plain words:** Clears counts and values so a summary can be reused.
Call and example: `B.Summary_Init (S);`
Parameters, units, limits and errors: No errors; no physical units. A new Summary is already empty.

### `Summary_Count`
**In plain words:** Counts the successful rows in a summary.
Call and example: `Count := B.Summary_Count (S);`
Parameters, units, limits and errors: No errors; the result is a dimensionless row count.

### `Summary_Failed`
**In plain words:** Counts the failed rows excluded from the other statistics.
Call and example: `Count := B.Summary_Failed (S);`
Parameters, units, limits and errors: No errors; the result is a dimensionless row count.

### `Summary_Mean`
**In plain words:** Gives the mean of successful result values.
Call and example: `B.Summary_Mean (S, Value, E);`
Parameters, units, limits and errors: Value has the result units. An empty summary gives No_Value.

### `Summary_Std_Dev`
**In plain words:** Gives the sample standard deviation of successful results.
Call and example: `B.Summary_Std_Dev (S, Value, E);`
Parameters, units, limits and errors: Value has the result units. Fewer than two good rows give No_Value. This is the spread of results, not propagated input uncertainty.

### `Summary_Min`
**In plain words:** Gives the smallest result and its absolute row number.
Call and example: `B.Summary_Min (S, Row, Value, E);`
Parameters, units, limits and errors: Value has the result units; Row is dimensionless and zero based. An empty summary gives No_Value. Updates retain the first tied row; merges choose the smaller tied row number.

### `Summary_Max`
**In plain words:** Gives the largest result and its absolute row number.
Call and example: `B.Summary_Max (S, Row, Value, E);`
Parameters, units, limits and errors: Value has the result units; Row is dimensionless and zero based. An empty summary gives No_Value. Updates retain the first tied row; merges choose the smaller tied row number.

### `Summary_Merge`
**In plain words:** Joins two independently accumulated summaries.
Call and example: `B.Summary_Merge (Into, Other);`
Parameters, units, limits and errors: Both summaries must describe the same result units. There is no error result. Counts and extremes stay exact; final mean and deviation bits may differ from one sequential pass.

### `Stats_Merge`
**In plain words:** Joins statistics for matching result columns.
Call and example: `B.Stats_Merge (Into, Other, Code);`
Parameters, units, limits and errors: Use the same result units, threshold values, histogram edges and group counts. A mismatch gives -7 and leaves Into unchanged; success gives 0.

### `Convert_Table`
**In plain words:** Changes a table of values, each with its own unit text, to one target unit in one call.
Call and example: `W.Convert_Table (Input, From_Units, "m", Output, Row_Errors, Summary, E);`
Parameters, units, limits and errors: Input values use each From_Units text; Output uses the target unit. Table_Summary holds Converted, Failed, zero-based First_Failed with Has_First_Failed, and target Dims. A bad row has NaN and its error, while other rows continue. Length or target parse errors leave outputs unchanged. Empty tables are valid.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
