// Replay the measured conversion rows that the Rust library computed, with equal bits.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, UnitsGlueError } from '../js/units-glue.js';
const m = await load(readFileSync(process.argv[2] ?? 'target/wasm/units-glue.wasm'));
const view = new DataView(new ArrayBuffer(8));
const bits = value => {
  view.setFloat64(0, value, true);
  return view.getBigUint64(0, true).toString(16).padStart(16, '0');
};
const number = hex => {
  view.setBigUint64(0, BigInt(`0x${hex}`), true);
  return view.getFloat64(0, true);
};
const lines = readFileSync(process.argv[3] ?? 'target/wasm/measured_results.tsv', 'utf8').trimEnd().split('\n');
const end = lines.pop()?.match(/^END (\d+)$/);
assert.ok(end, 'missing END count');
assert.equal(lines.length, Number(end[1]), 'row count differs from END');
assert.ok(lines.length > 1000);
for (const line of lines) {
  const [, from, to, value, deviation, status, outValue, outDev] = line.split('\t');
  const input = { value: number(value), stdDev: number(deviation) };
  if (status === 'ok') {
    const got = m.f64.convertText(input, from, to);
    assert.deepEqual([bits(got.value), bits(got.stdDev)], [outValue, outDev], line);
  } else {
    assert.throws(() => m.f64.convertText(input, from, to),
      e => e instanceof UnitsGlueError && `${e.input} ${e.reason} ${e.message}`.includes('std_dev'), line);
  }
}
// The plain call is unchanged.
assert.equal(m.f64.convertText(2.5, 'km', 'm'), 2500);
// Unit objects take the same measured form as unit texts.
const km = m.f64.parseUnit('km'), metre = m.f64.parseUnit('m');
assert.deepEqual({ ...m.f64.convert({ value: 2, stdDev: 0.5 }, km, metre) }, { value: 2000, stdDev: 500 });
// std_dev 0 is exact; the value has the bits of the plain result.
const exact = m.f64.convertText({ value: 68, stdDev: 0 }, 'degF', 'degC');
assert.equal(exact.stdDev, 0);
assert.equal(bits(exact.value), bits(m.f64.convertText(68, 'degF', 'degC')));
// A temperature std_dev is a difference: factor only, no offset.
const diff = m.f64.convertText({ value: 68, stdDev: 1.8 }, 'degF', 'degC');
assert.ok(Math.abs(diff.stdDev - 1) < 1e-12 && Math.abs(diff.value - 20) < 1e-12);
assert.ok(Math.abs(m.f64.convertText({ value: 25, stdDev: 0.3 }, 'degC', 'K').stdDev - 0.3) < 1e-12);
// A std_dev that is negative, infinite or NaN is an error that names std_dev.
for (const bad of [-1, Infinity, -Infinity, NaN]) {
  assert.throws(() => m.f64.convertText({ value: 1, stdDev: bad }, 'm', 'km'),
    e => e instanceof UnitsGlueError && e.message.includes('std_dev'));
}
console.log(`wasm measured replay: ${lines.length} rows with equal bits, edge cases passed`);
