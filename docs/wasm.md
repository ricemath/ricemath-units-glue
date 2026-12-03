# WebAssembly module and JavaScript wrapper

The workspace member `wasm/` (crate `ricemath-units-glue-wasm`, not published) builds a WebAssembly
module with a plain C ABI: no import, no wasm-bindgen. It uses the code and the detail struct of
the C library `capi/` (see `c-api.md`).

## Status

| Part | Content | State |
| --- | --- | --- |
| 1 | The module `wasm/`, the calls of 17 functions, this document | done |
| 2 | The JavaScript wrapper | done |
| 3 | The gate step with the types check and the fixture replay | done |
| 4 | The document and the example of the wrapper | not yet |

## Module ABI

Build: `cargo build --release --target wasm32-unknown-unknown -p ricemath-units-glue-wasm`.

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

The function numbers follow the export lines of `capi/src/lib.rs`. A core function without a C
export line has a later number and is called on the Rust core directly; none exists in part 1.

## JavaScript wrapper

`wasm/js/units-glue.js` is an ES module for Node 22 and browsers. It exports `STATUS` (frozen C
kinds plus `BAD_CALL: 100`), `UnitsGlueError`, and `load(source)`. No imports or network access
are needed by the wrapper. Pass an `ArrayBuffer`, a typed array (its byte offset and length are
respected), or a compiled `WebAssembly.Module`. Each load creates an independent instance.
The private package has handwritten declarations in `units-glue.d.ts` and no dependencies.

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

Run `nice -n 10 tools/gate.sh`. After the C library checks, the WebAssembly step builds the
release module and copies it to `target/wasm/units-glue.wasm`. It prints `SKIPPED:` when Node
or the `wasm32-unknown-unknown` Rust target is missing; the remaining gate checks still run.

`wasm/tests/check-types.mjs` compares JavaScript value exports with runtime exports and
TypeScript declarations in both directions. It compares `Functions` with both precision
objects and checks that the package is private and has no dependencies.

The native example `wasm/examples/fixture_results.rs` includes the three fixture files and
calls the same numbered ABI as the module. It writes 708 exact, 1478 f64 and 1476 f32 rows
(3662 total) to `target/wasm/fixture_results.tsv`, followed by `END 3662`. Each `R` line contains
the fixture type, function number, case number, argument bits, result bits, status and detail
field. Floating values use 16 hexadecimal digits, including f32 results widened to f64.
A bad call or an unexpected core error fails the example. Offset-unit inputs retain the ABI's
rejection status and detail field, even where the core fixture expects a successful operation
or a different error; these rows are replayed too. No fixture is changed.

`wasm/tests/replay.mjs` checks the module has no imports, then compares every row through the
wrapper's `call`: status, detail field and every result bit, including NaN payloads and signed
zero. It rejects count mismatches, missing function numbers and malformed rows, prints at most
20 differences, and checks `convertText`, `factorValue` and `formatBase` against raw calls in
both precisions. A successful run prints `wasm replay: 3662 fixture rows with equal bits`.
The scripts use only Node's standard library. Each check takes less than a minute.
