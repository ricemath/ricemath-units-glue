# @ricemath/units-glue, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-units-glue/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-units-glue/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-units-glue/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-units-glue/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-units-glue/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-units-glue/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-units-glue/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-units-glue/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-units-glue/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-units-glue/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-units-glue/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-units-glue/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-units-glue/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-units-glue/blob/main/blood/README.md)

Numbers in engineering have units: metres, feet, pounds, pascals, degrees. A mistake with a unit can ruin a result. This library helps you to avoid that mistake.
It knows many units and how they relate to each other. You give it a number and two units, and it gives you the number in the second unit.
It also refuses a conversion that makes no sense, for example feet into kilograms.
Programmers use it in their own tools, for example in a calculator for roof frames or for air conditioning.
Example: you have a pressure of 30 psi (pounds of force on each square inch). The library tells you that this is about 206 843 pascals. It will not turn 30 psi into metres.

This package gives you the library in JavaScript and TypeScript. Every number comes from the packaged `units-glue.wasm` file (a WebAssembly module, a small program that runs in Node and in a browser). The JavaScript code only encodes the arguments and decodes the results. The package has type declarations for TypeScript.

## Install

```sh
npm install @ricemath/units-glue
```

- Use Node 22 or later, or a current browser.
- The package is an ES module only. Use `import`, not `require`.
- The package works on every platform that runs Node 22 or a browser, because it has no native code.
- The import line is `import { load, UnitsGlueError } from '@ricemath/units-glue';`.

Node reads `units-glue.wasm` from the file system when you call `load()` with no argument. A browser fetches the file from the URL next to `units-glue.js`. If a bundler moves the `.wasm` file, get the bytes yourself and pass them (or a compiled `WebAssembly.Module`) to `load`:

```js
import { load } from '@ricemath/units-glue';

const bytes = await (await fetch('/assets/units-glue.wasm')).arrayBuffer();
const m = await load(bytes);
```

## Quick start

A program that gets a result (Node, or a browser module script):

```js
import { load } from '@ricemath/units-glue';

const m = await load();
console.log(m.f64.convertText(3, 'ft', 'm'));
console.log(m.f32.findPrefix('k').name);
```

```text
0.9144000000000001
kilo
```

A program that shows an error:

```js
import { load, UnitsGlueError } from '@ricemath/units-glue';

const m = await load();
try {
  m.f64.root(m.f64.findUnit('ft'), 0);
} catch (error) {
  if (!(error instanceof UnitsGlueError)) throw error;
  console.log(error.code, error.input, error.reason);
}
```

```text
invalid_input n must be 1 or greater
```

`load` resolves to an object with `version`, `exports`, `functionNames`, `f64` and `f32`. `f64` uses double precision (binary64). `f32` uses single precision (binary32). Both have the same members. Arguments are positional. In the examples below, `m` is the result of `await load()`.

## Functions

**Bulk calls.** `m.bulk.convert(value, from, to)`, `m.bulk.convertU(value, stdDev, from, to)` and `m.bulk.factorValue(unit)` take `Float64Array` columns (a number is one value for every row) and make one call into the module. A unit is its index (`m.bulk.unitIndex('ft')`). The result has a `Float64Array` for each result and an `Int32Array` `status`; a bad row is NaN with a status that is not 0. See [the bulk guide](https://github.com/ricemath/ricemath-units-glue/tree/main/docs/guide/bulk-data.md).

Each member is on `m.f64` and on `m.f32`. The member `call(name, args)` calls a module function by name with a raw list of numbers; use the named members below in normal code.

| Member | What it does |
| --- | --- |
| [`product`](#product) | Tells you the unit that you get when you multiply two units. |
| [`quotient`](#quotient) | Tells you the unit that you get when you divide one unit by another. |
| [`power`](#power) | Tells you the unit that you get when you multiply a unit by itself several times. |
| [`root`](#root) | Tells you the unit whose power is the unit that you give. |
| [`findUnit`](#findunit) | Finds the unit for one symbol, for example `km` or `psi`. |
| [`findPrefix`](#findprefix) | Finds an SI prefix by its symbol, for example `k` or `m`. |
| [`parseUnit`](#parseunit) | Reads a unit written as text, for example `kg*m/s^2` or `lbf/in^2`, and gives you the unit. |
| [`convert`](#convert) | Changes a number from one unit to another unit of the same kind. |
| [`convertExact`](#convertexact) | Changes a number from one unit to another with no rounding error. |
| [`convertText`](#converttext) | Changes a number from one unit text to another. |
| [`convertTable`](#converttable) | Changes a table of values, each with its own unit text, to one unit. |
| [`factorValue`](#factorvalue) | Gives you the number that you multiply by to change a unit to its SI unit. |
| [`conversion`](#conversion) | Tells you the exact rule to change one unit to another. |
| [`formatBase`](#formatbase) | Writes a dimension as text in SI base units, for example `kg*m^-1*s^-2` for pressure. |
| [`symbolOf`](#symbolof) | Gives you the symbol of a unit from the table. |
| [`arguments`](#arguments) | Lists the arguments of one function of another ricemath library, with the unit that its spec states for each. |
| [`findArgument`](#findargument) | Finds one argument of a function of another ricemath library by its name. |
| [`checkArgument`](#checkargument) | Tells you if the unit of your value fits an argument, and how to convert it. |

Not in this language: converter, ratio, zero, apply, convert_slice

### `product`

- **In plain words:** Tells you the unit that you get when you multiply two units. Use it to build a new unit, for example force times length gives energy.
- **Call:** `m.f64.product(a: Unit, b: Unit): Unit` The `f32` member of the same name has the same call; it rounds floats to single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `Unit` | none | First unit. | Zero offset. |
  | `b` | `Unit` | none | Second unit. | Zero offset. |

- **Result:** A `Unit` object. Its fields are `exponents`, `pi`, `factor_num`, `factor_den`, `offset_num`, `offset_den` and `value` (the factor as a `number`).
- **Errors:** Throws `UnitsGlueError` when `a` or `b` is an affine unit, a dimension exponent does not fit a 32-bit whole number, the factor is too large, or the power of pi is outside -4 to 4. Correct the input that the error names.
- **Example:**

```js
const n = m.f64.product(m.f64.findUnit('N'), m.f64.findUnit('m'));
console.log(m.f64.formatBase(n.exponents, 32));
```

```text
kg*m^2*s^-2
```

- **Method:** It adds the exponents of the dimensions and multiplies the factors, with exact fractions.

### `quotient`

- **In plain words:** Tells you the unit that you get when you divide one unit by another. Use it for rates, for example metres divided by seconds gives a speed.
- **Call:** `m.f64.quotient(a: Unit, b: Unit): Unit` The `f32` member of the same name has the same call; it rounds floats to single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `Unit` | none | Dividend unit. | Zero offset. |
  | `b` | `Unit` | none | Divisor unit. | Zero offset. |

- **Result:** A `Unit` object, as for `product`.
- **Errors:** Throws `UnitsGlueError` when `a` or `b` is an affine unit, a dimension exponent does not fit a 32-bit whole number, the factor is too large, or the power of pi is outside -4 to 4. Correct the input that the error names.
- **Example:**

```js
const v = m.f64.quotient(m.f64.findUnit('m'), m.f64.findUnit('s'));
console.log(m.f64.formatBase(v.exponents, 32));
```

```text
m*s^-1
```

- **Method:** It subtracts the exponents of the dimensions and divides the factors, with exact fractions.

### `power`

- **In plain words:** Tells you the unit that you get when you multiply a unit by itself several times. Use it for area (length squared) or volume (length cubed).
- **Call:** `m.f64.power(u: Unit, k: number): Unit` The `f32` member of the same name has the same call; it rounds floats to single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | `Unit` | none | The unit. | Zero offset. |
  | `k` | `number` | none | The integer power. | A 32-bit whole number. |

- **Result:** A `Unit` object.
- **Errors:** Throws `UnitsGlueError` when `u` is an affine unit, the exponent of a dimension does not fit a 32-bit whole number, the factor is too large, or the power of pi is outside -4 to 4. Correct the input that the error names.
- **Example:**

```js
const area = m.f64.power(m.f64.findUnit('ft'), 2);
console.log(m.f64.factorValue(area));
```

```text
0.09290304
```

- **Method:** It multiplies the exponents of the dimension by `k` and raises the factor to the power `k`, with exact fractions.

### `root`

- **In plain words:** Tells you the unit whose power is the unit that you give. Use it to go back from an area unit to a length unit.
- **Call:** `m.f64.root(u: Unit, n: number): Unit` The `f32` member of the same name has the same call; it rounds floats to single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | `Unit` | none | The unit. | Zero offset. |
  | `n` | `number` | none | The order of the root. | A whole number of 1 or more. |

- **Result:** A `Unit` object.
- **Errors:** Throws `UnitsGlueError` when `u` is an affine unit, `n` is less than 1, or the root is not exact: an exponent or the power of pi is not a multiple of `n`, or the factor has no exact root. Correct the input that the error names.
- **Example:**

```js
const ftUnit = m.f64.findUnit('ft');
const side = m.f64.root(m.f64.power(ftUnit, 2), 2);
console.log(m.f64.factorValue(side));
```

```text
0.3048
```

- **Method:** It divides the exponents by `n` and takes the exact root of the factor.

### `findUnit`

- **In plain words:** Finds the unit for one symbol, for example `km` or `psi`. Use it when you have a name from the user and you need the unit.
- **Call:** `m.f64.findUnit(symbol: string): Unit` The `f32` member of the same name has the same call; it rounds floats to single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `symbol` | `string` | none | One unit symbol, with an SI prefix or without. | Capital letters count. |

- **Result:** A `Unit` object.
- **Errors:** Throws `UnitsGlueError` when the symbol is empty or unknown, a prefix stands before a unit that takes no prefix (for example `kft`), or the factor of the prefixed unit is too large. Correct the input that the error names.
- **Example:**

```js
const km = m.f64.findUnit('km');
console.log(km.factor_num, km.factor_den);
```

```text
1000n 1n
```

- **Method:** It looks for the whole symbol in the unit table first, and then tries each prefix before a table symbol.

### `findPrefix`

- **In plain words:** Finds an SI prefix by its symbol, for example `k` or `m`. Use it when you need the power of ten and the name of the prefix.
- **Call:** `m.f64.findPrefix(symbol: string): Prefix` The `f32` member of the same name has the same call; it rounds floats to single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `symbol` | `string` | none | One prefix symbol. | Must match the whole symbol. |

- **Result:** A `Prefix` object with `symbol` (string), `name` (string) and `exponent` (number, the power of ten).
- **Errors:** Throws `UnitsGlueError` when the symbol is not in the prefix table, or it is empty. Correct the input that the error names.
- **Example:**

```js
const k = m.f64.findPrefix('k');
console.log(k.name, k.exponent);
```

```text
kilo 3
```

- **Method:** It looks for the exact symbol in the prefix table.

### `parseUnit`

- **In plain words:** Reads a unit written as text, for example `kg*m/s^2` or `lbf/in^2`, and gives you the unit. Use it when a person types the unit.
- **Call:** `m.f64.parseUnit(text: string): Unit` The `f32` member of the same name has the same call; it rounds floats to single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `text` | `string` | none | Unit text. | Uses `*`, `/`, `^` with an exponent up to 99, spaces and up to 8 levels of brackets. |

- **Result:** A `Unit` object.
- **Errors:** Throws `UnitsGlueError` when the text breaks the rules of unit text, a symbol is unknown, a prefix is not allowed, `degC` or `degF` is part of a longer formula, or the exact value is too large. Correct the input that the error names.
- **Example:**

```js
const f = m.f64.parseUnit('kg*m/s^2');
console.log(m.f64.formatBase(f.exponents, 32));
```

```text
kg*m*s^-2
```

- **Method:** It reads the text from left to right, finds each symbol with `find_unit`, and combines the units as it goes.

### `convert`

- **In plain words:** Changes a number from one unit to another unit of the same kind. Use it for a single value, for example feet to metres or Fahrenheit to Celsius.
- **Call:** `m.f64.convert(value: number, from: Unit, to: Unit): number` The `f32` member of the same name has the same call; it rounds floats to single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `value` | `number` | unit `from` | The value to convert. | Finite. |
  | `from` | `Unit` | none | Unit of the value. | Zero offset. |
  | `to` | `Unit` | none | Unit of the result. | Same dimension as `from`; zero offset. |

- **Result:** A `number`, in the unit `to`.
- **Errors:** Throws `UnitsGlueError` when `value` is not a finite number, the dimensions of `from` and `to` differ, or the factor or the result is too large or too small for the number type. Correct the input that the error names.
- **Example:**

```js
const psi = m.f64.findUnit('psi');
console.log(m.f64.convert(30, psi, m.f64.findUnit('Pa')));
```

```text
206842.71879505084
```

- **Method:** It subtracts the zero point and multiplies by the conversion factor, which the library first computes exactly.

### `convertExact`

- **In plain words:** Changes a number from one unit to another with no rounding error. Use it when you need the exact fraction as the answer.
- **Call:** `m.f64.convertExact(value: Rational, from: Unit, to: Unit): Rational` The `f32` member of the same name has the same call; it rounds floats to single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `value` | `Rational` | unit `from` | An exact fraction `{ num, den }` of two `bigint` values. | Denominator not zero. |
  | `from` | `Unit` | none | Unit of the value. | Zero offset. |
  | `to` | `Unit` | none | Unit of the result. | Same dimension as `from`; no pi in the factor. |

- **Result:** A `Rational` object with `num` and `den`, both `bigint`.
- **Errors:** Throws `UnitsGlueError` when the dimensions differ, a step needs a number that is too large, or the conversion includes pi (for example from degrees to radians), which is not a fraction. Correct the input that the error names.
- **Example:**

```js
const half = { num: 1n, den: 2n };
const r = m.f64.convertExact(half, m.f64.findUnit('ft'), m.f64.findUnit('in'));
console.log(`${r.num}/${r.den}`);
```

```text
6/1
```

- **Method:** It subtracts the zero point and multiplies by the exact conversion factor.

### `convertTable`

- **In plain words:** Changes a table of values, each with its own unit text, to one target unit in one call. It takes plain numbers; a caller with measured inputs uses `convertText` with `{ value, stdDev }`, one call for each value.
- **Call:** `m.f64.convertTable({ values, fromUnits, toUnit })` gives `{ values, errors, converted, failed, firstFailed, dimension }`. `f32` has the same call.
- **Inputs:** `values`: numbers. `fromUnits`: one unit text for each value. `toUnit`: unit text.
- **Result:** `values` has NaN for a bad row. `errors` has `null` for a good row and the status code for a bad row. `firstFailed` is `null` when no row failed. `dimension` has the 7 exponents of `toUnit`.
- **It fails when:** `fromUnits` has another length than `values` (`UnitsGlueError` that names `fromUnits`), or `toUnit` is not a valid unit.
- **Example:**

```js
const r = m.f64.convertTable({ values: [12, 3, 250], fromUnits: ['in', 'ft', 'cm'], toUnit: 'm' });
console.log(r.values, r.converted, r.firstFailed);
```

### `convertText`

- **In plain words:** Changes a number from one unit text to another. Use it when both units come as text from a person, for example `"m"` and `"km"`.
- **Call:** `m.f64.convertText(value: number, from: string, to: string): number` The `f32` member of the same name has the same call; it rounds floats to single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `value` | `number` | unit `from` | The value to convert. | Finite. |
  | `from` | `string` | none | Unit text of the value. | Valid unit text. `degC` and `degF` are allowed alone. |
  | `to` | `string` | none | Unit text of the result. | Same dimension as `from`. |

- **Result:** A `number`, in the unit `to`.
- **Errors:** Throws `UnitsGlueError` when `value` is not finite, either text is not a valid unit, or the conversion fails as for `convert`. Correct the input that the error names.
- **Example:**

```js
console.log(m.f64.convertText(212, 'degF', 'degC'));
```

```text
100
```

- **Method:** It reads both texts with `parse_unit` and then calls `convert`.

### `factorValue`

- **In plain words:** Gives you the number that you multiply by to change a unit to its SI unit. Use it when you want to show the scale of a unit, for example 0.0254 for the inch.
- **Call:** `m.f64.factorValue(u: Unit): number` The `f32` member of the same name has the same call; it rounds floats to single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | `Unit` | none | The unit. | None. |

- **Result:** A `number`: the factor to the SI unit.
- **Errors:** Throws `UnitsGlueError` when the factor or the power of pi is outside the range of the number type, or too small to be a normal number (for `f32`, below about 1.18e-38). Correct the input that the error names.
- **Example:**

```js
console.log(m.f64.factorValue(m.f64.findUnit('in')));
```

```text
0.0254
```

- **Method:** It rounds the exact fraction once to the number type.

### `conversion`

- **In plain words:** Tells you the exact rule to change one unit to another. Use it when you want to see the factor and the zero point, and not change a value yet.
- **Call:** `m.f64.conversion(from: Unit, to: Unit): Conversion` The `f32` member of the same name has the same call; it rounds floats to single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `from` | `Unit` | none | Start unit. | Affine units are allowed. |
  | `to` | `Unit` | none | Target unit. | Same dimension as `from`. |

- **Result:** A `Conversion` object with `ratio` (`Rational`), `pi` (number, power of pi) and `zero` (`Rational`, the zero point).
- **Errors:** Throws `UnitsGlueError` when the dimensions differ, a part is too large, or the powers of pi differ and one unit is affine. Correct the input that the error names.
- **Example:**

```js
const c = m.f64.conversion(m.f64.findUnit('ft'), m.f64.findUnit('m'));
console.log(`${c.ratio.num}/${c.ratio.den}`, c.pi);
```

```text
381/1250 0
```

- **Method:** It divides the factors of the two units and finds the zero point with exact fractions.

### `formatBase`

- **In plain words:** Writes a dimension as text in SI base units, for example `kg*m^-1*s^-2` for pressure. Use it to show a person what a unit is made of.
- **Call:** `m.f64.formatBase(exponents: readonly number[], bufferSize: number): string` The `f32` member of the same name has the same call; it rounds floats to single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `exponents` | `number[]` | none | Seven exponents in the order kg, m, s, A, K, mol, cd. | Exactly 7 whole numbers. |
  | `bufferSize` | `number` | bytes | Size of the output buffer. | Large enough for the text. |

- **Result:** A `string`. A dimension with no exponents gives `1`.
- **Errors:** Throws `UnitsGlueError` when `buf` is too short for the text. Correct the input that the error names.
- **Example:**

```js
console.log(m.f64.formatBase([1, -1, -2, 0, 0, 0, 0], 32));
```

```text
kg*m^-1*s^-2
```

- **Method:** It writes the SI base symbols that have an exponent, joined by `*`, with `^` and the exponent when it is not 1.

### `symbolOf`

- **In plain words:** Gives you the symbol of a unit from the table. Use it to find the name that you show for a unit that you computed.
- **Call:** `m.f64.symbolOf(u: Unit): string` The `f32` member of the same name has the same call; it rounds floats to single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `u` | `Unit` | none | A unit that is in the unit table. | None. |

- **Result:** A `string`: the symbol.
- **Errors:** Throws `UnitsGlueError` when no unit in the table is equal to `u`. Correct the input that the error names.
- **Example:**

```js
console.log(m.f64.symbolOf(m.f64.findUnit('L')));
```

```text
L
```

- **Method:** It returns the first table row that equals the unit in dimension, factor, power of pi and offset.

### `arguments`

- **In plain words:** Lists the arguments of one function of another ricemath library, with the unit that its spec states for each. Use it to know which units that function expects.
- **Call:** `m.f64.arguments(krate: string, functionName: string, variant: string): readonly Argument[]` The `f32` member of the same name has the same call; it rounds floats to single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `krate` | `string` | none | Package name of the other library. | Capital letters and spaces count. |
  | `functionName` | `string` | none | Function name. | Must be in the table. |
  | `variant` | `string` | none | Variant, for example `si` or `ip`. | Must be in the table. |

- **Result:** A frozen array of `Argument` objects. Each has `krate`, `function`, `variant`, `name`, `stated`, `expression` (strings), `role` (0 input, 1 output) and `unit` (`Unit`).
- **Errors:** Throws `UnitsGlueError` when the package, the function or the variant is not in the table. The error names which one. Correct the input that the error names.
- **Example:**

```js
const rows = m.f64.arguments('ricemath-psychro', 'calc_from_rel_hum', 'si');
console.log(rows.length, rows[0].name, rows[0].stated);
```

```text
10 t_dry_bulb degC
```

- **Method:** It looks for the package, the function and the variant in the table, in this order.

### `findArgument`

- **In plain words:** Finds one argument of a function of another ricemath library by its name. Use it when you need the unit of one input.
- **Call:** `m.f64.findArgument(krate: string, functionName: string, variant: string, name: string): Argument` The `f32` member of the same name has the same call; it rounds floats to single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `krate` | `string` | none | As for `arguments`. | As for `arguments`. |
  | `functionName` | `string` | none | As for `arguments`. | As for `arguments`. |
  | `variant` | `string` | none | As for `arguments`. | As for `arguments`. |
  | `name` | `string` | none | Argument name. | Must be in the function. |

- **Result:** One `Argument` object.
- **Errors:** Throws `UnitsGlueError` when the package, the function or the variant is not in the table, or the function has no argument with that name. Correct the input that the error names.
- **Example:**

```js
const a = m.f64.findArgument('ricemath-psychro', 'calc_from_rel_hum', 'si', 'pressure');
console.log(a.name, a.stated, a.role);
```

```text
pressure Pa 0
```

- **Method:** It calls `arguments` and takes the first argument with that name.

### `checkArgument`

- **In plain words:** Tells you if the unit of your value fits an argument, and how to convert it. Use it before you pass a value to a function of another library.
- **Call:** `m.f64.checkArgument(argument: Argument, unit: Unit): Conversion` The `f32` member of the same name has the same call; it rounds floats to single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `argument` | `Argument` | none | A row from `arguments` or `findArgument`. | None. |
  | `unit` | `Unit` | none | The unit of your value. | Same dimension as the argument. |

- **Result:** A `Conversion` object, as for `conversion`.
- **Errors:** Throws `UnitsGlueError` when the dimensions differ, or a part of the rule is too large. Correct the input that the error names.
- **Example:**

```js
const a = m.f64.findArgument('ricemath-psychro', 'calc_from_rel_hum', 'si', 'pressure');
const c = m.f64.checkArgument(a, m.f64.findUnit('psi'));
console.log(c.ratio.num, c.ratio.den);
```

```text
8896443230521n 1290320000n
```

- **Method:** It calls `conversion` from your unit to the unit of the argument.

## Errors

A failed call throws `UnitsGlueError`, a subclass of `Error`. It has these fields:

- `status`: the full status number.
- `code`: the name of the status, for example `invalid_input`.
- `input`: the name of the argument that the error is about.
- `reason`: the cause, in words.

`STATUS` is a frozen table of the status numbers: `OK` 0, `INVALID_INPUT` 1, `SYNTAX` 2, `UNKNOWN_UNIT` 3, `PREFIX_NOT_ALLOWED` 4, `AFFINE_IN_COMPOUND` 5, `DIMENSION_MISMATCH` 6, `NO_VALUE` 7, `NULL_POINTER` 8, `PANIC` 9, `UNKNOWN_ERROR` 10 and `BAD_CALL` 100. An unknown function name for `call` throws with `status` equal to `STATUS.BAD_CALL` before any module call.

## Number types

Plain calls on `m.f64` take JavaScript numbers and return double precision results.
The same calls on `m.f32` use single precision. Both objects also offer explicit
`F32`, `Ratio` and `I64` endings selected from the shared number-form list.
`F32` rounds each real input with `Math.fround` and uses the module's single
precision arithmetic, including a single precision result. A value outside its
range produces an error (or a row error for a table).

```js
console.log(m.f64.convertText(1000, 'm', 'km'));
console.log(m.f64.convertTextF32(1000, 'm', 'km'));
console.log(m.f64.convertTextI64(1000n, 'm', 'km'));
console.log(m.f64.convertTextRatio({ num: 1000n, den: 1n }, 'm', 'km'));
console.log(m.f64.convertTextRatio(1000n, 'm', 'km'));
const exact = m.f64.convertExact({ num: 3n, den: 1n }, m.f64.findUnit('ft'), m.f64.findUnit('m'));
console.log(exact.num, exact.den);
```

```text
1
1
1
1
1
1143n 1250n
```

`Ratio` accepts a `bigint` or `{ num, den }` with `bigint` parts; `I64` accepts a
`bigint`. Each part must fit a signed 64-bit integer, and a denominator must not
be zero. Rounded forms round a fractional input once to double precision and
return a number, on either object. A whole input must fit double precision
exactly: `9007199254740993n` (2^53 + 1) throws `UnitsGlueError`. The existing
`convertExact` accepts and returns exact `{ num, den }` ratios with 128-bit parts.
Use it when you need an exact result, including whole numbers above 2^53.

Forms marked `-` in the shared list have no suffix here. Unit algebra, lookups,
parsing, formatting and signature checks have no real inputs. Exact fraction
operations already use bigint parts. `factorValue` has only the `F32` suffix
because its Unit input stores exact definitions. `convertTable` has only the
`F32` suffix: its existing table binding carries numbers, with row errors and
one summary; it does not carry bigint or measured columns. Its values are
rounded in JavaScript before one module call; this adds no core allocation.
`converter` and `convert_slice` are not bound: the current module has no
converter handle or caller-owned slice interface, so their single precision
forms have no JavaScript member. `call_batch` and `call_batch_stats` have no
suffix in the list; the present bulk binding carries Float64Array columns.
`merge_statistics` takes structured statistics rather than real inputs.
The existing Unit decoder rejects affine offsets in Unit arguments; use
`convertText` for temperature scales. The suffix forms preserve that behavior.
Measured scalar inputs keep the existing `{ value, stdDev }` calls on each
precision object; the suffixes here describe plain numbers only.

## Accuracy

The library was compared with results that were made with exact fractions and with high-precision arithmetic. The report lists 3,662 checks of exact, `f64` and `f32` results, including expected errors. In the report, the largest error of `convert` is 0.963 for `f64` and 1.299 for `f32`. The report gives these errors in units of `eps * scale + tiny` (`eps` is the rounding step of the number type). The largest float error in the whole report is 1.299. Exact results (`product`, `quotient`, `power`, `root`, `conversion`, `convert_exact`) have error 0. The JavaScript package returns the same bits as the native library on the same input; a test replays the same checks through the WebAssembly module. The full list is in [the validation report](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/validation-report.json).

## Release notes

### Unreleased

- This page is new. It has a section for every function.

### 0.1.1 (2026-12-10)

- The package `@ricemath/units-glue` 0.1.1 is on npm. It uses a WebAssembly module.

See the [full release notes](https://github.com/ricemath/ricemath-units-glue/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on [the issues page](https://github.com/ricemath/ricemath-units-glue/issues).

## Technical notes

The full API and the binding layers are in [the WebAssembly document](https://github.com/ricemath/ricemath-units-glue/blob/main/docs/wasm.md).


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-units-glue/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
