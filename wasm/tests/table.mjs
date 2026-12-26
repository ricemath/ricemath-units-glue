// The two worked examples of convertTable, and the bits of the Rust result, in both precisions.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, UnitsGlueError } from '../js/units-glue.js';
const m = await load(readFileSync(process.argv[2] ?? 'target/wasm/units-glue.wasm'));
const view = new DataView(new ArrayBuffer(8));
const bits = value => {
  view.setFloat64(0, value, true);
  return view.getBigUint64(0, true);
};
const close = (a, b) => Math.abs(a - b) <= 1e-9 * Math.abs(b);
const one = m.f64.convertTable({ values: [12, 3, 250], fromUnits: ['in', 'ft', 'cm'], toUnit: 'm' });
assert.deepEqual([one.converted, one.failed, one.firstFailed], [3, 0, null]);
[0.3048, 0.9144, 2.5].forEach((want, i) => assert.ok(close(one.values[i], want)));
assert.deepEqual(one.errors, [null, null, null]);
assert.deepEqual(one.dimension, [0, 1, 0, 0, 0, 0, 0]);
const two = m.f64.convertTable({ values: [68, 1, 2, 300], fromUnits: ['degF', 'kg', 'xyz', 'K'], toUnit: 'K' });
assert.deepEqual([two.converted, two.failed, two.firstFailed], [2, 2, 1]);
assert.ok(close(two.values[0], 293.15) && close(two.values[3], 300));
assert.ok(Number.isNaN(two.values[1]) && Number.isNaN(two.values[2]));
assert.deepEqual(two.errors, [null, 6, 3, null]); // DimensionMismatch, UnknownUnit
// The same bits as the single function of the module.
const rows = [[12, 'in'], [3, 'ft'], [250, 'cm'], [68, 'degF']];
const t = m.f64.convertTable({ values: rows.map(r => r[0]), fromUnits: rows.map(r => r[1]), toUnit: 'm' });
rows.forEach(([v, u], i) => {
  if (t.errors[i] === null) assert.equal(bits(t.values[i]), bits(m.f64.convertText(v, u, 'm')));
});
assert.equal(t.errors[3], 6);
const empty = m.f64.convertTable({ values: [], fromUnits: [], toUnit: 'm' });
assert.deepEqual([empty.converted, empty.failed, empty.firstFailed], [0, 0, null]);
const nan = m.f64.convertTable({ values: [Number.NaN, Infinity], fromUnits: ['m', 'm'], toUnit: 'ft' });
assert.deepEqual([nan.failed, nan.firstFailed, nan.errors[0]], [2, 0, 1]);
assert.throws(() => m.f64.convertTable({ values: [1, 2], fromUnits: ['m'], toUnit: 'm' }),
  e => e instanceof UnitsGlueError && /fromUnits/.test(e.message));
assert.throws(() => m.f64.convertTable({ values: [1], fromUnits: ['m'], toUnit: 'nope' }), UnitsGlueError);
const f32 = m.f32.convertTable({ values: [12], fromUnits: ['in'], toUnit: 'm' });
assert.equal(f32.values[0], Math.fround(0.3048));
console.log('table check: ok');
