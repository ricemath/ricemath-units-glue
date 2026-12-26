// Build the one script file for Google Sheets: node sheets/build.mjs WASM_FILE OUT_FILE
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const [wasmFile, outFile] = process.argv.slice(2);
if (!wasmFile || !outFile) {
  console.error('usage: node sheets/build.mjs WASM_FILE OUT_FILE');
  process.exit(2);
}
const wasm = readFileSync(wasmFile);
const { load } = await import(pathToFileURL(resolve(here, '../wasm/js/units-glue.js')).href);
const engine = await load(wasm);

// 200 fixed cases: ten unit pairs, values from a fixed rule.
const pairs = [['psi', 'Pa'], ['ft', 'm'], ['mi', 'km'], ['degC', 'K'], ['degF', 'degC'],
  ['lbf', 'N'], ['kWh', 'J'], ['atm', 'bar'], ['in', 'mm'], ['gal', 'L']];
const cases = Array.from({ length: 200 }, (_, i) => [(i + 1) * 1.37, ...pairs[i % pairs.length]]);
const hex = x => Buffer.from(new Float64Array([x]).buffer).reverse().toString('hex');
const expected = cases.map(([v, f, t]) => hex(engine.f64.convertText(v, f, t)));

// The base64 text in lines of 76 characters, joined with plus signs.
const b64 = wasm.toString('base64');
const lines = b64.match(/.{1,76}/g) ?? [''];
const literal = lines.map(l => `'${l}'`).join('\n  + ');

const template = readFileSync(resolve(here, 'template.js'), 'utf8');
const fill = (text, key, value) => text.split(key).join(value);
let out = fill(template, '__WASM_BASE64__', literal);
out = fill(out, '__CASES__', JSON.stringify(cases));
out = fill(out, '__EXPECTED__', JSON.stringify(expected));
// '__SIZE__' and the eight digits that replace it have the same length.
out = out.replace('__SIZE__', String(Buffer.byteLength(out)).padStart(8, '0'));

mkdirSync(dirname(resolve(outFile)), { recursive: true });
writeFileSync(outFile, out);
