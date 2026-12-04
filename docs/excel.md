# Excel Office.js add-in

The private `excel/` package exposes the WebAssembly wrapper as Excel custom functions.
Use the namespace `UNITSGLUE`. All floating-point calculations use double precision
(`f64`); there is no Excel `f32` entry point. The numbers below are example inputs.

## Status

Nothing is published: no AppSource listing and no npm package. The Office.js chain
contains the function dispatch, fixture replay, generated metadata, manifest, shared
runtime and this checked example. The native XLL chain follows this Office.js chain.
The owner controls publication and checks the add-in in an actual Excel host.

## Functions

Each ID in `excel/generated/functions.json` is available as `=UNITSGLUE.<ID>(...)`.
The table names all 17 IDs. Rust names refer to the core crate.

In this table, a **unit** is unit text or a 13-cell unit row. Text uses case-sensitive
symbols, explicit `*` and `/` (left to right), `^` with an integer in -99..99,
and at most eight open parentheses. Absolute `degC` and `degF` must stand alone;
use `delta_degC` and `delta_degF` in compounds. Use `CONVERT_TEXT` for absolute
temperatures: the record ABI used by the other functions requires zero offsets.

A unit row spills horizontally in this order: `kg,m,s,A,K,mol,cd` dimension
exponents, `pi`, `factor_num`, `factor_den`, `offset_num`, `offset_den`, `value`.
Exponents fit signed 32-bit integers; the unit pi power is in -4..4. The factor is
positive. Exact rational fields fit signed 128-bit integers and are digit text,
so Excel does not round them to double precision. `value` is the SI factor.
Unit algebra requires linear units and representable exact results.

| Excel name (ID) | Arguments, units and ranges | Rust function | Result |
| --- | --- | --- | --- |
| `UNITSGLUE.PRODUCT` | `a,b`: linear units; exact factors fit i128, exponents i32, resulting pi in -4..4 | `algebra::product` | Unit row |
| `UNITSGLUE.QUOTIENT` | `a,b`: linear units; same limits as PRODUCT | `algebra::quotient` | Unit row |
| `UNITSGLUE.POWER` | `u`: linear unit; `k`: dimensionless integer -2147483648..2147483647; result within unit limits | `algebra::power` | Unit row |
| `UNITSGLUE.ROOT` | `u`: linear unit; `n`: dimensionless integer 1..2147483647; exponents and pi divisible by n, factor an exact nth power | `algebra::root` | Unit row |
| `UNITSGLUE.FACTOR_VALUE` | `u`: linear unit; factor representable and normal in f64 | `algebra::factor_value` | Dimensionless SI multiplier |
| `UNITSGLUE.CONVERSION` | `from,to`: units of the same dimension; exact ratio and zero fit i128, ratio pi in -8..8 | `algebra::conversion` | Conversion row |
| `UNITSGLUE.CONVERT` | `value`: finite number in `from` units; `from,to`: units of the same dimension; normal finite multiplier and finite result | `convert::convert` | Number in `to` units |
| `UNITSGLUE.CONVERT_EXACT` | `value`: text `numerator/denominator` in `from` units, signed i128 fields, nonzero denominator; `from,to`: same dimension, no pi in ratio, arithmetic fits i128 | `convert::convert_exact` | Numerator, denominator digit text in `to` units |
| `UNITSGLUE.FORMAT_BASE` | `d`: range containing seven dimensionless i32 exponents, read row by row in kg,m,s,A,K,mol,cd order; `buf`: integer byte capacity 0..2147483647, sufficient for text | `format::format_base` | SI base expression |
| `UNITSGLUE.SYMBOL_OF` | `u`: unit equal to a table entry | `format::symbol_of` | First matching symbol |
| `UNITSGLUE.FIND_UNIT` | `symbol`: exact unit symbol, optionally with a permitted SI prefix; no compound expression | `lookup::find_unit` | Unit row |
| `UNITSGLUE.FIND_PREFIX` | `symbol`: exact SI prefix symbol, including `da`, `µ` or `u` | `lookup::find_prefix` | Symbol, name, dimensionless decimal exponent |
| `UNITSGLUE.PARSE_UNIT` | `text`: unit expression within the text and exact-unit limits above | `parse::parse_unit` | Unit row |
| `UNITSGLUE.CONVERT_TEXT` | `value`: finite number in `from` units; `from,to`: expressions of the same dimension, absolute temperatures allowed; normal finite multiplier, finite result | `parse::convert_text` | Number in `to` units |
| `UNITSGLUE.ARGUMENTS` | `krate,fn,variant`: exact names in the signature table | `signature::arguments` | Column of JSON argument rows |
| `UNITSGLUE.FIND_ARGUMENT` | `krate,fn,variant,name`: exact crate, function, variant and argument names | `signature::find_argument` | Argument row |
| `UNITSGLUE.CHECK_ARGUMENT` | `argument`: 20-cell row from FIND_ARGUMENT; `unit`: caller unit of the stated dimension; exact map fits i128 | `signature::check_argument` | Conversion row |

A conversion row contains ratio numerator, ratio denominator, pi power, zero numerator,
zero denominator. Its exact integer fields are digit text. The map is
`target = (source - zero) * ratio * pi^pi`; zero is in source units.

An argument row contains `krate,function,variant,name,stated,expression,role`, then
the 13 unit cells. Role is 0 for input or 1 for output. `ARGUMENTS` returns each
20-cell record as JSON in one cell; `FIND_ARGUMENT` returns the cells directly
for `CHECK_ARGUMENT`. The current table has 314 psychro rows, with `si` and `ip`
variants. It checks stated units; it does not calculate psychrometric properties.

Matrix results spill into adjacent cells. Leave space for them and pass the complete
row back to functions that accept records. For example, if `A1` contains
`=UNITSGLUE.POWER("ft",2)`, `=UNITSGLUE.FACTOR_VALUE(A1#)` reads its spill range.
In Excel locales with different list separators, adapt the commas in formulas.

## Errors

| Core or wrapper condition | Excel cell |
| --- | --- |
| `InvalidInput`, including nonfinite input, invalid integer, malformed record or inexact root | `#NUM!` |
| `NoValue`, including exact overflow or an unrepresentable result | `#NUM!` |
| `Syntax`, `UnknownUnit`, `PrefixNotAllowed`, `AffineInCompound`, `DimensionMismatch` | `#VALUE!` |
| Other `UnitsGlueError` statuses, including wrapper `bad_call` | `#VALUE!` |

The runtime sets `CustomFunctions.Error` with the mapped code and the wrapper's
message. Hover over the error cell to inspect that message: it includes the error
code, input field when present, and reason when present. The example prints both
the cell code and message. `#N/A` is supported by the runtime's error factory but
is not currently selected by the dispatcher. Unexpected JavaScript exceptions
propagate; they are not converted by the units error mapping.

## How it works

The manifest selects the long-lived shared runtime page `excel/src/functions.html`.
That page loads Office.js and `register.js`. After `Office.onReady`, the runtime
fetches the adjacent `ricemath_units_glue_wasm.wasm`, calls `load` and `setEngine`,
installs the Excel error factory and associates all 17 IDs with `CustomFunctions`.

`excel/tools/addin.mjs functions-json` generates `excel/generated/functions.json`
from the function JSDoc. Its `--check` mode checks the committed metadata; the
manifest points Excel to that file for names, parameter help and result shapes.
The add-in build checks metadata and manifest, compiles erasable TypeScript,
and copies the HTML, metadata, manifest, JavaScript wrapper and built wasm module.

The Rust `wasm/` member uses the C ABI and error detail from `capi/`, calling the
core crate. It needs no wasm-bindgen or WASI imports. The private JavaScript wrapper
handles encoding and decoding. See [the wasm guide](wasm.md) for that ABI and its
precision rules. The Office.js functions use its `f64` members only.

## Build and sideload

These are **owner steps**, not sideload operations run by the gate. Use Node 22
with TypeScript stripping support and an Excel host that supports
`CustomFunctionsRuntime` 1.1 and `SharedRuntime` 1.1.

1. Install the Rust `wasm32-unknown-unknown` target if needed. Build the module
   from the repository root:

   ```sh
   nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-units-glue-wasm
   ```

2. Install the host tools described below and put their `node_modules/.bin` on
   `PATH`. Build the add-in:

   ```sh
   node excel/tools/addin.mjs build target/excel/dist
   ```

   The build must find the wasm output; a `SKIPPED` module-copy message means the
   add-in cannot calculate yet. The built manifest is `target/excel/dist/manifest.xml`.

3. Serve `target/excel/dist` as the web root over HTTPS on `localhost:3000`, with
   a local certificate trusted by the browser and Excel. Keep the directory layout:
   `/excel/src/functions.html`, `/excel/src/register.js`,
   `/excel/generated/functions.json`, `/excel/src/ricemath_units_glue_wasm.wasm`
   and `/wasm/js/units-glue.js` must be reachable.

4. In Excel, choose **Insert > Add-ins > Upload My Add-in** and select the built
   manifest. Open a workbook and enter `=UNITSGLUE.CONVERT_TEXT(1,"ft","m")`.
   It returns 0.3048. Menu availability depends on the Excel host and account policy.

The `https://localhost:3000/` URLs are sideload placeholders, not published service
addresses. The manifest's offline checker validates its XML subset, resource paths,
namespace and version. Online `office-addin-manifest validate` is a separate owner
check, outside the gate; it requires the owner's manifest-validation tool and network
access. The gate does not start HTTPS or Excel and does not perform this online check.

## Lint and tests

Install the host tools outside the checkout (owner setup, not a gate operation):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

The gate uses that prefix, or `RICEMATH_JS_TOOLS` when set. It never runs
`npm install`. Run `nice -n 10 tools/gate.sh` from the repository root.
The Excel steps are:

- `functions-json --check`: metadata equals the JSDoc.
- `tsc --strict --noEmit`: source and tests type-check, with erasable syntax only.
- ESLint with typescript-eslint strict rules and `prettier --check excel`.
- `check-manifest`: local manifest checks without network access.
- `node --experimental-strip-types --test excel/tests/*.test.ts`: dispatch,
  runtime registration, build checks, all 2,186 f64/exact native transcript rows,
  error mapping, and this guide's output, source and function coverage.
- `node excel/tools/addin.mjs build target/excel/dist`: build the browser layout.

Under `excel/tests/`, `dispatch.test.ts` checks dispatch and error handling;
`replay.test.ts` checks native transcript equality; `addin.test.ts` checks metadata,
manifest, build and runtime registration; `docs.test.ts` checks this guide and example.

Missing host tools or the wasm Rust target print `SKIPPED`; inspect these messages
when checking coverage. Successful completion ends with `GATE GREEN`.
Lint exceptions use only `// eslint-disable-next-line <rule> -- <reason>`.
The example and its documentation tests need no Excel and take less than a minute.
With the gate's wasm and native transcript outputs available, run the Node step alone:

```sh
RICEMATH_UNITS_GLUE_WASM="$PWD/target/wasm/ricemath_units_glue_wasm.wasm" RICEMATH_UNITS_GLUE_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
```

## Example

The [checked example](../excel/examples/example.ts) loads the module path from its
first argument. It prints five successful formulas spanning conversion, algebra,
formatting and parsing, then two error cells with their hover messages. Numeric
cells use 12 significant digits; Excel's visible decimal places depend on cell format.
Run it from the repository root after the wasm build:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm32-unknown-unknown/release/ricemath_units_glue_wasm.wasm
```

The Node documentation test compares the output line by line and names the document
line on a mismatch. It also checks that the source block below equals the example file.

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
