// The npm package: `npm pack` of wasm/js, unpacked into a temporary node_modules, imported by name.
// load() with no argument and load(bytes) must both give the recorded fixture result bits.
// Run: node --test wasm/tests/package.mjs (builds wasm/js/units-glue.wasm with wasm/build-npm.sh if missing).
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, before, test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../..', import.meta.url));
const js = join(root, 'wasm', 'js');
const pkg = JSON.parse(readFileSync(join(js, 'package.json'), 'utf8'));
const tmp = mkdtempSync(join(tmpdir(), 'units-glue-npm-'));
let packed;

before(() => {
  const copied = ['units-glue.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE'];
  if (!copied.every(f => existsSync(join(js, f)))) {
    execFileSync('bash', [join(root, 'wasm', 'build-npm.sh')], { stdio: 'inherit' });
  }
  const out = execFileSync('npm', ['pack', '--json', '--pack-destination', tmp],
    { cwd: js, encoding: 'utf8', env: { ...process.env, npm_config_update_notifier: 'false' } });
  packed = JSON.parse(out)[0];
});
after(() => rmSync(tmp, { recursive: true, force: true }));

test('build-npm.sh output: module and licence files equal their sources', () => {
  const built = readFileSync(join(root, 'target', 'wasm32-unknown-unknown', 'release', 'ricemath_units_glue_wasm.wasm'));
  assert.ok(readFileSync(join(js, 'units-glue.wasm')).equals(built), 'packaged module differs from the build');
  for (const f of ['LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.equal(readFileSync(join(js, f), 'utf8'), readFileSync(join(root, f), 'utf8'), f);
  }
});

test('package.json: public, versioned like the crate, files list complete', () => {
  assert.equal(Object.hasOwn(pkg, 'private'), false);
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8').match(/^version = "([^"]+)"$/m);
  assert.ok(cargo, 'no version in Cargo.toml');
  assert.equal(pkg.version, cargo[1]);
  assert.equal(pkg.name, '@ricemath/units-glue');
  assert.deepEqual([...pkg.files].sort(), ['LICENSE-APACHE', 'LICENSE-MIT', 'NOTICE', 'README.md',
    'units-glue.d.ts', 'units-glue.js', 'units-glue.wasm']);
});

test('package.json: repository, homepage, bugs and version match the root Cargo.toml', () => {
  const crate = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  const repo = crate.match(/^repository = "([^"]+)"$/m);
  assert.ok(repo, 'repository: no repository field in Cargo.toml');
  const base = repo[1];
  assert.equal(pkg.repository?.url, 'git+' + base + '.git', 'repository.url');
  assert.equal(pkg.repository?.directory, 'wasm/js', 'repository.directory');
  assert.ok(String(pkg.homepage).startsWith(base), 'homepage');
  assert.ok(String(pkg.bugs?.url).startsWith(base), 'bugs.url');
  assert.ok(Array.isArray(pkg.keywords) && pkg.keywords.length > 0, 'keywords');
  const version = crate.match(/^version = "([^"]+)"$/m);
  assert.equal(pkg.version, version[1], 'version');
});

test('npm pack contains no old repository name', () => {
  const dir = join(tmp, 'node_modules', '@ricemath', 'units-glue-check');
  mkdirSync(dir, { recursive: true });
  execFileSync('tar', ['-xzf', join(tmp, packed.filename), '-C', dir, '--strip-components=1']);
  for (const f of packed.files) {
    const text = readFileSync(join(dir, f.path), 'latin1');
    assert.ok(!text.includes('ricemath-units-glue-rust'), `file ${f.path} names ricemath-units-glue-rust`);
  }
});

test('npm pack lists the .wasm file and no file outside "files"', () => {
  const listed = packed.files.map(f => f.path).sort();
  assert.ok(listed.includes('units-glue.wasm'), 'tarball has no .wasm file');
  assert.deepEqual(listed, [...pkg.files, 'package.json'].sort());
});

test('installed package: load() and load(bytes) give the recorded fixture bits', () => {
  const dir = join(tmp, 'node_modules', '@ricemath', 'units-glue');
  mkdirSync(dir, { recursive: true });
  execFileSync('tar', ['-xzf', join(tmp, packed.filename), '-C', dir, '--strip-components=1']);
  const results = join(root, 'target', 'wasm', 'fixture_results.tsv');
  if (!existsSync(results)) {
    const tsv = execFileSync('cargo', ['run', '--locked', '--quiet', '-p', 'ricemath-units-glue-wasm',
      '--example', 'fixture_results'], { cwd: root, encoding: 'utf8', maxBuffer: 1 << 28 });
    mkdirSync(join(root, 'target', 'wasm'), { recursive: true });
    writeFileSync(results, tsv);
  }
  const line = readFileSync(results, 'utf8').split('\n')
    .map(l => l.split('\t')).find(c => c[0] === 'R' && c[1] === 'f64' && c[6] === '0' && c[5] !== '-');
  assert.ok(line, 'no f64 result line with status 0');
  const [, , number, , args, expected] = line;
  // The probe lives outside the repository, so the import resolves through the unpacked node_modules.
  const probe = join(tmp, 'probe.mjs');
  writeFileSync(probe, `import { readFile } from 'node:fs/promises';
import { load } from '@ricemath/units-glue';
const [number, args] = JSON.parse(process.argv[2]);
const view = new DataView(new ArrayBuffer(8));
const toNumber = hex => { view.setBigUint64(0, BigInt('0x' + hex), true); return view.getFloat64(0, true); };
const toHex = v => { view.setFloat64(0, v, true); return view.getBigUint64(0, true).toString(16).padStart(16, '0'); };
const input = args === '-' ? [] : args.split(',').map(toNumber);
const run = m => m.f64.call(m.functionNames[number], input).map(toHex).join(',');
const packaged = await load();
const bytes = await load(await readFile(new URL('./node_modules/@ricemath/units-glue/units-glue.wasm', import.meta.url)));
console.log(JSON.stringify({ packaged: run(packaged), bytes: run(bytes), version: packaged.version }));
`);
  const out = JSON.parse(execFileSync(process.execPath, [probe, JSON.stringify([Number(number), args])],
    { cwd: tmp, encoding: 'utf8' }));
  assert.equal(out.packaged, expected, 'load() result bits');
  assert.equal(out.bytes, expected, 'load(bytes) result bits');
  assert.equal(out.version, pkg.version);
});
