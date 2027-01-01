# Excel XLL

This page holds the install and technical text of the XLL add-in (an XLL is a native Excel add-in file). The main Excel page, with every function in plain words, is [the Excel page](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/excel.md). That page links back here.

## Install

This add-in supports **64-bit Excel for Windows only**. The XLL is never code-signed. There is no signing step or
certificate placeholder in the build.

## Which route

Use the Office.js add-in where it exists: Excel on the web, Mac and Windows.
The XLL runs in Windows desktop Excel, needs no web server, and offers the
faster route for large sheets by calling the native C library directly.
Both routes use the same names, `UNITSGLUE.<ID>`. **Load only one route** in an
Excel session to avoid duplicate function names. The XLL has no 32-bit, Mac or
web build. The Wine harness tests the ABI; it does not test Excel's user interface
or measure spreadsheet speed.

## Functions

The 18 registered functions use double precision. The table gives arguments in
Excel call order and the corresponding C entry point. All C names below have the
prefix `rm_unitsglue_`; their full signatures and error details are in
[the C library document](c-api.md). Unit inputs accept a unit expression or a
13-cell unit row, except where the table explicitly requires text or another row.
Numbers below describe shapes and enum values, not physical property data.

| Excel name | Arguments with units | C function |
|---|---|---|
| `UNITSGLUE.PRODUCT` | `a`, `b`: linear units | `rm_unitsglue_product` |
| `UNITSGLUE.QUOTIENT` | `a`, `b`: linear units | `rm_unitsglue_quotient` |
| `UNITSGLUE.POWER` | `unit`: linear unit; `integer`: dimensionless integer exponent | `rm_unitsglue_power` |
| `UNITSGLUE.ROOT` | `unit`: linear unit; `integer`: dimensionless exact root degree, at least 1 | `rm_unitsglue_root` |
| `UNITSGLUE.FACTOR_VALUE` | `unit_or_text`: unit; returns factor in SI base units | `rm_unitsglue_factor_value` |
| `UNITSGLUE.CONVERSION` | `from`, `to`: units with matching dimensions | `rm_unitsglue_conversion` |
| `UNITSGLUE.CONVERT` | `value`: number in `from`; `from`, `to`: matching units; result in `to` | `rm_unitsglue_convert` |
| `UNITSGLUE.CONVERT_EXACT` | `fraction`: two decimal-text cells, numerator and denominator, in `from`; `from`, `to`: matching units | `rm_unitsglue_convert_exact` |
| `UNITSGLUE.FORMAT_BASE` | `exponents`: seven dimensionless integer cells in SI order; `capacity`: dimensionless byte buffer size, capped at 4096 | `rm_unitsglue_format_base` |
| `UNITSGLUE.SYMBOL_OF` | `unit_or_text`: unit equal to a table entry | `rm_unitsglue_symbol_of` |
| `UNITSGLUE.FIND_UNIT` | `unit_or_text`: case-sensitive unit symbol text | `rm_unitsglue_find_unit` |
| `UNITSGLUE.FIND_PREFIX` | `unit_or_text`: case-sensitive prefix symbol text | `rm_unitsglue_find_prefix` |
| `UNITSGLUE.PARSE_UNIT` | `unit_or_text`: unit expression text | `rm_unitsglue_parse_unit` |
| `UNITSGLUE.CONVERT_TEXT` | `value`: number in `from`; `from`, `to`: unit expression text; result in `to` | `rm_unitsglue_convert_text` |
| `UNITSGLUE.CONVERT_TEXT_U` | `value`: number in `from`; `std_dev`: standard deviation in `from` (0 is exact; a temperature `std_dev` is a difference, so only the factor applies); `from`, `to`: unit expression text; result is one row: value and `std_dev` in `to` | `rm_unitsglue_convert_text_u` |
| `UNITSGLUE.ARGUMENTS` | `krate`, `function`, `variant`: signature names as text, no physical units | `rm_unitsglue_arguments` |
| `UNITSGLUE.FIND_ARGUMENT` | `krate`, `function`, `variant`, `name`: signature names as text, no physical units | `rm_unitsglue_find_argument` |
| `UNITSGLUE.CHECK_ARGUMENT` | `from`: 20-cell argument row; `to`: supplied caller unit; returns map from caller units to stated units | `rm_unitsglue_check_argument` |

Results that contain several fields spill into adjacent cells:

- A unit is one row of 13 cells: seven exponents in the order `kg, m, s, A, K,
  mol, cd`, then pi exponent, factor numerator, factor denominator, offset
  numerator, offset denominator, and floating factor value. The four exact
  integers are decimal text, so Excel does not round their 128-bit values.
- A conversion is one row of five cells: ratio numerator, ratio denominator,
  pi exponent, zero numerator, zero denominator. The four rational components
  are decimal text. Apply it as `target = (source - zero) * ratio * pi^pi`.
- An exact conversion result is two decimal-text cells: numerator, denominator.
- A prefix is three cells: symbol, name, decimal exponent.
- An argument is 20 cells: role, 13 unit cells, then `krate`, `function`,
  `variant`, `name`, `stated`, `expression`. `ARGUMENTS` returns one row per
  argument; `FIND_ARGUMENT` returns one row. Role enum **0 = input, 1 = output**.
- `CONVERT_TEXT_U` returns one row of two numbers: value and `std_dev`. A
  `std_dev` that is negative, infinite or NaN gives `#NUM!`.
- `FACTOR_VALUE`, `CONVERT` and `CONVERT_TEXT` return numbers. `FORMAT_BASE`
  and `SYMBOL_OF` return text. Integer arguments and dimension exponents must
  fit signed 32-bit integers; exact factors and offsets must fit signed 128-bit
  integers. Pi powers and parser limits follow the Rust core.

Symbols are case-sensitive. Use `degC` or `degF` alone for absolute temperatures;
use `delta_degC` and `delta_degF` for differences in compound units. For absolute
temperatures use `CONVERT_TEXT`, because the C unit-struct input path rejects a
nonzero offset. `K` and `degR` are linear. The signature names currently describe
the stated `si` and `ip` argument units of `ricemath-psychro`.

## Errors

The XLL translates C status kinds **1 (`INVALID_INPUT`)** and **7 (`NO_VALUE`)**
to **`#NUM!`**. These include invalid integer arguments, affine algebra operands,
inexact roots, insufficient formatting capacity and arithmetic limits.
All other failures become **`#VALUE!`**, including invalid unit syntax, unknown
units, forbidden prefixes and dimension mismatches. The C kinds are 0 success,
2 syntax, 3 unknown unit, 4 prefix not allowed, 5 affine in compound,
6 dimension mismatch, 8 null pointer, 9 panic and 10 unknown error.
The Excel error enum numbers are **15 = `#VALUE!`, 36 = `#NUM!`**.
The worksheet result does not expose the C error-detail struct.

## Build

The XLL steps require `x86_64-w64-mingw32-gcc`, the installed Rust target
`x86_64-pc-windows-gnu`, and Wine for execution. Build the C static
library with:

```sh
cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-units-glue-capi
```

Get its native link libraries through `cargo rustc --print native-static-libs`,
and link `excel-xll/src/xll.c` as a shared library. Output:
`target/xll/ricemath_unitsglue.xll`. The build also makes `target/xll/harness.exe`.
Nothing is uploaded or published.

## Install and unblock

Do these steps by hand on Windows; the build does not install an add-in.

1. Copy `ricemath_unitsglue.xll` to a trusted folder you control. Keep the XLL
   there while Excel uses it.
2. The add-in is never signed. For a downloaded file, right-click the file,
   select **Properties**, tick **Unblock**, and select **Apply**, then **OK**.
   If Unblock is absent, Windows has not offered that control for this file.
3. In 64-bit Excel for Windows, select **File > Options > Add-ins**. Choose
   **Excel Add-ins** in the Manage list, select **Go**, then **Browse**.
   Select the unblocked XLL and enable its entry.
4. Windows SmartScreen or Excel may warn about an unsigned add-in. Check the
   file's origin before accepting a warning. Organization policy can prevent
   loading an unsigned XLL; follow that policy. Do not disable security controls.
5. Load only one `UNITSGLUE` add-in route. Enter, for example,
   `=UNITSGLUE.CONVERT(3,"ft","m")`. Excel's local list separator may be `;`.

## The declarations

`excel-xll/src/xll_abi.h` is the project's own declaration text for public Excel
C API interface facts. No Microsoft SDK file is in the tree or fetched by the
build. These declarations use the repository's MIT OR Apache-2.0 licence;
they do not import an SDK licence. No SDK download is required.

Compile-time size checks pin 64-bit pointers, the 32-byte `XLOPER12` layout and
the `xltype` offset of 24 bytes. The callback contract uses counted UTF-16
strings and the documented callback interface shape. The harness checks
registration names, signatures, help and callback numbers against these own
declarations. These checks constrain the supported ABI; they do not establish
compatibility with 32-bit Excel.

## Example

These are example inputs, not material property data. The harness calls
`CONVERT` from conversion, `FACTOR_VALUE` from algebra and `FORMAT_BASE` from
formatting, followed by the invalid `ROOT("m", 0)` call. Numeric results use
12 significant digits (`%.12g`); text and the Excel error retain their names.
The harness also prints replay and contract summaries outside this block.

<!-- expected output of the XLL harness example -->
```text
3 ft in m: 0.9144
foot factor: 0.3048
force base: kg*m*s^-2
root(m, 0): #NUM!
```

## Technical notes

### Gate build

From the repository root, run the declared gate:

```sh
nice -n 10 tools/gate.sh
```

The XLL steps require `x86_64-w64-mingw32-gcc`, the installed Rust target
`x86_64-pc-windows-gnu`, and Wine for execution. The gate builds the C static
library with `cargo build --offline --locked -j 2 --release
--target x86_64-pc-windows-gnu -p ricemath-units-glue-capi`, obtains its native
link libraries through `cargo rustc --print native-static-libs`, and links
`excel-xll/src/xll.c` as a shared library. Output:
`target/xll/ricemath_unitsglue.xll`. It also builds `target/xll/harness.exe`.
Missing cross-build prerequisites cause those gate steps to print `SKIPPED`;
such a run does not validate the XLL. Nothing is uploaded or published.

### Lint and tests

The gate builds C11 with GCC using `-O2 -Wall -Wextra -Wpedantic -Werror
-Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes
-Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef
-Wnull-dereference -Wdouble-promotion -Wvla`, and includes `capi/include` and
`excel-xll/src`. It runs clang-tidy with `excel-xll/.clang-tidy` and the Windows
GNU target when available. It runs cppcheck with `--platform=win64
--enable=warning,style,performance,portability --error-exitcode=1
--inline-suppr --std=c11` when available.

Lint exceptions use only `// NOLINT(<check>): <reason>` or
`// cppcheck-suppress <id> ; <reason>` and are counted by the repository lint
baseline. The harness includes its C test sections in one translation unit,
because the gate compiles `harness.c` directly.

The harness loads the built XLL and supplies Excel callbacks. It verifies all
18 registrations, lifecycle behavior, exported UDFs, exact fields, floating
bits and error mappings. The fixture transcript is generated by the existing
Rust `fixture_results` example; the harness replays applicable f64 rows and
reports f32 or unregistered rows as skipped. It does not type fixture values
or alter generated fixtures.

The gate runs the harness from the repository root with an isolated prefix at
`target/xll/wine` and these settings:

```sh
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" \
  wine target/xll/harness.exe target/xll/ricemath_unitsglue.xll \
  target/xll/fixture_results.tsv tests/fixtures target/measured/measured_results.tsv
```

`excel-xll/tests/docs.c` calls the exported UDFs to print the example below.
It checks each output line against the fenced block immediately after the
marker, and requires exactly one table row for every registered Excel ID.
A missing document, missing ID, missing marker or changed example fails the
harness. The diagnostic prints the first differing document line and the
actual harness line. The document path is relative to the repository root.
The complete gate must exit zero and end with `GATE GREEN`.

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
