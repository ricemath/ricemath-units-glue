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
// The whole-task call has no fixture row (the fixtures are generated); wasm/tests/table.mjs and the
// named adapter below prove it. Every other function needs a fixture line.
const wholeTask = new Set(['convert_table']);
for (let f = 0; f < m.functionNames.length; f++) {
  assert.ok(functions.has(f) || wholeTask.has(m.functionNames[f]), `no line for function ${f}`);
}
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
const table = v => [v.converted, v.failed, v.firstFailed === null ? 0 : 1, v.firstFailed ?? 0,
  ...v.dimension, ...v.values, ...v.errors.map(c => c ?? 0)];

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
    ['convertTable', 'convert_table', [{values: [68, 1, 2, 300], fromUnits: ['degF', 'kg', 'xyz', 'K'], toUnit: 'K'}],
      [4, 68, 1, 2, 300, ...lp('K'), ...lp('degF'), ...lp('kg'), ...lp('xyz'), ...lp('K')], table],
  ];
  assert.deepEqual(cases.map(c => c[1]).sort(), [...m.functionNames].sort());
  // Explicit forms have the same raw module calls; compare against the selected precision.
  cases.push(
    ['factorValueF32', 'factor_value', [foot], unit(foot), scalar, m.f32],
    ['convertF32', 'convert', [3, foot, metre], [3, ...unit(foot), ...unit(metre)], scalar, m.f32],
    ['convertRatio', 'convert', [{num: 3n, den: 2n}, foot, metre], [1.5, ...unit(foot), ...unit(metre)], scalar, m.f64],
    ['convertI64', 'convert', [3n, foot, metre], [3, ...unit(foot), ...unit(metre)], scalar, m.f64],
    ['convertTextF32', 'convert_text', [3, 'ft', 'm'], [3, ...lp('ft'), ...text('m')], scalar, m.f32],
    ['convertTextRatio', 'convert_text', [{num: 3n, den: 2n}, 'ft', 'm'], [1.5, ...lp('ft'), ...text('m')], scalar, m.f64],
    ['convertTextI64', 'convert_text', [3n, 'ft', 'm'], [3, ...lp('ft'), ...text('m')], scalar, m.f64],
    ['convertTableF32', 'convert_table', [{values: [3], fromUnits: ['ft'], toUnit: 'm'}],
      [1, 3, ...lp('m'), ...lp('ft')], table, m.f32],
  );
  assert.deepEqual(cases.map(c => c[0]).sort(), Object.keys(f).filter(k => k !== 'call').sort());
  for (const [member, raw, input, encoded, output, precision = f] of cases) {
    assert.equal(hexes(output(f[member](...input))), hexes(precision.call(raw, encoded)), member);
  }
}
for (const f of [m.f64, m.f32]) namedAdapters(f);


// Given fresh definition-based inputs, O is independent of dispatch and the named adapters.
const rational = (num, den = 1n) => ({num, den});
const identity = {ratio: rational(1n), pi: 0, zero: rational(0n)};
const specUnit = (exponents, num = 1n, den = 1n, pi = 0) => ({exponents, pi,
  factor_num: num, factor_den: den, offset_num: 0n, offset_den: 1n,
  value: Number(num) / Number(den) * Math.PI ** pi});
const length = [0, 1, 0, 0, 0, 0, 0];
const dimensionless = [0, 0, 0, 0, 0, 0, 0];
function exactUnit(actual, expected) {
  const {value: a, ...af} = actual, {value: e, ...ef} = expected;
  assert.deepEqual(af, ef); // Exact records have no numeric tolerance.
  assert.ok(Number.isFinite(a) && Number.isFinite(e));
}
const fixtureRows = readFileSync('tests/fixtures/values.tsv', 'utf8').split('\n')
  .filter(l => !l.startsWith('#')).map(l => l.split('\t'));
const freshRows = readFileSync('tests/sverif/generated/fresh_points.tsv', 'utf8').trimEnd().split('\n')
  .filter(l => !l.startsWith('#')).map(l => l.split('\t'));
function freshOracles(f, single) {
  const eps = single ? 2 ** -23 : Number.EPSILON, tiny = 2 ** (single ? -126 : -1022);
  const check = (y, o, scale, k, x) => {
    const bound = k * (eps * scale + tiny);
    assert.ok(Number.isFinite(y) && Math.abs(y - o) <= bound, `O: ${y} vs ${o}, B=${bound}`);
    if (x !== undefined) assert.ok(Math.abs(y - x) <= bound + Math.abs(x - o), `X: ${y} vs ${x}`);
  };
  const checkUnit = (actual, expected) => {
    exactUnit(actual, expected);
    check(actual.value, expected.value, Math.abs(expected.value), expected.pi ? 2 : 0.5);
  };
  const metre = specUnit(length), foot = specUnit(length, 381n, 1250n);
  checkUnit(f.findUnit('ft'), foot);
  checkUnit(f.parseUnit('ft*ft/ft'), foot);
  checkUnit(f.product(foot, metre), specUnit([0, 2, 0, 0, 0, 0, 0], 381n, 1250n));
  checkUnit(f.quotient(foot, metre), specUnit(dimensionless, 381n, 1250n));
  const square = specUnit([0, 2, 0, 0, 0, 0, 0], 381n ** 2n, 1250n ** 2n);
  checkUnit(f.power(foot, 2), square);
  checkUnit(f.root(square, 2), foot);
  assert.deepEqual(f.conversion(foot, metre), {ratio: rational(381n, 1250n), pi: 0, zero: rational(0n)});
  assert.deepEqual(f.convertExact(rational(-139n, 8n), foot, metre), rational(-139n * 381n, 10000n));
  assert.equal(f.formatBase([1, 2, -3, -1, 0, 0, 0], 64), 'kg*m^2*s^-3*A^-1');
  assert.equal(f.symbolOf(foot), 'ft');
  assert.deepEqual(f.findPrefix('µ'), {symbol: 'µ', name: 'micro', exponent: -6});
  // Structural APIs have exact O checks; a numeric X route is not applicable to text/roles.
  const args = f.arguments('ricemath-psychro', 'calc_from_rel_hum', 'si');
  assert.ok(args.some(a => a.role === 0) && args.some(a => a.role === 1));
  for (const a of args) {
    const coherent = f.parseUnit(a.expression);
    exactUnit(a.unit, coherent);
  }
  for (const a of args) {
    assert.ok(a.role === 0 || a.role === 1);
    assert.equal(a.krate, 'ricemath-psychro');
    assert.equal(a.function, 'calc_from_rel_hum');
    assert.equal(a.variant, 'si');
    assert.deepEqual(f.findArgument(a.krate, a.function, a.variant, a.name), a);
    if (a.unit.offset_num === 0n) assert.deepEqual(f.checkArgument(a, a.unit), identity);
  }
  // Retained fresh O values were generated by Fraction/mpmath, never by this wrapper.
  let conversions = 0, factors = 0;
  for (const [name, v, from, to, o, scale, k] of freshRows) {
    if (name === 'factor_value') {
      check(f.factorValue(f.parseUnit(from)), Number(o), Number(scale), Number(k));
      factors++;
    } else if (name === (single ? 'convert_f32' : 'convert')) {
      check(f.convertText(Number(v), from, to), Number(o), Number(scale), Number(k));
      const a = f.findUnit(from), b = f.findUnit(to);
      // Named unit inputs exclude affine scales by the published ABI contract.
      if (a.offset_num === 0n && b.offset_num === 0n)
        check(f.convert(Number(v), a, b), Number(o), Number(scale), Number(k));
      conversions++;
    }
  }
  assert.ok(conversions >= 5 && factors === 4);
  // New inputs, independent O definitions, generated scipy.constants X factors.
  // X is propagated from reference factors, not taken from a crate/native result.
  for (const [symbol, base, num, den, pi] of [
    ['ft', 'm', 381n, 1250n, 0], ['mi', 'm', 201168n, 125n, 0], ['deg', 'rad', 1n, 180n, 1],
  ]) {
    const reference = fixtureRows.find(r => r[0] === 'factor_value' && r[2] === symbol && r[3] === '-');
    assert.ok(reference && reference[7] !== '-', `missing generated X for ${symbol}`);
    const factor = Number(num) / Number(den) * Math.PI ** pi, xFactor = Number(reference[7]);
    const u = f.findUnit(symbol), b = f.findUnit(base);
    check(f.factorValue(u), factor, Math.abs(factor), pi ? 2 : 0.5, xFactor);
    if (symbol === 'ft') {
      for (const result of [f.product(u, u), f.power(u, 2), f.parseUnit('ft^2')])
        check(result.value, factor ** 2, factor ** 2, 0.5, xFactor ** 2);
      for (const result of [f.quotient(u, b), f.root(f.power(u, 2), 2)])
        check(result.value, factor, factor, 0.5, xFactor);
    }
    for (const value of [-77.125, 13.375]) {
      const o = value * factor, x = value * xFactor;
      for (const y of [f.convert(value, u, b), f.convertText(value, symbol, base)])
        check(y, o, Math.abs(value) * factor, pi ? 8 : 4, x);
    }
  }
}
for (const [f, single] of [[m.f64, false], [m.f32, true]]) freshOracles(f, single);

// Given all statuses, mapping and constructor retention are checked even for kinds
// unreachable in safe calls (null_pointer, panic and unknown); no artificial wasm panic.
const statusNames = ['ok', 'invalid_input', 'syntax', 'unknown_unit', 'prefix_not_allowed',
  'affine_in_compound', 'dimension_mismatch', 'no_value', 'null_pointer', 'panic', 'unknown'];
const ctext = ptr => {
  const bytes = new Uint8Array(m.exports.memory.buffer, ptr);
  return new TextDecoder().decode(bytes.subarray(0, bytes.indexOf(0)));
};
assert.deepEqual(STATUS, {OK: 0, INVALID_INPUT: 1, SYNTAX: 2, UNKNOWN_UNIT: 3,
  PREFIX_NOT_ALLOWED: 4, AFFINE_IN_COMPOUND: 5, DIMENSION_MISMATCH: 6, NO_VALUE: 7,
  NULL_POINTER: 8, PANIC: 9, UNKNOWN_ERROR: 10, BAD_CALL: 100});
for (const status of [...Array.from({length: 11}, (_, i) => i), 100]) {
  const code = status === 100 ? 'bad_call' : statusNames[status];
  assert.equal(ctext(m.exports.rm_unitsglue_wasm_status_name(status)), code);
  if (status > 0) {
    const error = new UnitsGlueError(status, code, 'value', 'retained reason');
    assert.ok(error instanceof Error);
    assert.deepEqual([error.name, error.status, error.code, error.input, error.reason, error.message],
      ['UnitsGlueError', status, code, 'value', 'retained reason', `${code} (value): retained reason`]);
    if (status !== 100)
      assert.equal(ctext(m.exports.rm_unitsglue_wasm_status_name(status + 512)), code);
  }
}
function adverseCalls(f) {
  const metre = f.findUnit('m');
  const failure = (action, status, input, reason) => {
    let saved;
    assert.throws(action, e => {
      assert.ok(e instanceof UnitsGlueError);
      assert.equal(e.status, status);
      assert.equal(e.code, status === 100 ? 'bad_call' : statusNames[status & 255]);
      assert.equal(e.input, input);
      assert.match(e.reason, reason);
      if (status !== 100) {
        const ptr = m.exports.rm_unitsglue_wasm_error_ptr();
        assert.equal(new DataView(m.exports.memory.buffer).getInt32(ptr, true), status);
        assert.equal(e.input, ctext(ptr + 48));
        assert.equal(e.reason, ctext(ptr + 80));
      }
      assert.equal(e.message, `${e.code}${input ? ` (${input})` : ''}${e.reason ? `: ${e.reason}` : ''}`);
      saved = [e, e.status, e.code, e.input, e.reason];
      return true;
    });
    f.findUnit('m'); // Error fields are copied, not views overwritten by the next call.
    assert.deepEqual([saved[0].status, saved[0].code, saved[0].input, saved[0].reason], saved.slice(1));
  };
  failure(() => f.convert(NaN, metre, metre), 257, 'value', /finite/);
  failure(() => f.root(metre, 0), 513, 'n', /positive|greater|0/);
  failure(() => f.parseUnit('m^'), 2, '', /exponent|integer/);
  failure(() => f.parseUnit('unknown'), 3, '', /^$/);
  failure(() => f.parseUnit('kft'), 4, '', /^$/);
  failure(() => f.parseUnit('degC*m'), 5, '', /^$/);
  failure(() => f.convertText(1, 'm', 's'), 6, '', /^$/);
  failure(() => f.parseUnit('Qm^2'), 7, '', /large|represent|range|fit/);
  failure(() => f.call('root', []), 100, '', /too few values/);
  failure(() => f.call('root', [...unit(metre), 1.5]), 100, '', /not an integer/);
  failure(() => f.call('absent', []), 100, '', /unknown function: absent/);
  failure(() => f.findUnit(), 100, '', /wrong argument count/);
  failure(() => f.findUnit(1), 100, '', /expected text/);
  failure(() => f.formatBase([], 64), 100, '', /seven exponents/);
  failure(() => f.product({...metre, exponents: []}, metre), 100, '', /seven exponents/);
  for (const num of [1n << 127n, -(1n << 127n) - 1n, 1])
    failure(() => f.convertExact({num, den: 1n}, metre, metre), 100, '', /i128 bigint/);
}
for (const f of [m.f64, m.f32]) adverseCalls(f);

// Given signed i128 and i32 boundaries, exact fields survive both transport modes.
function boundaryRecords(f) {
  const max = (1n << 127n) - 1n, min = -(1n << 127n);
  const one = specUnit(dimensionless);
  for (const num of [-max, max, -(1n << 96n) - 17n, (1n << 96n) + 17n]) {
    const value = rational(num);
    assert.deepEqual(f.convertExact(value, one, one), value);
    assert.equal(hexes(rat(value)), hexes(f.call('convert_exact', [...rat(value), ...unit(one), ...unit(one)])));
  }
  const reducedMin = f.convertExact(rational(min, 2n), one, one);
  assert.deepEqual(reducedMin, rational(-(1n << 126n)));
  assert.throws(() => f.convertExact(rational(min), one, one), e => e instanceof UnitsGlueError && e.status === 7);
  for (const exponents of [[-2147483648, 2147483647, -3, 4, -5, 6, -7], [7, -6, 5, -4, 3, -2, 1]]) {
    const u = specUnit(exponents, max, max - 1n, -4);
    exactUnit(f.product(u, one), u);
    exactUnit(f.quotient(u, one), u);
    assert.deepEqual(f.conversion(u, {...u, factor_num: max - 1n, factor_den: max - 1n}),
      {ratio: rational(max, max - 1n), pi: 0, zero: rational(0n)});
  }
  // Affine records are output-only; exact signed offsets and pi remain inspectable.
  const celsius = f.findUnit('degC'), fahrenheit = f.findUnit('degF');
  assert.deepEqual([celsius.offset_num, celsius.offset_den], [5463n, 20n]);
  assert.deepEqual([fahrenheit.offset_num, fahrenheit.offset_den], [45967n, 100n]);
  assert.equal(f.findUnit('deg').pi, 1);
  const records = f.arguments('ricemath-psychro', 'calc_from_rel_hum', 'si');
  for (const role of [0, 1]) assert.ok(records.some(a => a.role === role));
  for (const a of records) {
    assert.deepEqual(f.findArgument(a.krate, a.function, a.variant, a.name), a);
    assert.ok(Object.isFrozen(a) && Object.isFrozen(a.unit) && Object.isFrozen(a.unit.exponents));
  }
  const saved = records.map(a => row(a));
  m.exports.memory.grow(1);
  f.findUnit('ft');
  assert.deepEqual(records.map(a => row(a)), saved);
}
for (const f of [m.f64, m.f32]) boundaryRecords(f);
// Inject only transport statuses that safe ordinary calls cannot produce. The real
// module supplies memory and names; load's actual throw path must copy every field.
const instantiate = WebAssembly.instantiate;
let injectedStatus = 8;
try {
  WebAssembly.instantiate = async (...args) => {
    const instance = await instantiate(...args);
    const exports = {...instance.exports};
    for (const name of ['call', 'call_f32']) exports[`rm_unitsglue_wasm_${name}`] = () => {
      const ptr = exports.rm_unitsglue_wasm_error_ptr();
      const bytes = new Uint8Array(exports.memory.buffer, ptr, 208);
      bytes.fill(0);
      bytes.set(text('transport_input'), 48);
      bytes.set(text('transport reason'), 80);
      return injectedStatus;
    };
    return {exports};
  };
  const injected = await load(module);
  for (const status of [8, 9, 10]) {
    injectedStatus = status;
    for (const f of [injected.f64, injected.f32]) {
      assert.throws(() => f.findUnit('m'), e => {
        assert.ok(e instanceof UnitsGlueError);
        assert.deepEqual([e.status, e.code, e.input, e.reason],
          [status, statusNames[status], 'transport_input', 'transport reason']);
        return true;
      });
    }
  }
} finally {
  WebAssembly.instantiate = instantiate;
}
console.log(`wasm replay: ${lines.length} fixture rows with equal bits; all 18 named adapters, both precisions`);
console.log('wasm fresh O/X, status/error retention and signed record boundaries: both precisions passed');
