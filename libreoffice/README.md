# UNITSGLUE, for LibreOffice Calc

This extension adds unit-conversion functions to LibreOffice Calc, the free spreadsheet. It calls the
C library of this repository (`capi/`) through Python. You give a number and two units, and you get
the number in the second unit. A conversion that makes no sense, for example feet into kilograms,
shows a text that starts with `#` in the cell.

The extension is not in an extension store. You build it from a checkout of the repository.

## Build

```
cargo build --release -p ricemath-units-glue-capi
python3 tools/build_oxt.py target/unitsglue.oxt --lib linux-x86_64=target/release/libricemath_units_glue_capi.so
```

The file for each platform goes in `lib/<platform>/` inside the extension (`linux-x86_64`,
`linux-arm64`, `macos-x86_64`, `macos-arm64`, `windows-x86_64`). Give one `--lib PLATFORM=FILE` for
each platform that you have. The build names the platforms that are missing. Two builds from the same
files give the same bytes. The extension needs Python 3.8 or later (the Python of LibreOffice) and no
other package.

## Install

In Calc, open **Tools > Extension Manager**, press **Add**, and choose the `.oxt` file. Restart Calc.
From a shell you can use `unopkg add unitsglue.oxt`.

## Example

Type `=UNITSGLUE_CONVERT_TEXT(1;"psi";"Pa")` in a cell. The cell shows 6894.75729316836.

In a flat file (`.fods`) the formula has the internal name in upper case:
`of:=COM.RICEMATH.UNITSGLUE.ADDIN.CONVERTTEXT(1;"psi";"Pa")`. The display name works only for a
person who types it.

## Input and output

- A unit is a text (`"m/s"`) or a range of 13 cells, as a function of this extension returned it.
- A function that returns an array gives a range of cells; select the cells and enter it as an array
  formula, or use `INDEX` to take one cell. Exact integers come as digit text.
- An argument that is left out comes as an error text that names the argument.
- The C functions that take a unit as a range or as a function result refuse the affine units
  `degC` and `degF`. Use `UNITSGLUE_CONVERT_TEXT` for a temperature.

## Errors

LibreOffice shows only a number code when an add-in raises an exception. So a failure of the library
is a text in the cell. It starts with `#`, gives the error kind and names the argument, for example
`#INVALID_INPUT: value` or `#UNKNOWN_UNIT`. A function that returns an array shows the text in its
first cell.

## Functions

<!-- functions:begin -->
| Function | Arguments | What it does |
|---|---|---|
| `UNITSGLUE_PRODUCT` | a, b | Multiply two linear units. |
| `UNITSGLUE_QUOTIENT` | a, b | Divide two linear units. |
| `UNITSGLUE_POWER` | u, k | Raise a linear unit to an integer power. |
| `UNITSGLUE_ROOT` | u, n | Take an exact integer root of a linear unit. |
| `UNITSGLUE_FACTOR_VALUE` | u | Evaluate a linear unit factor. |
| `UNITSGLUE_CONVERSION` | from, to | Find the exact conversion map. |
| `UNITSGLUE_CONVERT` | value, from, to | Convert a finite value between units. |
| `UNITSGLUE_CONVERT_EXACT` | value, from, to | Convert an exact rational value. |
| `UNITSGLUE_FORMAT_BASE` | d, buf | Format a dimension in SI base units. |
| `UNITSGLUE_SYMBOL_OF` | u | Find the first matching table symbol. |
| `UNITSGLUE_FIND_UNIT` | symbol | Look up a case-sensitive unit symbol. |
| `UNITSGLUE_FIND_PREFIX` | symbol | Look up a case-sensitive SI prefix. |
| `UNITSGLUE_PARSE_UNIT` | text | Parse a unit expression. |
| `UNITSGLUE_CONVERT_TEXT` | value, from, to | Convert a value between unit expressions. |
| `UNITSGLUE_ARGUMENTS` | krate, fn, variant | List the stated arguments in table order. |
| `UNITSGLUE_FIND_ARGUMENT` | krate, fn, variant, name | Find one stated argument. |
| `UNITSGLUE_CHECK_ARGUMENT` | argument, unit | Check a caller unit against a stated argument. |
| `UNITSGLUE_BULK_FIND` | name | Find the id of a bulk function by its exact name. |
| `UNITSGLUE_BULK_SHAPE` | functionId | Read the packed column counts of a bulk function. |

Not offered:
- `CONVERT_TEXT_U`: the C header has no function rm_unitsglue_convert_text_u
<!-- functions:end -->

## Licence

[MIT licence](../LICENSE-MIT) or the [Apache Licence 2.0](../LICENSE-APACHE), at your option.
