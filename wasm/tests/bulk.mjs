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

// Given a column with one bad row, when the options object asks for statistics, then the named fields
// equal a plain sum of the results (the module calculates them), and the results do not change.
{
  const n = 1000;
  const values = Float64Array.from({ length: n }, (_, i) => (i % 37) * 0.25 + i * 0.001);
  values[7] = NaN;
  const plainRun = m.bulk.convert(values, ft, meter);
  const r = m.bulk.convert(values, ft, meter, { statistics: true });
  assert.deepEqual(Array.from(r.result), Array.from(plainRun.result).map((v, i) => (i === 7 ? NaN : v)).map((v, i) => (i === 7 ? r.result[7] : v)));
  assert.equal(plainRun.statistics, undefined);
  const good = Array.from(r.result).filter((_, i) => r.status[i] === 0);
  const mean = good.reduce((a, b) => a + b, 0) / good.length;
  const sd = Math.sqrt(good.reduce((a, b) => a + (b - mean) ** 2, 0) / (good.length - 1));
  const near = (a, b) => Math.abs(a - b) <= 1e-9 * Math.max(1, Math.abs(b));
  const c = r.statistics.columns.result;
  assert.equal(c.count, good.length);
  assert.equal(c.failed, 1);
  assert.ok(near(c.mean, mean) && near(c.stdDev, sd));
  assert.equal(c.min, Math.min(...good));
  assert.equal(c.max, Math.max(...good));
  assert.equal(r.result[c.minRow], c.min);
  assert.equal(r.result[c.maxRow], c.max);

  // Given two halves, when mergeStatistics runs, then it equals the statistics of the joined input.
  const a = m.bulk.convert(values.slice(0, 400), ft, meter, { statistics: true, firstRow: 0 });
  const b = m.bulk.convert(values.slice(400), ft, meter, { statistics: true, firstRow: 400 });
  const merged = m.bulk.mergeStatistics(a.statistics, b.statistics).columns.result;
  assert.equal(merged.count, c.count);
  assert.equal(merged.failed, c.failed);
  assert.ok(near(merged.mean, c.mean) && near(merged.stdDev, c.stdDev));
  assert.equal(merged.minRow, c.minRow);
  assert.equal(merged.maxRow, c.maxRow);
  // Chunks into one statistics object give the same result.
  const first = m.bulk.convert(values.slice(0, 400), ft, meter, { statistics: true });
  const second = m.bulk.convert(values.slice(400), ft, meter, { statistics: first.statistics, firstRow: 400 });
  assert.equal(second.statistics.columns.result.count, c.count);
  assert.ok(near(second.statistics.columns.result.mean, c.mean));

  // Given an empty input or one element, then the fields are the edge case of the Rust result.
  const e = m.bulk.convert(new Float64Array(0), ft, meter, { statistics: true }).statistics.columns.result;
  assert.equal(e.count, 0);
  assert.equal(e.failed, 0);
  assert.ok(Number.isNaN(e.mean) && Number.isNaN(e.stdDev) && Number.isNaN(e.min) && Number.isNaN(e.max));
  const one = m.bulk.convert(Float64Array.of(2), ft, meter, { statistics: true });
  const o = one.statistics.columns.result;
  assert.equal(o.count, 1);
  assert.equal(o.mean, one.result[0]);
  assert.ok(Number.isNaN(o.stdDev));
  assert.equal(o.min, o.max);
}
