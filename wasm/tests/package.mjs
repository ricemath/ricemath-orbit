// Given the npm package @ricemath/orbit packed by npm pack and installed from its tarball,
// when load() runs with no argument (and with bytes), then a recorded fixture result has equal bits.
// Run: node --test wasm/tests/package.mjs  (needs cargo with the wasm32-unknown-unknown target)
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { homedir, tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const js = join(root, 'wasm', 'js');
const env = { ...process.env, PATH: `${join(homedir(), '.cargo', 'bin')}:${process.env.PATH}` };
const run = (cmd, args, cwd = root) =>
  execFileSync(cmd, args, { cwd, env, encoding: 'utf8', maxBuffer: 1 << 30, stdio: ['ignore', 'pipe', 'inherit'] });
const pkg = JSON.parse(readFileSync(join(js, 'package.json'), 'utf8'));
const files = ['LICENSE-APACHE', 'LICENSE-MIT', 'NOTICE', 'README.md', 'orbit.d.ts', 'orbit.js',
  'orbit.wasm', 'package.json'];

const buffer = new ArrayBuffer(8), view = new DataView(buffer);
const fromBits = hex => { view.setBigUint64(0, BigInt(`0x${hex}`), true); return view.getFloat64(0, true); };
const bits = value => {
  view.setFloat64(0, value, true);
  return view.getBigUint64(0, true).toString(16).padStart(16, '0');
};

/** First recorded f64 row with status OK: [function number, arguments, expected bits]. */
function recordedRow() {
  let tsv = join(root, 'target', 'wasm', 'fixture_results.tsv');
  if (!existsSync(tsv)) {
    tsv = join(mkdtempSync(join(tmpdir(), 'orbit-fixture-')), 'fixture_results.tsv');
    writeFileSync(tsv, run('cargo', ['run', '--offline', '--locked', '--quiet', '-p', 'ricemath-orbit-wasm',
      '--example', 'fixture_results']));
  }
  for (const line of readFileSync(tsv, 'utf8').split('\n')) {
    const [tag, type, number, , args, expected, status] = line.split('\t');
    if (tag === 'R' && type === 'f64' && status === '0' && args !== '-' && expected !== '-') {
      return [Number(number), args.split(',').map(fromBits), expected];
    }
  }
  throw new Error('no recorded f64 row with status 0');
}

test('package.json: no private key, version of the root Cargo.toml, files list', () => {
  assert.equal(Object.hasOwn(pkg, 'private'), false);
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8').match(/^version = "([^"]+)"/m);
  assert.equal(pkg.version, cargo?.[1]);
  assert.equal(pkg.name, '@ricemath/orbit');
  assert.deepEqual([...pkg.files, 'package.json'].sort(), files);
  assert.deepEqual(pkg.publishConfig, { access: 'public' });
});

test('npm pack tarball installs; load() and load(bytes) reproduce a recorded result', async () => {
  run('bash', [join(root, 'wasm', 'build-npm.sh'), '--offline']);
  for (const file of ['orbit.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.ok(existsSync(join(js, file)), `build-npm.sh output ${file}`);
    assert.match(run('git', ['check-ignore', join('wasm', 'js', file)]), /\S/, `${file} is git-ignored`);
  }
  const work = mkdtempSync(join(tmpdir(), 'orbit-npm-'));
  try {
    const [packed] = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', work], js));
    assert.deepEqual(packed.files.map(f => f.path).sort(), files, 'tarball lists exactly the files list');
    const app = join(work, 'app');
    mkdirSync(app);
    writeFileSync(join(app, 'package.json'), '{"name":"orbit-package-test","private":true,"type":"module"}\n');
    run('npm', ['install', '--offline', '--no-audit', '--no-fund', '--ignore-scripts',
      join(work, packed.filename)], app);
    // The child imports the bare name, so the exports map of the installed package is used.
    writeFileSync(join(app, 'check.mjs'), [
      "import { readFileSync } from 'node:fs';",
      "import { load } from '@ricemath/orbit';",
      "const wasm = new URL('orbit.wasm', import.meta.resolve('@ricemath/orbit'));",
      "export const modules = [await load(), await load(readFileSync(wasm))];",
      ''].join('\n'));
    const { modules } = await import(pathToFileURL(join(app, 'check.mjs')).href);
    const [number, args, expected] = recordedRow();
    assert.equal(modules.length, 2);
    for (const m of modules) {
      assert.equal(m.version, pkg.version);
      assert.equal(m.f64.call(m.functionNames[number], args).map(bits).join(','), expected);
    }
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
});
