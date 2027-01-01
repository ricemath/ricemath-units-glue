// Number-form coverage is derived independently from the shared list.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { load, UnitsGlueError } from '../js/units-glue.js';
const m = await load(readFileSync(process.argv[2] ?? 'target/wasm/units-glue.wasm'));
const rows = readFileSync('docs/number-forms.tsv', 'utf8').trimEnd().split('\n').map(l => l.split('\t'));
const header = rows.shift();
const list = rows.map(r => Object.fromEntries(header.map((h, i) => [h, r[i]])));
const outcome = fn => {
  try { return fn(); } catch (error) {
    if (!(error instanceof UnitsGlueError)) throw error;
    return {status: error.status, code: error.code, input: error.input, reason: error.reason};
  }
};
const camel = s => s.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
const page = readFileSync('wasm/js/README.md', 'utf8');
const examples = {
  factor_value: () => [m.f64.findUnit('ft')],
  convert: () => [32, m.f64.parseUnit('degF'), m.f64.parseUnit('degC')],
  convert_text: () => [1000, 'm', 'km'],
  convert_table: () => [{values: [12, 3, 250], fromUnits: ['in', 'ft', 'cm'], toUnit: 'm'}],
};
for (const row of list) {
  for (const [form, suffix] of [['f32', 'F32'], ['ratio', 'Ratio'], ['integer', 'I64']]) {
    if (row[form] === '-') continue;
    test(`Given ${row.function} ${form}, when called with the list example, then it agrees`, () => {
      const name = camel(row.function) + suffix;
      if (!examples[row.function]) {
        assert.ok(page.includes(`\`${row.function}\``) && page.includes('not bound'), name);
        return;
      }
      for (const precision of [m.f64, m.f32]) {
        assert.equal(typeof precision[name], 'function', name);
        const args = examples[row.function]();
        const expected = outcome(() => (form === 'f32' ? m.f32 : m.f64)[camel(row.function)](...args));
        if (form !== 'f32') args[0] = form === 'ratio' ? {num: BigInt(args[0]), den: 1n} : BigInt(args[0]);
        assert.deepEqual(outcome(() => precision[name](...args)), expected, name);
      }
    });
  }
}
test('Given invalid ratios and integers, when rounded forms run, then they fail without rounding', () => {
  for (const p of [m.f64, m.f32]) {
    for (const name of ['convertRatio', 'convertTextRatio', 'convertI64', 'convertTextI64']) {
      const tail = name.startsWith('convertText') ? ['m', 'm'] : [p.findUnit('m'), p.findUnit('m')];
      for (const value of [2n ** 53n + 1n, 2n ** 63n, -(2n ** 63n) - 1n]) {
        assert.throws(() => p[name](value, ...tail), UnitsGlueError);
      }
      if (name.endsWith('Ratio')) {
        for (const value of [{num: 1n, den: 0n}, {num: 2n ** 63n, den: 2n}, {num: 2n ** 53n + 1n, den: 1n}, {num: 2n, den: 2n ** 63n}, {num: 1, den: 2n}, null]) {
          assert.throws(() => p[name](value, ...tail), UnitsGlueError);
        }
        assert.equal(p[name](8n, ...tail), 8);
        assert.equal(p[name]({num: 1n, den: -2n}, ...tail), -0.5);
        assert.equal(p[name]({num: 2n ** 53n + 1n, den: 3n}, ...tail), 3002399751580331);
      }
    }
  }
});
test('Given f32 extremes, when suffix forms run, then inputs and outputs use single precision', () => {
  for (const p of [m.f64, m.f32]) {
    assert.throws(() => p.convertTextF32(1e40, 'm', 'm'), UnitsGlueError);
    assert.throws(() => p.convertF32(1e40, p.findUnit('m'), p.findUnit('m')), UnitsGlueError);
    assert.equal(p.convertTextF32(1 + 2 ** -25, 'm', 'm'), 1);
    assert.equal(p.convertTextF32(1, 'm', 'ft'), Math.fround(m.f32.convertText(1, 'm', 'ft')));
  }
});

test('Given linear units, when every scalar form runs, then the plain result is preserved', () => {
  const from = m.f64.findUnit('ft'), to = m.f64.findUnit('m');
  for (const p of [m.f64, m.f32]) {
    assert.equal(p.convertF32(3, from, to), m.f32.convert(3, from, to));
    assert.equal(p.convertRatio({num: 3n, den: 2n}, from, to), m.f64.convert(1.5, from, to));
    assert.equal(p.convertI64(3n, from, to), m.f64.convert(3, from, to));
    assert.deepEqual(p.convertExact({num: 2n ** 53n + 1n, den: 1n}, to, to), {num: 2n ** 53n + 1n, den: 1n});
    assert.throws(() => p.convertI64({num: 1n, den: 1n}, from, to), UnitsGlueError);
  }
});

test('Given ratios at binary rounding boundaries, when converted, then ties round to even once', () => {
  const p = m.f64;
  const values = [
    [{num: 1n, den: 10n}, 0.1],
    [{num: (1n << 53n) + 1n, den: 2n}, 2 ** 52],
    [{num: (1n << 53n) + 3n, den: 2n}, 2 ** 52 + 2],
    [{num: -((1n << 53n) + 1n), den: 2n}, -(2 ** 52)],
    [{num: 1n, den: -(1n << 63n)}, -(2 ** -63)],
    [{num: -(1n << 63n), den: -(1n << 63n)}, 1],
    [-(1n << 63n), -(2 ** 63)],
    [1n << 53n, 2 ** 53],
    [0n, 0],
  ];
  for (const [value, expected] of values) {
    assert.equal(p.convertTextRatio(value, 'm', 'm'), expected);
  }
});
