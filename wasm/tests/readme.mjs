// Given wasm/js/README.md, when this test runs, then the first Node example prints the output of its comments,
// the sections are in the order of the row, every link starts with https:// and no line names the old repository.
// Run: node --test wasm/tests/readme.mjs  (needs the built module; builds it with cargo if it is missing)
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { homedir, tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const readme = readFileSync(join(root, 'wasm', 'js', 'README.md'), 'utf8');
const lines = readme.split('\n');
const sections = ['# @ricemath/orbit, for JavaScript and TypeScript', '## Install', '## Quick start', '## Functions',
  '## Measured numbers', '## Errors', '## Number types', '## Accuracy', '## Release notes', '## Help', '## Technical notes'];

/** Find the built module: the packaged file, the gate copy or the cargo output; else build it. */
function wasmPath() {
  const candidates = [join(root, 'wasm', 'js', 'orbit.wasm'), join(root, 'target', 'wasm', 'ricemath_orbit_wasm.wasm'),
    join(root, 'target', 'wasm32-unknown-unknown', 'release', 'ricemath_orbit_wasm.wasm')];
  const found = candidates.find(existsSync);
  if (found) return found;
  execFileSync('cargo', ['build', '--offline', '--locked', '--release', '-p', 'ricemath-orbit-wasm', '--target',
    'wasm32-unknown-unknown'], { cwd: root, stdio: 'inherit',
    env: { ...process.env, PATH: `${join(homedir(), '.cargo', 'bin')}:${process.env.PATH}` } });
  return candidates[2];
}

test('README sections are in the order of the row', () => {
  const found = lines.filter(line => /^#{1,2} /.test(line));
  assert.deepEqual(found, sections);
});

test('every link starts with https:// and no line names ricemath-orbit-rust', () => {
  lines.forEach((line, index) => {
    assert.equal(line.includes('ricemath-orbit-rust'), false, `line ${index + 1} names ricemath-orbit-rust: ${line}`);
    for (const [, target] of line.matchAll(/\]\(([^)]*)\)/g)) {
      if (target.startsWith('#')) continue;
      assert.match(target, /^https:\/\//, `line ${index + 1}: link ${target} does not start with https://`);
    }
    for (const [url] of line.matchAll(/\b[a-z]+:\/\/\S+/g)) {
      assert.match(url, /^https:\/\//, `line ${index + 1}: ${url} does not start with https://`);
    }
  });
});

test('the first Node example prints the output of its comments', () => {
  const start = lines.indexOf('### Node');
  const open = lines.findIndex((line, i) => i > start && line === '```js');
  const close = lines.findIndex((line, i) => i > open && line === '```');
  const outOpen = lines.findIndex((line, i) => i > close && line === '```text');
  const outClose = lines.findIndex((line, i) => i > outOpen && line === '```');
  assert.ok(start >= 0 && open > start && close > open && outOpen > close && outClose > outOpen,
    'a js block and a text block follow ### Node');
  const code = lines.slice(open + 1, close);
  const expected = lines.slice(outOpen + 1, outClose);
  const dir = mkdtempSync(join(tmpdir(), 'orbit-readme-'));
  try {
    copyFileSync(join(root, 'wasm', 'js', 'orbit.js'), join(dir, 'orbit.js'));
    copyFileSync(join(root, 'wasm', 'js', 'number-forms.js'), join(dir, 'number-forms.js'));
    copyFileSync(wasmPath(), join(dir, 'orbit.wasm'));
    writeFileSync(join(dir, 'package.json'), '{"type":"module"}\n');
    writeFileSync(join(dir, 'example.mjs'), code.join('\n').replace("'@ricemath/orbit'", "'./orbit.js'") + '\n');
    const out = execFileSync('node', [join(dir, 'example.mjs')], { cwd: dir, encoding: 'utf8' });
    assert.deepEqual(out.trimEnd().split('\n'), expected);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
