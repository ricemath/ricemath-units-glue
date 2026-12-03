// Replay the native ABI transcript; compare every result bit, including NaN payloads.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, UnitsGlueError } from '../js/units-glue.js';

const module = await WebAssembly.compile(readFileSync(process.argv[2] ?? 'target/wasm/units-glue.wasm'));
assert.deepEqual(WebAssembly.Module.imports(module), [], 'module must have no imports');
const m = await load(module);
const view = new DataView(new ArrayBuffer(8));
const bits = value => {
  view.setFloat64(0, value, true);
  return view.getBigUint64(0, true).toString(16).padStart(16, '0');
};
const numbers = text => text === '-' ? [] : text.split(',').map(hex => {
  assert.match(hex, /^[0-9a-f]{16}$/);
  view.setBigUint64(0, BigInt(`0x${hex}`), true);
  return view.getFloat64(0, true);
});
const hexes = values => values.length ? values.map(bits).join(',') : '-';
const lines = readFileSync(process.argv[3] ?? 'target/wasm/fixture_results.tsv', 'utf8').trimEnd().split('\n');
const end = lines.pop()?.match(/^END (\d+)$/);
assert.ok(end, 'missing END count');
assert.equal(lines.length, Number(end[1]), 'row count differs from END');
const seen = new Set(), functions = new Set(), counts = {exact: 0, f64: 0, f32: 0};
let differences = 0;
for (const line of lines) {
  const columns = line.split('\t');
  assert.equal(columns.length, 8, 'invalid R columns');
  const [tag, type, number, caseNumber, args, expected, status, field] = columns;
  assert.equal(tag, 'R');
  assert.ok(Object.hasOwn(counts, type), `unknown type ${type}`);
  assert.match(number, /^\d+$/);
  const f = Number(number);
  assert.ok(f < m.functionNames.length, `unknown function ${f}`);
  assert.equal(Number(caseNumber), ++counts[type], 'case numbers must be consecutive');
  const key = `${type}/${caseNumber}`;
  assert.ok(!seen.has(key), `duplicate row ${key}`);
  seen.add(key);
  functions.add(f);
  numbers(expected); // Validate output bits even for expected errors.
  assert.match(status, /^\d+$/);
  assert.notEqual(Number(status), 100, 'native BadCall');
  let actual = [], code = 0, detail = '-';
  try {
    actual = m[type === 'f32' ? 'f32' : 'f64'].call(m.functionNames[f], numbers(args));
  } catch (error) {
    if (!(error instanceof UnitsGlueError)) throw error;
    code = error.status;
    detail = error.input || '-';
  }
  const result = hexes(actual);
  if (code !== Number(status) || detail !== field || result !== expected) {
    if (differences++ < 20) console.error(`${type} ${f} ${caseNumber}: status ${code}/${status}, ` +
      `field ${detail}/${field}, bits ${result}/${expected}`);
  }
}
for (let f = 0; f < m.functionNames.length; f++) assert.ok(functions.has(f), `no line for function ${f}`);
for (const count of Object.values(counts)) assert.ok(count > 0, 'missing fixture type');
if (differences) throw new Error(`${differences} fixture differences (at most 20 printed)`);

// Three named adapters independently agree with the raw call in both precisions.
const text = value => Array.from(new TextEncoder().encode(value));
for (const f of [m.f64, m.f32]) {
  const from = text('ft'), to = text('m');
  assert.equal(bits(f.convertText(1, 'ft', 'm')), bits(f.call('convert_text', [1, from.length, ...from, ...to])[0]));
  const unit = f.findUnit('ft');
  assert.equal(bits(f.factorValue(unit)), bits(f.call('factor_value', f.call('find_unit', from))[0]));
  const dims = unit.exponents;
  assert.equal(f.formatBase(dims, 64), new TextDecoder().decode(Uint8Array.from(f.call('format_base', [...dims, 64]))));
}
console.log(`wasm replay: ${lines.length} fixture rows with equal bits`);
