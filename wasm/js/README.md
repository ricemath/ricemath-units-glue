# @ricemath/units-glue

This package calculates exact unit algebra and unit conversion in JavaScript.
Every number comes from the packaged `units-glue.wasm` file.
The JavaScript wrapper only encodes arguments and decodes results.

## Install

```sh
npm install @ricemath/units-glue
```

Use Node 22 or later.
The package is an ES module only.

## Example (Node)

```js
import { load, UnitsGlueError } from '@ricemath/units-glue';

const m = await load();
console.log(m.f64.convertText(3, 'ft', 'm')); // output: 0.9144000000000001
console.log(m.f32.findPrefix('k').name); // output: kilo
try {
  m.f64.root(m.f64.findUnit('ft'), 0);
} catch (error) {
  if (!(error instanceof UnitsGlueError)) throw error;
  console.log(error.code); // output: invalid_input
}
```

## Example (browser)

Call `load()` with no argument.
It reads `units-glue.wasm` from the URL next to `units-glue.js`.
In Node it reads the file from the file system.
In a browser it fetches the file.

A bundler can move the `.wasm` file.
Then get the bytes yourself and pass them to `load`.
You can also pass a compiled `WebAssembly.Module`.

```js
import { load } from '@ricemath/units-glue';

const bytes = await (await fetch('/assets/units-glue.wasm')).arrayBuffer();
const m = await load(bytes);
```

## Functions

`load` resolves to an object with `version`, `exports`, `functionNames`, `f64` and `f32`.
Both `f64` and `f32` have these members. Arguments are positional.

| Member | What it does |
| --- | --- |
| `call(name, args)` | Calls a module function by name with a raw list of numbers. |
| `product(a, b)` | Multiplies two units. |
| `quotient(a, b)` | Divides unit a by unit b. |
| `power(u, k)` | Raises a unit to the integer power k. |
| `root(u, n)` | Takes the n-th root of a unit. |
| `factorValue(u)` | Gives the conversion factor of a unit as a number. |
| `conversion(from, to)` | Gives the exact ratio and zero offset between two units. |
| `convert(value, from, to)` | Converts a number between two unit records. |
| `convertExact(value, from, to)` | Converts a rational `{ num, den }` exactly. |
| `formatBase(exponents, bufferSize)` | Writes seven base exponents as text. |
| `symbolOf(u)` | Gives the symbol of a unit. |
| `findUnit(symbol)` | Finds a unit by its symbol. |
| `findPrefix(symbol)` | Finds an SI prefix by its symbol. |
| `parseUnit(text)` | Parses a unit expression. |
| `convertText(value, from, to)` | Converts a number between two unit expressions. |
| `arguments(krate, functionName, variant)` | Lists the argument rows of a function. |
| `findArgument(krate, functionName, variant, name)` | Finds one argument row. |
| `checkArgument(argument, unit)` | Checks a unit against an argument row. |

The package also exports `STATUS`, a frozen table of status codes, and `UnitsGlueError`.

## Errors

A failed call throws `UnitsGlueError`, a subclass of `Error`.
It has these fields:

- `status`: the full status number.
- `code`: the name of the status, for example `invalid_input`.
- `input`: the detail field.
- `reason`: the detail reason.

`STATUS` has these names: `OK` 0, `INVALID_INPUT` 1, `SYNTAX` 2, `UNKNOWN_UNIT` 3,
`PREFIX_NOT_ALLOWED` 4, `AFFINE_IN_COMPOUND` 5, `DIMENSION_MISMATCH` 6, `NO_VALUE` 7,
`NULL_POINTER` 8, `PANIC` 9, `UNKNOWN_ERROR` 10 and `BAD_CALL` 100.
An unknown name for `call` throws with `status` equal to `STATUS.BAD_CALL` before any module call.

## Numbers and accuracy

Exact integers are `bigint`. This holds for `f64` and for `f32`.
Exponents, roles and float values are `number`.
`f64` uses binary64.
`f32` rounds float inputs and float operations to binary32.
The returned number holds the widened binary32 result.

An input unit must have a zero offset.
Use `convertText` for absolute temperature scales.
Use one instance for each thread or worker.
Calls on one instance must not overlap.
Result records and arrays are frozen.

## Documentation

The full API is in
[the WebAssembly document](https://github.com/ricemath/ricemath-units-glue/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option.
See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
