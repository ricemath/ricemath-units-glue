// Tests of the Google Sheets script file: built from the gate module, run in a bare node:vm context.
import test from 'node:test';
import assert from 'node:assert/strict';
import vm from 'node:vm';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, statSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, dirname, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const wasmPath = process.argv[2] ?? 'target/wasm/units-glue.wasm';
const dir = mkdtempSync(join(tmpdir(), 'sheets-'));
const build = out => execFileSync('node', [resolve(here, '../build.mjs'), wasmPath, out]);
const fileA = join(dir, 'a.js'), fileB = join(dir, 'b.js');
build(fileA);
build(fileB);
const source = readFileSync(fileA, 'utf8');
const { load } = await import(pathToFileURL(resolve(here, '../../wasm/js/units-glue.js')).href);
const engine = await load(readFileSync(wasmPath));

/** A context with only WebAssembly (or nothing) and a stand-in Utilities. */
function sheet(withWasm = true) {
  const sleeps = [];
  const ctx = vm.createContext(withWasm ? { WebAssembly, Utilities: { sleep: ms => sleeps.push(ms) } }
    : { WebAssembly: undefined, Utilities: { sleep: ms => sleeps.push(ms) } });
  vm.runInContext(source, ctx);
  return { ctx, sleeps, call: (name, ...args) => ctx[name](...args) };
}
const bits = x => Buffer.from(new Float64Array([x]).buffer).toString('hex');
const message = fn => { try { fn(); } catch (e) { return e.message; } return null; };
const pairs = [['psi', 'Pa'], ['ft', 'm'], ['mi', 'km'], ['degC', 'K'], ['degF', 'degC'], ['lbf', 'N']];
const inputs = Array.from({ length: 1000 }, (_, i) => [i * 0.73 + 0.1, ...pairs[i % pairs.length]]);

test('Given the gate module, when the build runs two times, then the files are equal, small and plain', () => {
  assert.deepEqual(readFileSync(fileA), readFileSync(fileB));
  assert.ok(statSync(fileA).size < 1024 * 1024);
  assert.doesNotMatch(source, /\b(import|export|require|Promise|async|fetch|TextEncoder|TextDecoder|atob|Buffer)\b/);
});

test('Given only WebAssembly, when RM_CONVERT runs on 1,000 inputs, then the bits equal units-glue.js', () => {
  const { call } = sheet();
  assert.equal(call('RM_CONVERT', 30, 'psi', 'Pa'), engine.f64.convertText(30, 'psi', 'Pa'));
  for (const [v, f, t] of inputs) {
    assert.equal(bits(call('RM_CONVERT', v, f, t)), bits(engine.f64.convertText(v, f, t)));
  }
  for (const [f, t] of pairs) {
    const column = inputs.map(i => i[0]);
    const range = call('RM_CONVERT', column.map(v => [v]), f, t);
    assert.equal(range.length, 1000);
    column.forEach((v, i) => assert.equal(bits(range[i][0]), bits(engine.f64.convertText(v, f, t))));
  }
  const grid = call('RM_CONVERT', [[1, 2, 3], [4, 5, 6]], 'ft', 'm');
  assert.deepEqual(Array.from(grid, r => r.length), [3, 3]);
});

test('Given a unit with a character outside ASCII, when RM_CONVERT runs, then it is a plain unit error', () => {
  assert.match(message(() => sheet().call('RM_CONVERT', 1, 'm', 'Pä€😀')), /^RM_CONVERT: to_unit "Pä€😀" is not a known unit\.$/);
});

test('Given a wrong argument, when RM_CONVERT runs, then it throws a plain sentence naming the argument', () => {
  const { call } = sheet();
  assert.equal(message(() => call('RM_CONVERT', 1, 'psi', 'Pq')), 'RM_CONVERT: to_unit "Pq" is not a known unit.');
  assert.equal(message(() => call('RM_CONVERT', 1, 'Pq', 'Pa')), 'RM_CONVERT: from_unit "Pq" is not a known unit.');
  assert.match(message(() => call('RM_CONVERT', 1, 'psi', 'm')), /^RM_CONVERT: from_unit "psi" and to_unit "m" measure different things/);
  assert.match(message(() => call('RM_CONVERT', 'abc', 'psi', 'Pa')), /^RM_CONVERT: value is text "abc"\. Give a number\.$/);
  assert.match(message(() => call('RM_CONVERT', '', 'psi', 'Pa')), /^RM_CONVERT: value is empty\./);
  assert.match(message(() => call('RM_CONVERT', undefined, 'psi', 'Pa')), /^RM_CONVERT: value is empty\./);
  assert.match(message(() => call('RM_CONVERT', 1, 5, 'Pa')), /^RM_CONVERT: from_unit must be one text cell/);
  assert.match(message(() => call('RM_CONVERT', 1, 'psi', '')), /^RM_CONVERT: to_unit is empty\./);
  assert.match(message(() => call('RM_CONVERT', NaN, 'psi', 'Pa')), /^RM_CONVERT: value is not a finite number/);
  assert.equal(message(() => call('RM_CONVERT', [[1, 2], [3, '']], 'psi', 'Pa')),
    'RM_CONVERT: value in row 2, column 2 is empty. Give a number.');
  assert.match(message(() => call('RM_CONVERT', [[1, 'x']], 'psi', 'Pa')), /^RM_CONVERT: value in row 1, column 2 is text "x"/);
});

test('Given a context without WebAssembly, when RM_CONVERT runs, then the engine message is thrown', () => {
  assert.equal(message(() => sheet(false).call('RM_CONVERT', 1, 'psi', 'Pa')),
    'RM_CONVERT: the ricemath engine did not load in this spreadsheet.');
});

test('Given the built file, when RM_UNITS_TEST runs, then seven lines and zero different cases', () => {
  const table = sheet().call('RM_UNITS_TEST');
  assert.equal(table.length, 7);
  assert.ok(table.every(r => r.length === 2));
  assert.deepEqual(Array.from(table[0]), ['typeof WebAssembly', 'object']);
  assert.deepEqual(Array.from(table[1]), ['typeof WebAssembly.Module', 'function']);
  assert.deepEqual(Array.from(table[2]), ['typeof TextEncoder', 'undefined']);
  assert.match(table[5][0], /^cases that differ in any bit \(of 200\)$/);
  assert.equal(table[5][1], 0);
  assert.equal(table[6][1], statSync(fileA).size);
});

test('Given a number of seconds, when RM_UNITS_TEST_DELAY runs, then it sleeps and returns them', () => {
  const { call, sleeps } = sheet();
  assert.equal(call('RM_UNITS_TEST_DELAY', 5), 5);
  assert.deepEqual(Array.from(sleeps), [5000]);
});

test('Given the built file, then every global name is a custom function or an RM_UG_ helper ending with _', () => {
  const ctx = vm.createContext({ WebAssembly, Utilities: { sleep() {} } });
  const before = new Set(Object.getOwnPropertyNames(ctx));
  vm.runInContext(source, ctx);
  const names = Object.getOwnPropertyNames(ctx).filter(n => !before.has(n));
  for (const n of names) {
    assert.ok(['RM_CONVERT', 'RM_UNITS_TEST', 'RM_UNITS_TEST_DELAY'].includes(n) || /^RM_UG_.*_$/.test(n), n);
  }
});
