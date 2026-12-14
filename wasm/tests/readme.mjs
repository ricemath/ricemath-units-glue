// The npm page wasm/js/README.md: its Node example runs on the built package and prints what its comments say,
// the sections are in order, every link is absolute https, and no line names the old repository name.
// Run: node --test wasm/tests/readme.mjs (needs target/wasm/units-glue.wasm or wasm/js/units-glue.wasm).
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../..', import.meta.url));
const readmePath = join(root, 'wasm', 'js', 'README.md');
const OLD_NAME = 'ricemath-units-glue-' + 'rust';
const SECTIONS = ['# @ricemath/units-glue, for JavaScript and TypeScript', '## Install', '## Quick start',
  '## Functions', '## Errors', '## Number types', '## Accuracy', '## Release notes', '## Help', '## Technical notes'];

function headings(text) {
  const found = [];
  let fenced = false;
  for (const line of text.split('\n')) {
    if (line.startsWith('```')) fenced = !fenced;
    else if (!fenced && /^#{1,2} /.test(line)) found.push(line);
  }
  return found;
}

function oldNameLines(text) {
  return text.split('\n').flatMap((line, i) => (line.includes(OLD_NAME) ? [`line ${i + 1}: ${line}`] : []));
}

function badLinks(text) {
  const bad = [];
  text.split('\n').forEach((line, i) => {
    for (const m of line.matchAll(/\]\(([^)]*)\)|<(\w+:[^>]*)>|(?<![\w(<])(https?:\/\/[^\s)>]*)/g)) {
      const target = m[1] ?? m[2] ?? m[3];
      if (!target.startsWith('https://') && !target.startsWith('#')) bad.push(`line ${i + 1}: ${target}`);
    }
  });
  return bad;
}

// Each js block that is followed by a text block is an example: the text block is its printed output.
function pairs(text) {
  return [...text.matchAll(/```js\n((?:(?!```)[\s\S])*?)```\n\n```text\n([\s\S]*?)```/g)].map(m => [m[1], m[2].trimEnd().split('\n')]);
}

test('every example runs on the built package and prints the text block after it', () => {
  const found = pairs(readFileSync(readmePath, 'utf8'));
  assert.ok(found.length >= 15, 'too few examples');
  const wasm = ['target/wasm/units-glue.wasm', 'wasm/js/units-glue.wasm',
    'target/wasm32-unknown-unknown/release/ricemath_units_glue_wasm.wasm']
    .map(p => join(root, p)).find(existsSync);
  assert.ok(wasm, 'no built module');
  const tmp = mkdtempSync(join(tmpdir(), 'units-glue-readme-'));
  try {
    const pkg = join(tmp, 'node_modules', '@ricemath', 'units-glue');
    mkdirSync(pkg, { recursive: true });
    for (const f of ['units-glue.js', 'units-glue.d.ts', 'package.json']) {
      copyFileSync(join(root, 'wasm', 'js', f), join(pkg, f));
    }
    copyFileSync(wasm, join(pkg, 'units-glue.wasm'));
    found.forEach(([code, expected], i) => {
      const head = /^import /m.test(code) ? '' : "import { load, UnitsGlueError } from '@ricemath/units-glue';\nconst m = await load();\n";
      writeFileSync(join(tmp, `example${i}.mjs`), head + code);
      const out = execFileSync('node', [join(tmp, `example${i}.mjs`)], { cwd: tmp, encoding: 'utf8' });
      assert.deepEqual(out.trimEnd().split('\n'), expected, `example ${i}`);
    });
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
});

test('sections are in the order of the row', () => {
  assert.deepEqual(headings(readFileSync(readmePath, 'utf8')), SECTIONS);
});

test('every link starts with https://', () => {
  assert.deepEqual(badLinks(readFileSync(readmePath, 'utf8')), []);
});

test('no line names the old repository name', () => {
  assert.deepEqual(oldNameLines(readFileSync(readmePath, 'utf8')), []);
});

test('the checks fail and name the line for a bad README', () => {
  assert.deepEqual(oldNameLines(`a\nsee ${OLD_NAME}/x\n`), [`line 2: see ${OLD_NAME}/x`]);
  assert.deepEqual(badLinks('ok\n[a](http://x.y)\n[b](docs/wasm.md)\n'), ['line 2: http://x.y', 'line 3: docs/wasm.md']);
});
