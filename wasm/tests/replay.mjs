// Replay the native ABI transcript; compare every result bit, including NaN payloads.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, STATUS, UnitsGlueError } from '../js/units-glue.js';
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
const functions = new Set(), counts = {exact: 0, f64: 0, f32: 0};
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
// Independent ABI encoders: keep this separate from the wrapper's private codecs.
const text = value => Array.from(new TextEncoder().encode(value));
const lp = value => [text(value).length, ...text(value)];
const limbs = value => [0n, 32n, 64n, 96n].map(s => Number(BigInt.asUintN(128, value) >> s & 0xffffffffn));
const rat = value => [...limbs(value.num), ...limbs(value.den)];
const unit = value => [...value.exponents, value.pi,
  ...limbs(value.factor_num), ...limbs(value.factor_den),
  ...limbs(value.offset_num), ...limbs(value.offset_den), value.value];
const conversion = value => [...rat(value.ratio), value.pi, ...rat(value.zero)];
const row = value => [value.role, ...unit(value.unit), ...lp(value.krate), ...lp(value.function),
  ...lp(value.variant), ...lp(value.name), ...lp(value.stated), ...lp(value.expression)];
const scalar = value => [value];
const prefix = value => [value.exponent, ...lp(value.symbol), ...text(value.name)];
const rows = values => [values.length, ...values.flatMap(row)];

// Given either precision, every named adapter agrees bit for bit with raw dispatch.
function namedAdapters(f) {
  const metre = f.findUnit('m'), foot = f.findUnit('ft'), square = f.parseUnit('ft^2');
  const args = f.arguments('ricemath-psychro', 'calc_from_rel_hum', 'si');
  const argument = args.find(a => a.unit.offset_num === 0n);
  assert.ok(argument);
  const cases = [
    ['product', 'product', [metre, foot], [...unit(metre), ...unit(foot)], unit],
    ['quotient', 'quotient', [foot, metre], [...unit(foot), ...unit(metre)], unit],
    ['power', 'power', [foot, -2], [...unit(foot), -2], unit],
    ['root', 'root', [square, 2], [...unit(square), 2], unit],
    ['factorValue', 'factor_value', [foot], unit(foot), scalar],
    ['conversion', 'conversion', [foot, metre], [...unit(foot), ...unit(metre)], conversion],
    ['convert', 'convert', [-17.375, foot, metre], [-17.375, ...unit(foot), ...unit(metre)], scalar],
    ['convertExact', 'convert_exact', [{num: -139n, den: 8n}, foot, metre],
      [...rat({num: -139n, den: 8n}), ...unit(foot), ...unit(metre)], rat],
    ['formatBase', 'format_base', [square.exponents, 64], [...square.exponents, 64], text],
    ['symbolOf', 'symbol_of', [foot], unit(foot), text],
    ['findUnit', 'find_unit', ['ft'], text('ft'), unit],
    ['findPrefix', 'find_prefix', ['µ'], text('µ'), prefix],
    ['parseUnit', 'parse_unit', ['ft^2'], text('ft^2'), unit],
    ['convertText', 'convert_text', [-17.375, 'ft', 'm'], [-17.375, ...lp('ft'), ...text('m')], scalar],
    ['arguments', 'arguments', ['ricemath-psychro', 'calc_from_rel_hum', 'si'],
      [...lp('ricemath-psychro'), ...lp('calc_from_rel_hum'), ...text('si')], rows],
    ['findArgument', 'find_argument', [argument.krate, argument.function, argument.variant, argument.name],
      [...lp(argument.krate), ...lp(argument.function), ...lp(argument.variant), ...text(argument.name)], row],
    ['checkArgument', 'check_argument', [argument, argument.unit],
      [...unit(argument.unit), ...unit(argument.unit)], conversion],
  ];
  assert.deepEqual(cases.map(c => c[0]).sort(), Object.keys(f).filter(k => k !== 'call').sort());
  assert.deepEqual(cases.map(c => c[1]).sort(), [...m.functionNames].sort());
  for (const [member, raw, input, encoded, output] of cases) {
    assert.equal(hexes(output(f[member](...input))), hexes(f.call(raw, encoded)), member);
  }
}
for (const f of [m.f64, m.f32]) namedAdapters(f);
console.log(`wasm replay: ${lines.length} fixture rows with equal bits; all 17 named adapters, both precisions`);
