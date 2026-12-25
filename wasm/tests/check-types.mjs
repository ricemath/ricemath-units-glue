// Declaration and runtime membership must agree in both directions.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import * as wrapper from '../js/units-glue.js';
const source = readFileSync(new URL('../js/units-glue.js', import.meta.url), 'utf8');
const declarations = readFileSync(new URL('../js/units-glue.d.ts', import.meta.url), 'utf8');
const pkg = JSON.parse(readFileSync(new URL('../js/package.json', import.meta.url), 'utf8'));
const names = (text, pattern) => Array.from(text.matchAll(pattern), m => m[1]).sort();
assert.doesNotMatch(source, /\bexport\s*(?:\{|default\b)/);
const values = names(source, /^export\s+(?:async\s+)?(?:const|let|var|class|function)\s+(\w+)/gm);
assert.deepEqual(values, Object.keys(wrapper).sort());
assert.deepEqual(values, names(declarations,
  /^export\s+(?:declare\s+)?(?:const|let|var|class|function)\s+(\w+)/gm));
const m = await wrapper.load(readFileSync(process.argv[2] ?? 'target/wasm/units-glue.wasm'));
const body = declarations.match(/export interface Functions\s*\{([^}]+)\}/)?.[1];
assert.ok(body, 'Functions declaration is missing');
const members = names(body, /^\s+(\w+)[(<]/gm);
for (const precision of [m.f64, m.f32]) assert.deepEqual(members, Object.keys(precision).sort());
assert.equal(Object.hasOwn(pkg, 'private'), false, 'the npm package is public');
for (const key of ['dependencies', 'devDependencies', 'peerDependencies', 'optionalDependencies']) {
  assert.deepEqual(Object.keys(pkg[key] ?? {}), [], key);
}
console.log(`types check: ${values.length} value exports and ${members.length} Functions members`);
