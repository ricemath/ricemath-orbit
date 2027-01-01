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
  'number-forms.js', 'number-forms.d.ts', 'orbit.wasm', 'package.json'].sort();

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

test('package.json: repository, homepage, bugs and keywords name the root Cargo.toml repository', () => {
  const cargoText = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  const repo = cargoText.match(/^repository = "([^"]+)"/m)?.[1];
  assert.ok(repo, 'root Cargo.toml field repository is missing');
  assert.equal(pkg.repository?.url, `git+${repo}.git`, 'field repository.url must be "git+" + Cargo.toml repository + ".git"');
  assert.equal(pkg.repository?.directory, 'wasm/js', 'field repository.directory must be "wasm/js"');
  assert.ok(String(pkg.homepage ?? '').startsWith(repo), 'field homepage must start with the Cargo.toml repository');
  assert.ok(String(pkg.bugs?.url ?? '').startsWith(repo), 'field bugs.url must start with the Cargo.toml repository');
  assert.ok(Array.isArray(pkg.keywords) && pkg.keywords.length > 0, 'field keywords must be a non-empty list');
  assert.ok(pkg.keywords.includes('webassembly') && pkg.keywords.includes('wasm'), 'field keywords must include webassembly and wasm');
});

test('package.json: repository.url does not name the old repository', () => {
  assert.equal(String(pkg.repository?.url ?? '').includes('ricemath-orbit-rust'), false,
    'field repository.url must not name ricemath-orbit-rust');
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
    const extracted = join(work, 'extracted');
    mkdirSync(extracted);
    run('tar', ['-xzf', join(work, packed.filename), '-C', extracted]);
    for (const f of packed.files) {
      const content = readFileSync(join(extracted, 'package', f.path));
      assert.equal(content.includes('ricemath-orbit-rust'), false,
        `tarball file ${f.path} must not contain the text ricemath-orbit-rust`);
    }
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
