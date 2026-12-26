// Bulk column calls in JavaScript (wasm): bad row, one module call, constant input, edge lengths.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, STATUS, UnitsGlueError } from '../js/units-glue.js';

const bytes = readFileSync(process.argv[2] ?? 'target/wasm/units-glue.wasm');
// Count the calls that cross into the module, by name.
const calls = {};
const instantiate = WebAssembly.instantiate;
WebAssembly.instantiate = async (...args) => {
  const instance = await instantiate(...args);
  const exports = {};
  for (const [name, value] of Object.entries(instance.exports)) {
    exports[name] = typeof value !== 'function' ? value :
      (...a) => { calls[name] = (calls[name] ?? 0) + 1; return value(...a); };
  }
  return { exports };
};
const m = await load(bytes);
WebAssembly.instantiate = instantiate;
const bits = x => new BigUint64Array(Float64Array.of(x).buffer)[0];
const ft = m.bulk.unitIndex('ft'), meter = m.bulk.unitIndex('m');
const plain = (x) => m.f64.convert(x, m.f64.findUnit('ft'), m.f64.findUnit('m'));

// Given a column with one bad row, then the good rows equal the plain call and the bad row has code 1.
{
  const values = Float64Array.of(1, NaN, 2);
  const r = m.bulk.convert(values, ft, meter);
  assert.deepEqual(Array.from(r.status), [STATUS.OK, STATUS.INVALID_INPUT, STATUS.OK]);
  assert.ok(Number.isNaN(r.result[1]));
  for (const i of [0, 2]) assert.equal(bits(r.result[i]), bits(plain(values[i])));
}

// Given 1000 rows, then one call crosses into the module for the calculation, not 1000.
{
  const n = 1000;
  const values = Float64Array.from({ length: n }, (_, i) => i * 0.25);
  for (const k of Object.keys(calls)) delete calls[k];
  const r = m.bulk.convert(values, ft, meter);
  assert.equal(calls.rm_unitsglue_wasm_call_batch, 1);
  assert.equal(calls.rm_unitsglue_wasm_call ?? 0, 0);
  assert.equal(r.result.length, n);
  // Given a constant input, then each result equals the call with the constant repeated.
  const rep = m.bulk.convert(values, new Float64Array(n).fill(ft), new Float64Array(n).fill(meter));
  for (let i = 0; i < n; i++) {
    assert.equal(bits(r.result[i]), bits(rep.result[i]));
    assert.equal(r.status[i], 0);
  }
}

// Given an empty column or a wrong length, then the outcome is the one of the C call:
// 0 rows is a result of length 0; two columns of different length (neither 1) is a bad call.
{
  const empty = m.bulk.convert(new Float64Array(0), new Float64Array(0), new Float64Array(0));
  assert.equal(empty.result.length, 0);
  assert.equal(empty.status.length, 0);
  assert.throws(() => m.bulk.convert(Float64Array.of(1, 2, 3), Float64Array.of(ft, ft), meter),
    e => e instanceof UnitsGlueError && e.status === STATUS.BAD_CALL);
  assert.throws(() => m.bulk.convert(Float64Array.of(1), Float64Array.of(ft)),
    e => e instanceof UnitsGlueError && e.status === STATUS.BAD_CALL);
}

// The other two functions of the table.
{
  const r = m.bulk.convertU(Float64Array.of(1, 2), Float64Array.of(0.1, -1), ft, meter);
  assert.deepEqual(Array.from(r.status), [0, STATUS.INVALID_INPUT]);
  const f = m.bulk.factorValue(Float64Array.of(meter));
  assert.equal(f.value[0], 1);
  assert.throws(() => m.bulk.unitIndex('no such unit'), UnitsGlueError);
}
console.log('wasm bulk ok');
