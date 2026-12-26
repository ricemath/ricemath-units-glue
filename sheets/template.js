// units-glue for Google Sheets (pilot): one script file, one function RM_CONVERT.
// Built by sheets/build.mjs. The ricemath engine is a WebAssembly module held below as base64 text.

var RM_UG_WASM_B64_ = __WASM_BASE64__;
var RM_UG_CASES_ = __CASES__;
var RM_UG_EXPECTED_ = __EXPECTED__;
var RM_UG_SIZE_ = Number('__SIZE__');
var RM_UG_GLOBAL_ = this;
var RM_UG_E_ = null;
var RM_UG_K_ = -1;
var RM_UG_START_MS_ = -1;
var RM_UG_ERR_ = { input: '', reason: '', status: 0 };

function RM_UG_decode_(text) {
  var chars = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/';
  var table = {};
  for (var i = 0; i < 64; i++) table[chars.charAt(i)] = i;
  var pad = text.length > 1 && text.charAt(text.length - 2) === '=' ? 2 : (text.charAt(text.length - 1) === '=' ? 1 : 0);
  var out = new Uint8Array((text.length / 4) * 3 - pad);
  var n = 0, acc = 0, bits = 0;
  for (var j = 0; j < text.length; j++) {
    var c = text.charAt(j);
    if (c === '=') break;
    acc = (acc << 6) | table[c];
    bits += 6;
    if (bits >= 8) {
      bits -= 8;
      out[n++] = (acc >> bits) & 255;
      acc &= (1 << bits) - 1;
    }
  }
  return out;
}

function RM_UG_utf8_(s) {
  var out = [];
  for (var i = 0; i < s.length; i++) {
    var c = s.charCodeAt(i);
    if (c >= 0xd800 && c < 0xdc00 && i + 1 < s.length) {
      var d = s.charCodeAt(i + 1);
      if (d >= 0xdc00 && d < 0xe000) { c = 0x10000 + ((c - 0xd800) << 10) + (d - 0xdc00); i++; }
    }
    if (c < 0x80) out.push(c);
    else if (c < 0x800) out.push(0xc0 | (c >> 6), 0x80 | (c & 63));
    else if (c < 0x10000) out.push(0xe0 | (c >> 12), 0x80 | ((c >> 6) & 63), 0x80 | (c & 63));
    else out.push(0xf0 | (c >> 18), 0x80 | ((c >> 12) & 63), 0x80 | ((c >> 6) & 63), 0x80 | (c & 63));
  }
  return out;
}

function RM_UG_fail_(who, text) {
  throw new Error(who + ': ' + text);
}

function RM_UG_start_(who) {
  if (RM_UG_E_) return RM_UG_E_;
  var t0 = Date.now();
  try {
    var bytes = RM_UG_decode_(RM_UG_WASM_B64_);
    RM_UG_E_ = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports;
  } catch (err) {
    RM_UG_E_ = null;
    RM_UG_fail_(who, 'the ricemath engine did not load in this spreadsheet.');
  }
  RM_UG_START_MS_ = Date.now() - t0;
  return RM_UG_E_;
}

function RM_UG_read_(e, pointer, length) {
  var b = new Uint8Array(e.memory.buffer, pointer, length), s = '';
  for (var i = 0; i < length && b[i] !== 0; i++) s += String.fromCharCode(b[i]);
  return s;
}

// One conversion. Returns the number; on an engine error returns NaN and sets RM_UG_ERR_.
function RM_UG_conv_(e, v, from, to) {
  var x = RM_UG_utf8_(from), y = RM_UG_utf8_(to), g = [v, x.length].concat(x, y);
  if (RM_UG_K_ < 0) {
    for (var i = 0; i < e.rm_unitsglue_wasm_function_count(); i++) {
      if (RM_UG_read_(e, e.rm_unitsglue_wasm_function_name(i), 40) === 'convert_text') RM_UG_K_ = i;
    }
  }
  var p = e.rm_unitsglue_wasm_args(g.length);
  new Float64Array(e.memory.buffer, p, g.length).set(g);
  var s = e.rm_unitsglue_wasm_call(RM_UG_K_);
  if (s) {
    var q = e.rm_unitsglue_wasm_error_ptr();
    RM_UG_ERR_ = { status: s, input: RM_UG_read_(e, q + 48, 32), reason: RM_UG_read_(e, q + 80, 128) };
    return NaN;
  }
  RM_UG_ERR_ = { status: 0, input: '', reason: '' };
  return new Float64Array(e.memory.buffer, e.rm_unitsglue_wasm_result_ptr(), 1)[0];
}

function RM_UG_unit_(who, name, v) {
  if (Array.isArray(v) && v.length === 1 && Array.isArray(v[0]) && v[0].length === 1) v = v[0][0];
  if (typeof v !== 'string') {
    RM_UG_fail_(who, name + ' must be one text cell with a unit, for example "Pa".');
  }
  if (v === '') RM_UG_fail_(who, name + ' is empty. Give a unit, for example "Pa".');
  return v;
}

function RM_UG_cell_(who, v, r, c, ranged) {
  var at = ranged ? ' in row ' + (r + 1) + ', column ' + (c + 1) : '';
  if (v === '' || v === null || v === undefined) {
    RM_UG_fail_(who, 'value' + at + ' is empty. Give a number.');
  }
  if (typeof v !== 'number') {
    RM_UG_fail_(who, 'value' + at + ' is ' + (typeof v === 'string' ? 'text "' + v + '"' : 'not a number') + '. Give a number.');
  }
  if (v !== v || v === Infinity || v === -Infinity) {
    RM_UG_fail_(who, 'value' + at + ' is not a finite number. Give a number.');
  }
}

function RM_UG_engine_error_(e, who, from, to) {
  var s = RM_UG_ERR_.status, input = RM_UG_ERR_.input, reason = RM_UG_ERR_.reason;
  if (s === 6) {
    RM_UG_fail_(who, 'from_unit "' + from + '" and to_unit "' + to + '" measure different things, so they cannot be converted.');
  }
  if (s === 2 || s === 3 || s === 4 || s === 5) {
    var arg = input === to && input !== from ? 'to_unit' : 'from_unit';
    if (input !== from && input !== to) {
      arg = isNaN(RM_UG_conv_(e, 1, from, from)) ? 'from_unit' : 'to_unit';
    }
    var shown = arg === 'to_unit' ? to : from;
    if (s === 3) RM_UG_fail_(who, arg + ' "' + shown + '" is not a known unit.');
    RM_UG_fail_(who, arg + ' "' + shown + '" is not permitted' + (reason ? ': ' + reason : '') + '.');
  }
  RM_UG_fail_(who, 'the engine refused the input' + (reason ? ': ' + reason : '') + ' (status ' + s + ').');
}

/**
 * Converts a value, or a range of values, from one unit to another with the ricemath engine.
 * Units are text such as "psi", "Pa", "ft", "m" or "degC".
 *
 * @param {number|Array<Array<number>>} value One number, or a range of numbers.
 * @param {string} from_unit The unit of the value, text.
 * @param {string} to_unit The unit of the result, text.
 * @return {number|Array<Array<number>>} The converted value, in the same shape as the input.
 * @customfunction
 * @example =RM_CONVERT(30, "psi", "Pa") gives 206842.718795051
 */
function RM_CONVERT(value, from_unit, to_unit) {
  var who = 'RM_CONVERT';
  var e = RM_UG_start_(who);
  var from = RM_UG_unit_(who, 'from_unit', from_unit);
  var to = RM_UG_unit_(who, 'to_unit', to_unit);
  if (!Array.isArray(value)) {
    RM_UG_cell_(who, value, 0, 0, false);
    var one = RM_UG_conv_(e, value, from, to);
    if (RM_UG_ERR_.status) RM_UG_engine_error_(e, who, from, to);
    return one;
  }
  var out = [];
  for (var r = 0; r < value.length; r++) {
    var row = [];
    var cells = Array.isArray(value[r]) ? value[r] : [value[r]];
    for (var c = 0; c < cells.length; c++) {
      RM_UG_cell_(who, cells[c], r, c, true);
      var res = RM_UG_conv_(e, cells[c], from, to);
      if (RM_UG_ERR_.status) RM_UG_engine_error_(e, who, from, to);
      row.push(res);
    }
    out.push(row);
  }
  return out;
}

function RM_UG_hex_(x) {
  var d = new DataView(new ArrayBuffer(8));
  d.setFloat64(0, x);
  var h = '';
  for (var i = 0; i < 8; i++) h += (d.getUint8(i) + 256).toString(16).substring(1);
  return h;
}

/**
 * Test table for the owner: environment, timing and the check of 200 fixed cases.
 *
 * @return {Array<Array<string|number>>} A table with two columns.
 * @customfunction
 */
function RM_UNITS_TEST() {
  var who = 'RM_UNITS_TEST';
  var firstMs = -1;
  if (!RM_UG_E_) {
    RM_UG_start_(who);
    var t = Date.now();
    RM_UG_conv_(RM_UG_E_, 1, 'm', 'ft');
    firstMs = RM_UG_START_MS_ + (Date.now() - t);
  } else {
    firstMs = RM_UG_START_MS_;
  }
  var e = RM_UG_E_;
  var t1 = Date.now();
  for (var i = 0; i < 1000; i++) RM_UG_conv_(e, i * 0.5 + 1, 'ft', 'm');
  var thousandMs = Date.now() - t1;
  var diff = 0;
  for (var k = 0; k < RM_UG_CASES_.length; k++) {
    var cs = RM_UG_CASES_[k];
    var got = RM_UG_conv_(e, cs[0], cs[1], cs[2]);
    if (RM_UG_ERR_.status || RM_UG_hex_(got) !== RM_UG_EXPECTED_[k]) diff++;
  }
  var glob = RM_UG_GLOBAL_;
  var enc = 'Text' + 'Encoder';
  return [
    ['typeof WebAssembly', typeof glob.WebAssembly],
    ['typeof WebAssembly.Module', typeof glob.WebAssembly === 'undefined' ? 'undefined' : typeof glob.WebAssembly.Module],
    ['typeof ' + enc, typeof glob[enc]],
    ['first call, milliseconds (engine start)', firstMs],
    ['1000 values, milliseconds', thousandMs],
    ['cases that differ in any bit (of ' + RM_UG_CASES_.length + ')', diff],
    ['file size, bytes', RM_UG_SIZE_]
  ];
}

/**
 * Waits some seconds, then returns them. Finds the time limit of a custom function.
 *
 * @param {number} seconds How long to wait.
 * @return {number} The seconds.
 * @customfunction
 */
function RM_UNITS_TEST_DELAY(seconds) {
  Utilities.sleep(Math.round(Number(seconds) * 1000));
  return seconds;
}
