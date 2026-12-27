/** Named adapters for the module ABI. All unit arithmetic is performed by WebAssembly. */
/** @typedef {import('./units-glue.d.ts').Unit} Unit */
/** @typedef {import('./units-glue.d.ts').Rational} Rational */
/** @typedef {import('./units-glue.d.ts').Functions} Functions */
/** @typedef {import('./units-glue.d.ts').Loaded} Loaded */
export const STATUS = Object.freeze({
  OK: 0, INVALID_INPUT: 1, SYNTAX: 2, UNKNOWN_UNIT: 3, PREFIX_NOT_ALLOWED: 4,
  AFFINE_IN_COMPOUND: 5, DIMENSION_MISMATCH: 6, NO_VALUE: 7, NULL_POINTER: 8,
  PANIC: 9, UNKNOWN_ERROR: 10, BAD_CALL: 100,
});

export class UnitsGlueError extends Error {
  /** @param {number} status @param {string} code @param {string} input @param {string} reason */
  constructor(status, code, input = '', reason = '') {
    super(`${code}${input ? ` (${input})` : ''}${reason ? `: ${reason}` : ''}`);
    this.name = 'UnitsGlueError';
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
  }
}

// Member, module function name, argument names, argument codecs, result codec.
/** @type {ReadonlyArray<readonly [string, string, string, string, string]>} */
const MEMBERS = [
  ['product', 'product', 'a b', 'uu', 'unit'],
  ['quotient', 'quotient', 'a b', 'uu', 'unit'],
  ['power', 'power', 'u k', 'un', 'unit'],
  ['root', 'root', 'u n', 'un', 'unit'],
  ['factorValue', 'factor_value', 'u', 'u', 'number'],
  ['conversion', 'conversion', 'from to', 'uu', 'conversion'],
  ['convert', 'convert', 'value from to', 'nuu', 'number'],
  ['convertExact', 'convert_exact', 'value from to', 'ruu', 'rational'],
  ['formatBase', 'format_base', 'exponents bufferSize', 'dn', 'text'],
  ['symbolOf', 'symbol_of', 'u', 'u', 'text'],
  ['findUnit', 'find_unit', 'symbol', 't', 'unit'],
  ['findPrefix', 'find_prefix', 'symbol', 't', 'prefix'],
  ['parseUnit', 'parse_unit', 'text', 't', 'unit'],
  ['convertText', 'convert_text', 'value from to', 'nlt', 'number'],
  ['arguments', 'arguments', 'krate function variant', 'llt', 'rows'],
  ['findArgument', 'find_argument', 'krate function variant name', 'lllt', 'row'],
  ['checkArgument', 'check_argument', 'argument unit', 'au', 'conversion'],
];
// Module calls that are not in the function list: the conversion of a value with its std_dev.
/** @type {Readonly<Record<string, number>>} */
const MEASURED = Object.freeze({convert_text_measured: 18, convert_measured: 19});
/** @param {unknown} v @returns {v is {value: number, stdDev: number}} */
function isMeasured(v) {
  return typeof v === 'object' && v !== null && 'value' in v && 'stdDev' in v;
}
const encoder = new TextEncoder();
const decoder = new TextDecoder();
/** @param {string} reason @returns {never} */
function bad(reason) { throw new UnitsGlueError(STATUS.BAD_CALL, 'bad_call', '', reason); }
/** @param {bigint} n @returns {number[]} */
function limbs(n) {
  if (typeof n !== 'bigint' || BigInt.asIntN(128, n) !== n) bad('expected an i128 bigint');
  return [0n, 32n, 64n, 96n].map(s => Number((n >> s) & 0xffffffffn));
}
/** @param {Rational} r */
function rational(r) { return [...limbs(r.num), ...limbs(r.den)]; }
/** @param {Unit} u */
function unit(u) {
  if (u.exponents.length !== 7) bad('expected seven exponents');
  return [...u.exponents, u.pi, ...limbs(u.factor_num), ...limbs(u.factor_den),
    ...limbs(u.offset_num), ...limbs(u.offset_den), u.value];
}
/** @param {string} codecs @param {unknown[]} args @returns {number[]} */
function encode(codecs, args) {
  if (args.length !== codecs.length) bad('wrong argument count');
  return Array.from(codecs).flatMap((c, i) => {
    const v = args[i];
    switch (c) {
      case 'u': return unit(/** @type {Unit} */ (v));
      case 'a': return unit(/** @type {import('./units-glue.d.ts').Argument} */ (v).unit);
      case 'r': return rational(/** @type {Rational} */ (v));
      case 'd': {
        if (!Array.isArray(v) || v.length !== 7) return bad('expected seven exponents');
        return v;
      }
      case 'l': case 't': {
        if (typeof v !== 'string') return bad('expected text');
        const bytes = Array.from(encoder.encode(v));
        return c === 'l' ? [bytes.length, ...bytes] : bytes;
      }
      default: return [/** @type {number} */ (v)];
    }
  });
}

/** Decode copied results, never a live view of module memory. */
class Reader {
  /** @param {readonly number[]} values */
  constructor(values) { this.values = values; this.i = 0; }
  number() { return /** @type {number} */ (this.values[this.i++]); }
  big() {
    let n = 0n;
    for (const shift of [0n, 32n, 64n, 96n]) n |= BigInt(this.number()) << shift;
    return BigInt.asIntN(128, n);
  }
  rational() { return Object.freeze({ num: this.big(), den: this.big() }); }
  unit() {
    return Object.freeze({ exponents: Object.freeze(Array.from({length: 7}, () => this.number())),
      pi: this.number(), factor_num: this.big(), factor_den: this.big(),
      offset_num: this.big(), offset_den: this.big(), value: this.number() });
  }
  /** @param {number} n */
  text(n) {
    const bytes = this.values.slice(this.i, this.i + n);
    this.i += n;
    return decoder.decode(Uint8Array.from(bytes));
  }
  lp() { return this.text(this.number()); }
  row() {
    const role = this.number(), unit = this.unit();
    return Object.freeze({ role, unit, krate: this.lp(), function: this.lp(), variant: this.lp(),
      name: this.lp(), stated: this.lp(), expression: this.lp() });
  }
  /** @param {string} kind */
  result(kind) {
    switch (kind) {
      case 'unit': return this.unit();
      case 'rational': return this.rational();
      case 'conversion': return Object.freeze({ratio: this.rational(), pi: this.number(), zero: this.rational()});
      case 'row': return this.row();
      case 'rows': return Object.freeze(Array.from({length: this.number()}, () => this.row()));
      case 'prefix': {
        const exponent = this.number(), symbol = this.lp();
        return Object.freeze({exponent, symbol, name: this.text(this.values.length - this.i)});
      }
      case 'text': return this.text(this.values.length - this.i);
      default: return this.number();
    }
  }
}

// The bulk table: member, function name, id, result names. The ids are those of the C bulk table.
/** @type {ReadonlyArray<readonly [string, string, number, readonly string[]]>} */
const BULK = [
  ['convert', 'convert', 0, ['result']],
  ['convertU', 'convert_u', 1, ['value', 'stdDev']],
  ['factorValue', 'factor_value', 2, ['value']],
];

/** File name of the module packaged next to this file (written by wasm/build-npm.sh). */
const PACKAGED = 'units-glue.wasm';

/**
 * Read the packaged module: from the file system for a file: URL (Node), else with fetch (browser).
 * @returns {Promise<ArrayBuffer | ArrayBufferView>}
 */
async function packaged() {
  const url = new URL(PACKAGED, import.meta.url);
  if (url.protocol === 'file:') {
    // Module names in variables, so that a browser bundler does not resolve the Node modules.
    const fsName = 'node:fs/promises', urlName = 'node:url';
    const [fs, nodeUrl] = await Promise.all([import(fsName), import(urlName)]);
    return /** @type {ArrayBufferView} */ (await fs.readFile(nodeUrl.fileURLToPath(url)));
  }
  const response = await fetch(url);
  if (!response.ok) bad(`cannot fetch ${url.href}: status ${response.status}`);
  return response.arrayBuffer();
}

/**
 * Instantiate bytes or a compiled module without imports. With no argument, load the module
 * packaged next to this file (the only read; the module itself makes no network access).
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 * @returns {Promise<Loaded>}
 */
export async function load(source) {
  const input = source ?? await packaged();
  const module = input instanceof WebAssembly.Module ? input :
    await WebAssembly.compile(/** @type {BufferSource} */ (input));
  const instance = await WebAssembly.instantiate(module, {});
  const exports = instance.exports;
  const memory = /** @type {WebAssembly.Memory} */ (exports.memory);
  /** @param {string} name @param {number[]} args @returns {number} */
  const invoke = (name, args = []) => /** @type {Function} */ (exports[`rm_unitsglue_wasm_${name}`])(...args);
  /** @param {number} ptr @param {number} [limit] */
  const text = (ptr, limit = memory.buffer.byteLength - ptr) => {
    const bytes = new Uint8Array(memory.buffer, ptr, limit);
    const end = bytes.indexOf(0);
    return decoder.decode(end < 0 ? bytes : bytes.subarray(0, end));
  };
  const count = invoke('function_count');
  const functionNames = Object.freeze(Array.from({length: count}, (_, i) => text(invoke('function_name', [i]))));
  /** @param {boolean} single @returns {Functions} */
  const functions = single => {
    /** @param {string} name @param {readonly number[]} args */
    const call = (name, args) => {
      const number = MEASURED[name] ?? functionNames.indexOf(name);
      if (number < 0) bad(`unknown function: ${name}`);
      if (args.length > 16777216) bad('more than 16777216 values');
      const ptr = invoke('args', [args.length]);
      new Float64Array(memory.buffer, ptr, args.length).set(args);
      const status = invoke(single ? 'call_f32' : 'call', [number]);
      if (status !== STATUS.OK) {
        const detail = invoke('error_ptr');
        const input = text(detail + 48, 32), reason = text(detail + 80, 128);
        const code = text(invoke('status_name', [status]));
        throw new UnitsGlueError(status, code, input, reason);
      }
      const len = invoke('result_len'), result = invoke('result_ptr');
      return Object.freeze(Array.from(new Float64Array(memory.buffer, result, len)));
    };
    /** @type {Record<string, Function>} */
    const members = {call};
    for (const [member, name, , codecs, result] of MEMBERS) {
      /** @param {...unknown} args */
      members[member] = (...args) => new Reader(call(name, encode(codecs, args))).result(result);
    }
    // The plain call stays as it is; an object `{ value, stdDev }` takes the measured call.
    for (const [member, name, codecs] of [['convert', 'convert_measured', 'nnuu'],
      ['convertText', 'convert_text_measured', 'nnlt']]) {
      const plain = /** @type {Function} */ (members[member]);
      /** @param {unknown} value @param {...unknown} rest */
      members[/** @type {string} */ (member)] = (value, ...rest) => {
        if (!isMeasured(value)) return plain(value, ...rest);
        const out = call(name, encode(codecs, [value.value, value.stdDev, ...rest]));
        return Object.freeze({value: out[0], stdDev: out[1]});
      };
    }
    // One call for a whole table: `{values, fromUnits, toUnit}`; the rows have their own errors.
    /** @param {{values: ArrayLike<number>, fromUnits: readonly string[], toUnit: string}} input */
    members.convertTable = input => {
      const fail = (/** @type {string} */ name, /** @type {string} */ reason) => {
        throw new UnitsGlueError(STATUS.BAD_CALL, 'bad_call', name, reason);
      };
      if (typeof input !== 'object' || input === null) return fail('input', 'expected an object');
      const {values, fromUnits, toUnit} = input;
      if (!values || typeof values.length !== 'number') return fail('values', 'expected a list of numbers');
      if (!Array.isArray(fromUnits) || fromUnits.length !== values.length) {
        return fail('fromUnits', 'must have the length of values');
      }
      if (typeof toUnit !== 'string') return fail('toUnit', 'expected text');
      const rows = values.length;
      const lp = (/** @type {string} */ t) => encode('l', [t]);
      for (const t of fromUnits) if (typeof t !== 'string') return fail('fromUnits', 'expected text');
      const out = call('convert_table', [rows, ...Array.from(values), ...lp(toUnit), ...fromUnits.flatMap(lp)]);
      const converted = out[0] ?? 0, failed = out[1] ?? 0;
      const first = out[2] === 1 ? out[3] ?? 0 : null;
      return Object.freeze({
        values: Object.freeze(out.slice(11, 11 + rows)),
        errors: Object.freeze(out.slice(11 + rows, 11 + 2 * rows).map(c => (c === 0 ? null : c))),
        converted, failed, firstFailed: first,
        dimension: Object.freeze(out.slice(4, 11)),
      });
    };
    return /** @type {Functions} */ (/** @type {unknown} */ (Object.freeze(members)));
  };
  /**
   * Read the statistics of a handle into named fields, one object for each result column.
   * @param {number} handle @param {readonly string[]} names
   */
  const statsRead = (handle, names) => {
    const status = invoke('stats_read', [handle]);
    if (status !== STATUS.OK) throw new UnitsGlueError(status, text(invoke('status_name', [status])), '', text(invoke('error_ptr') + 80, 128));
    const v = new Float64Array(memory.buffer, invoke('result_ptr'), invoke('result_len')).slice();
    /** @type {Record<string, object>} */
    const columns = {};
    names.forEach((name, i) => {
      const k = i * 8;
      columns[name] = Object.freeze({count: v[k], failed: v[k + 1], mean: v[k + 2], stdDev: v[k + 3],
        minRow: v[k + 4], min: v[k + 5], maxRow: v[k + 6], max: v[k + 7]});
    });
    return Object.freeze({handle, columns: Object.freeze(columns)});
  };
  /**
   * One call of the module for a whole column. A column is a Float64Array (or a number: one value
   * for each row); the rows are the longest column; a unit is its index in the unit table. A last
   * argument that is a plain object is the options: `{statistics: true | statistics, firstRow}`.
   * @param {number} id @param {readonly string[]} names @param {ReadonlyArray<Float64Array | number | object>} columns
   */
  const bulkCall = (id, names, columns) => {
    const last = columns[columns.length - 1];
    const hasOptions = typeof last === 'object' && last !== null && !(last instanceof Float64Array);
    const options = /** @type {{statistics?: any, firstRow?: number}} */ (hasOptions ? last : {});
    const cols = (hasOptions ? columns.slice(0, -1) : columns).map(c => typeof c === 'number' ? Float64Array.of(c) : c);
    if (!cols.every(c => c instanceof Float64Array)) bad('expected Float64Array columns');
    const wantStats = options.statistics !== undefined && options.statistics !== false;
    let handle = -1;
    if (wantStats) {
      handle = options.statistics === true ? invoke('stats_new', [names.length]) : options.statistics.handle;
      if (handle < 0 || handle === 0xFFFFFFFF) bad('statistics could not be made');
    }
    const head = wantStats ? 2 : 0;
    const total = cols.reduce((n, c) => n + c.length, cols.length) + head;
    if (total > 16777216) bad('more than 16777216 values');
    const ptr = invoke('args', [total]);
    const view = new Float64Array(memory.buffer, ptr, total);
    if (wantStats) view.set([handle, options.firstRow ?? 0]);
    view.set(cols.map(c => c.length), head);
    let at = head + cols.length;
    for (const c of cols) { view.set(c, at); at += c.length; }
    const status = invoke(wantStats ? 'call_batch_stats' : 'call_batch', [id]);
    if (status !== STATUS.OK) {
      const detail = invoke('error_ptr');
      throw new UnitsGlueError(status, text(invoke('status_name', [status])), '', text(detail + 80, 128));
    }
    const rows = Math.max(0, ...cols.map(c => c.length));
    const resultPtr = invoke('result_ptr'), resultLen = invoke('result_len');
    const out = new Float64Array(memory.buffer, resultPtr, resultLen);
    /** @type {Record<string, Float64Array | Int32Array | object>} */
    const result = {};
    names.forEach((name, i) => { result[name] = out.slice(i * rows, (i + 1) * rows); });
    result.status = Int32Array.from(out.subarray(names.length * rows, (names.length + 1) * rows));
    if (wantStats) result.statistics = statsRead(handle, names);
    return Object.freeze(result);
  };
  /** @type {Record<string, Function>} */
  const bulk = {call: (/** @type {string} */ name, /** @type {Array<Float64Array | number>} */ ...columns) => {
    const entry = BULK.find(b => b[0] === name || b[1] === name);
    if (!entry) bad(`unknown bulk function: ${name}`);
    const [, , id, names] = /** @type {NonNullable<typeof entry>} */ (entry);
    return bulkCall(id, names, columns);
  }};
  /** The index of a unit symbol in the unit table: the value that a bulk call takes as a unit. */
  bulk.unitIndex = (/** @type {string} */ symbol) => {
    const bytes = Array.from(encoder.encode(symbol));
    const ptr = invoke('args', [bytes.length]);
    new Float64Array(memory.buffer, ptr, bytes.length).set(bytes);
    const status = invoke('unit_index');
    if (status !== STATUS.OK) {
      throw new UnitsGlueError(status, text(invoke('status_name', [status])), symbol, text(invoke('error_ptr') + 80, 128));
    }
    const result = invoke('result_ptr');
    return /** @type {number} */ (new Float64Array(memory.buffer, result, 1)[0]);
  };
  /**
   * Merge two statistics of a bulk call (the parts of two workers) into new statistics. The merge is
   * done in the module; the arguments do not change.
   * @param {{handle: number, columns: Record<string, object>}} a @param {{handle: number, columns: Record<string, object>}} b
   */
  bulk.mergeStatistics = (a, b) => {
    const names = Object.keys(a.columns);
    const handle = invoke('stats_new', [names.length]);
    for (const part of [a, b]) {
      const status = invoke('stats_merge', [handle, part.handle]);
      if (status !== STATUS.OK) throw new UnitsGlueError(status, text(invoke('status_name', [status])), '', text(invoke('error_ptr') + 80, 128));
    }
    return statsRead(handle, names);
  };
  for (const [member, , id, names] of BULK) {
    bulk[member] = (/** @type {Array<Float64Array | number>} */ ...columns) => bulkCall(id, names, columns);
  }
  return Object.freeze({version: text(invoke('version')), exports, functionNames,
    f64: functions(false), f32: functions(true),
    bulk: /** @type {Loaded['bulk']} */ (/** @type {unknown} */ (Object.freeze(bulk)))});
}
