# WebAssembly module and JavaScript wrapper

The workspace member `wasm/` (crate `ricemath-units-glue-wasm`) builds a WebAssembly
module with a plain C ABI: no import, no wasm-bindgen. It uses the code and the detail struct of
the C library `capi/` (see `c-api.md`).

## Status

| Part | Content | State |
| --- | --- | --- |
| 1 | The module `wasm/`, the calls of 17 functions, this document | done |
| 2 | The JavaScript wrapper | done |
| 3 | The gate step with the types check and the fixture replay | done |
| 4 | The document and the example of the wrapper | done |

## Install from npm

Run this command:

```sh
npm install @ricemath/units-glue
```

Use Node 22 or later.
The npm page is <https://www.npmjs.com/package/@ricemath/units-glue>.
The source is <https://github.com/ricemath/ricemath-units-glue>.

## Build

The owner installs the Rust target once (this step may need network access):

```sh
rustup target add wasm32-unknown-unknown
```

From the repository root, build the workspace member:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-units-glue-wasm
```

The output is `target/wasm32-unknown-unknown/release/ricemath_units_glue_wasm.wasm`.
The gate also copies it to `target/wasm/units-glue.wasm` for its Node checks.

## Use from Node

Use Node 22 and ES modules. From the repository root, load the build output as bytes:

```js
import { readFileSync } from 'node:fs';
import { load } from './wasm/js/units-glue.js';

const m = await load(readFileSync(
  'target/wasm32-unknown-unknown/release/ricemath_units_glue_wasm.wasm'));
console.log(m.f64.convertText(1, 'ft', 'm'));
```

The complete [example](../wasm/js/example.mjs) takes the module path as its first argument;
see [Example](#example) for the command and checked output. The wrapper also accepts a compiled
`WebAssembly.Module`; `load` returns a promise in either case.

## Rules

- Use one instance per thread or worker. Each instance owns mutable argument, result and error
  storage; calls on a shared instance must not overlap. Call `load` separately in each worker.
- The WebAssembly import list is empty (`[]`); neither WASI nor JavaScript host imports are needed.
  The wrapper exports `load`, `STATUS` and `UnitsGlueError`. The Node example imports `readFileSync`
  from `node:fs` and `load` and `UnitsGlueError` from the wrapper; there are no package dependencies.
- `f32` rounds float inputs and float operations to binary32. Returned JavaScript numbers hold the
  widened binary32 result. `f64` uses binary64; exact integer fields remain `bigint` in both modes.
- A call accepts at most 16777216 numeric ABI values, including encoded records and UTF-8 bytes.
  A larger list gives `bad_call`. Named members encode their arguments into that same list.
- A panic traps and throws a `WebAssembly.RuntimeError`. Checked input errors instead throw
  `UnitsGlueError`, with `status`, `code`, `input` and `reason` described below.
- The JavaScript wrapper can be installed with `npm install @ricemath/units-glue`. For source builds, use the files from this checkout; no registry
  installation is required.

## Module ABI

All numbers are `f64`. An address is a `u32` offset into the module memory.

Call order:

1. `rm_unitsglue_wasm_args(count) -> u32`: sizes the argument list (all 0.0) and returns its
   address. Write the `count` values there. Take the address again after every call: the memory
   can move.
2. `rm_unitsglue_wasm_call(function) -> i32` (`f64` arithmetic) or
   `rm_unitsglue_wasm_call_f32(function) -> i32` (each float argument is rounded to `f32`). The
   return value is the status.
3. On status 0, read `rm_unitsglue_wasm_result_len()` values at `rm_unitsglue_wasm_result_ptr()`.
   On a failure the result list is empty and `rm_unitsglue_wasm_error_ptr()` is the address of the
   error detail (the struct `RmUnitsglueErrorDetail` of the C library, 208 bytes: `code`, `set`,
   `expected`, `found`, `index`, `expected_value`, `found_value`, `field[32]`, `reason[128]`).

Other exports: `rm_unitsglue_wasm_function_count()`, `rm_unitsglue_wasm_function_name(function)`
(address of a 0 ended text, 0 for an unknown number), `rm_unitsglue_wasm_status_name(status)` and
`rm_unitsglue_wasm_version()` (addresses of 0 ended texts).

Status codes: 0 is success. A core error gives its C code (`kind + 256 * (position + 1)`; the
positions are those of the C parameters of the same function). 100
(`RM_UNITSGLUE_WASM_BAD_CALL`, name `bad_call`) is a wrong argument count, an unknown function
number, a value that is not an integer where one is needed, or a list of more than 16777216 values.

Records:

- Integer: a float with an integer value. An `i128` is 4 limbs of 32 bits, least significant
  first, two's complement.
- Rational: numerator (4), denominator (4).
- Unit (25 values): 7 exponents in the order kg, m, s, A, K, mol, cd; pi power; factor numerator (4);
  factor denominator (4); offset numerator (4); offset denominator (4); value. On input the value is
  ignored and an offset must be 0 (as in the C library). On output the value is the factor in the
  float type of the call.
- Conversion (17 values): ratio (8), pi power, zero (8).
- Text: UTF-8 bytes, one per value. A text before the last text of a list has its byte count in
  front. The last text is the rest of the list.
- Argument row: role (0 input, 1 output), unit (25), then krate, function, variant, name, stated and
  expression, each as a byte count and the bytes.

| No. | Function | Arguments | Result |
| --- | --- | --- | --- |
| 0 | `product` | unit a, unit b | unit |
| 1 | `quotient` | unit a, unit b | unit |
| 2 | `power` | unit u, k | unit |
| 3 | `root` | unit u, n | unit |
| 4 | `factor_value` | unit u | value |
| 5 | `conversion` | unit from, unit to | conversion |
| 6 | `convert` | value, unit from, unit to | value |
| 7 | `convert_exact` | rational value, unit from, unit to | rational |
| 8 | `format_base` | 7 exponents, buffer size | text |
| 9 | `symbol_of` | unit u | text |
| 10 | `find_unit` | text symbol | unit |
| 11 | `find_prefix` | text symbol | exponent, symbol (byte count and bytes), name bytes |
| 12 | `parse_unit` | text | unit |
| 13 | `convert_text` | value, text from (byte count and bytes), text to | value |
| 14 | `arguments` | krate (byte count and bytes), function (byte count and bytes), variant | row count, rows |
| 15 | `find_argument` | krate, function, variant (each with byte count), name | argument row |
| 16 | `check_argument` | unit of the argument, unit | conversion |
| 17 | `convert_table` | row count, the values, text to (byte count and bytes), then one text for each row (byte count and bytes) | converted, failed, 1 or 0, first failed row, 7 exponents, the values, the status codes |

The function numbers follow the export lines of `capi/src/lib.rs`. A core function without a C
export line has a later number and is called on the Rust core directly; none exists in part 1.

## JavaScript wrapper

`wasm/js/units-glue.js` is an ES module for Node 22 and browsers. It exports `STATUS` (frozen C
kinds plus `BAD_CALL: 100`), `UnitsGlueError`, and `load(source)`. No imports or network access
are needed by the wrapper. Pass an `ArrayBuffer`, a typed array (its byte offset and length are
respected), or a compiled `WebAssembly.Module`. Each load creates an independent instance.
`load()` with no argument loads `units-glue.wasm` next to `units-glue.js` (`new URL(..., import.meta.url)`:
read from the file system in Node, fetched in a browser).
The package has handwritten declarations in `units-glue.d.ts` and no dependencies.

### npm package

`wasm/js/` is the npm package `@ricemath/units-glue` (`npm install @ricemath/units-glue`).
`bash wasm/build-npm.sh` builds the module for `wasm32-unknown-unknown` and copies it and the
licence files into `wasm/js/` (git-ignored). `node --test wasm/tests/package.mjs` packs the package,
unpacks it into a temporary `node_modules`, and checks `load()` and `load(bytes)` against the
recorded fixture results. `.github/workflows/npm.yml` publishes on a tag `npm-v*` with npm trusted
publishing (OIDC); it uses no token secret.

`load` resolves to exactly `version`, `exports` (the instance exports), `functionNames`, `f64`,
and `f32`. Function numbers are discovered from the module names. Both precision objects have
these members; arguments are positional:

| Member | Module function | Arguments |
| --- | --- | --- |
| `call` | name selected at runtime | name, raw numeric argument list |
| `product` | `product` | a, b |
| `quotient` | `quotient` | a, b |
| `power` | `power` | u, k |
| `root` | `root` | u, n |
| `factorValue` | `factor_value` | u |
| `conversion` | `conversion` | from, to |
| `convert` | `convert` | value, from, to |
| `convertExact` | `convert_exact` | rational value, from, to |
| `formatBase` | `format_base` | seven exponents, bufferSize |
| `symbolOf` | `symbol_of` | u |
| `findUnit` | `find_unit` | symbol |
| `findPrefix` | `find_prefix` | symbol |
| `parseUnit` | `parse_unit` | text |
| `convertText` | `convert_text` | value, from, to |
| `arguments` | `arguments` | krate, function, variant |
| `findArgument` | `find_argument` | krate, function, variant, name |
| `checkArgument` | `check_argument` | argument row, unit |
| `convertTable` | `convert_table` | one object: `values`, `fromUnits`, `toUnit` |

`call` takes and returns the numeric lists described in the ABI above. Named members encode their
inputs and decode their results. Records keep the Rust C struct field names: units have
`exponents`, `pi`, `factor_num`, `factor_den`, `offset_num`, `offset_den`, `value`; rationals have
`num`, `den`; conversions have `ratio`, `pi`, `zero`; prefixes have `symbol`, `name`, `exponent`.
Argument rows have `krate`, `function`, `variant`, `name`, `stated`, `expression`, `role`, `unit`.
Every exact integer is a `bigint`; exponents, role (0 input, 1 output), and float values are numbers.
Result records and arrays are frozen, including nested records. All returned data is copied out
of module memory; views are created after export calls so memory growth is supported.

An input unit must have zero offset, as in the C library. Use `convertText` for absolute temperature
scales. `checkArgument` takes an argument row and sends its unit to the module.
`UnitsGlueError` extends `Error`: `status` is the full C code, `code` is its name (for example
`invalid_input`), `input` is the detail field, and `reason` is the detail reason.
An unknown name throws `status === STATUS.BAD_CALL` before any module call.

```js
import { load } from './wasm/js/units-glue.js';
// bytes is an ArrayBuffer or typed array supplied by the application.
const m = await load(bytes);
console.log(m.f64.convertText(1, 'ft', 'm')); // 0.3048
console.log(m.f32.findPrefix('k').name); // kilo
```

After the build above, run this Node script from the repository root. It proves the load/call,
error-detail, unknown-name, and declaration-membership criteria (each check takes under a minute).

```sh
node --input-type=module <<'JS'
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, STATUS, UnitsGlueError } from './wasm/js/units-glue.js';
const bytes = readFileSync('target/wasm32-unknown-unknown/release/ricemath_units_glue_wasm.wasm');
const m = await load(bytes);
assert.equal(m.f64.convertText(1, 'ft', 'm'), 0.3048);
assert.equal(m.f32.findPrefix('k').name, 'kilo');
console.log('core values:', m.f64.convertText(1, 'ft', 'm'), m.f32.findPrefix('k').name);
assert.throws(() => m.f64.root(m.f64.findUnit('m'), 0),
  e => e instanceof UnitsGlueError && e.status === 513 && e.code === 'invalid_input' && e.input === 'n');
const instantiate = WebAssembly.instantiate;
let exportCalls = 0;
WebAssembly.instantiate = async (...args) => {
  const instance = await instantiate(...args);
  return {exports: Object.fromEntries(Object.entries(instance.exports).map(([k, v]) =>
    [k, typeof v === 'function' ? (...a) => { exportCalls++; return v(...a); } : v]))};
};
let observed;
try { observed = await load(await WebAssembly.compile(bytes)); }
finally { WebAssembly.instantiate = instantiate; }
const before = exportCalls;
assert.throws(() => observed.f64.call('missing', []),
  e => e instanceof UnitsGlueError && e.status === STATUS.BAD_CALL);
assert.equal(exportCalls, before);
const declarations = readFileSync('wasm/js/units-glue.d.ts', 'utf8');
const body = declarations.match(/export interface Functions \{([^}]+)\}/)[1];
const names = Array.from(body.matchAll(/^  (\w+)\(/gm), x => x[1]).sort();
assert.deepEqual(names, Object.keys(m.f64).sort());
assert.deepEqual(names, Object.keys(m.f32).sort());
for (const f of [m.f64, m.f32]) {
  const metre = f.findUnit('m'), foot = f.findUnit('ft'), square = f.power(metre, 2);
  assert.deepEqual(f.root(square, 2), metre);
  assert.deepEqual(f.quotient(f.product(metre, foot), foot), metre);
  assert.equal(f.factorValue(foot), foot.value);
  assert.equal(f.conversion(foot, metre).ratio.num, 381n);
  assert.equal(f.convert(1, foot, metre), foot.value);
  assert.deepEqual(f.convertExact({num: -1n, den: 2n}, foot, metre), {num: -381n, den: 2500n});
  assert.equal(f.formatBase(metre.exponents, 64), 'm');
  assert.equal(f.symbolOf(metre), 'm');
  assert.deepEqual(f.parseUnit('m^2'), square);
  assert.equal(f.findPrefix('µ').exponent, -6);
  const rows = f.arguments('ricemath-psychro', 'calc_from_rel_hum', 'si');
  assert.ok(rows.length > 0);
  for (const row of rows) {
    assert.deepEqual(f.findArgument(row.krate, row.function, row.variant, row.name), row);
    if (row.unit.offset_num === 0n) assert.equal(f.checkArgument(row, row.unit).ratio.num, 1n);
    assert.ok(Object.isFrozen(row) && Object.isFrozen(row.unit.exponents));
  }
  assert.throws(() => f.call('root', []), e => e.status === STATUS.BAD_CALL);
  assert.throws(() => f.convertText(NaN, 'm', 'ft'), e => e.status === 257 && e.input === 'value');
  const large = {num: -(1n << 120n), den: 1n};
  assert.deepEqual(f.convertExact(large, metre, metre), large);
  m.exports.memory.grow(1);
  assert.deepEqual(f.findUnit('m'), metre);
  assert.ok(Object.isFrozen(metre) && Object.isFrozen(metre.exponents));
}
const padded = new Uint8Array(bytes.length + 19);
padded.set(bytes, 11);
for (const source of [padded.subarray(11, 11 + bytes.length),
  bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength), await WebAssembly.compile(bytes)]) {
  assert.equal((await load(source)).f64.convertText(1, 'ft', 'm'), 0.3048);
}
console.log('all 17 functions, both precisions, source variants, memory growth, errors and 18 declared members: PASS');
JS
```

## Tests and proof of equal bits

Run `nice -n 10 tools/gate.sh`. The WebAssembly step follows the C library checks and builds
`target/wasm/units-glue.wasm`. Missing Node or the Rust target prints `SKIPPED:`.
`wasm/tests/check-types.mjs` compares source exports, runtime exports and declarations in both
directions, checks `Functions` against both precisions, and requires a private, dependency-free package.

The native `wasm/examples/fixture_results.rs` includes all fixtures and calls the numbered ABI.
It writes 708 exact, 1478 f64 and 1476 f32 rows to `target/wasm/fixture_results.tsv`, then `END 3662`.
Each `R` line has type, function number, case, argument bits, result bits, status and detail field.
Values use 16 hexadecimal digits, including widened f32 results. Unexpected errors fail the example.
Offset inputs retain the ABI's rejection status and field, even where the core fixture expects
success or another error. These rows are replayed too; no fixture changes.

`wasm/tests/replay.mjs` requires no imports and compares every result bit (including NaN payloads
and signed zero), status and field through `call`. It rejects malformed rows, count mismatches and
missing functions, prints at most 20 differences, and checks `convertText`, `factorValue` and
`formatBase` against raw calls in both precisions. Success: `wasm replay: 3662 fixture rows with equal bits`.
Both scripts use Node's standard library and each takes less than a minute.

## Bulk statistics

The last argument of a bulk call may be an options object: `{ statistics: true, firstRow: 0 }`. The result
then has `statistics.columns.<name>` with `count`, `failed`, `mean`, `stdDev`, `min`, `minRow`, `max` and
`maxRow` for each result column; a field that does not exist is NaN. Pass the `statistics` of an earlier
result to continue over chunks. `bulk.mergeStatistics(a, b)` joins two parts in the module.

## Example

The example prints five member results from lookup, parsing, formatting, algebra and conversion,
then the detail of a failed root call. Inputs are example numbers; all printed numbers come from
the module. From the repository root after building, run:

```sh
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_units_glue_wasm.wasm
```

The gate runs this same script against `target/wasm/units-glue.wasm` and compares its output byte
for byte with this block. Ordinary JavaScript number formatting preserves the conversion's
binary64 rounding in the fourth line.

<!-- expected output of wasm/js/example.mjs -->
```text
foot factor: 0.3048
force base: kg*m*s^-2
square foot factor: 0.09290304
3 ft in m: 0.9144000000000001
32 degF in degC (f32): 0
root error: status=513 code=invalid_input input=n reason=must be 1 or greater
```
