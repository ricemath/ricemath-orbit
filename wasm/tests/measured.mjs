// Given measured inputs ({ value, stdDev } mixed with numbers), when the WebAssembly functions run,
// then value, stdDev and gradient follow the rules of docs/wasm.md. Run: node --test wasm/tests/measured.mjs
// (needs the built module: the packaged file, the gate copy or the cargo output).
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import * as wrapper from '../js/orbit.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const path = [join(root, 'wasm', 'js', 'orbit.wasm'), join(root, 'target', 'wasm', 'ricemath_orbit_wasm.wasm'),
  join(root, 'target', 'wasm32-unknown-unknown', 'release', 'ricemath_orbit_wasm.wasm')].find(existsSync);
const m = await wrapper.load(readFileSync(path));
const m32 = m.f32;
const near = (a, b, tol = 1e-12) => assert.ok(Math.abs(a - b) <= tol * Math.max(1, Math.abs(b)), `${a} vs ${b}`);
/** Capture console.warn lines while `run` executes. */
function warned(run) {
  const lines = [], original = console.warn;
  console.warn = (...a) => lines.push(a.join(' '));
  try { return [run(), lines]; } finally { console.warn = original; }
}
/** Variance of an output from its gradient: sum of g[i] g[j] u[i] u[j] r[i][j]. */
function variance(g, u, r) {
  let sum = 0;
  g.forEach((gi, i) => g.forEach((gj, j) => { sum += gi * gj * u[i] * u[j] * r[i][j]; }));
  return sum;
}

test('plain calls keep their result bits and do not return records', () => {
  const plain = m.f64.hohmann(7000, 42000, 398600);
  assert.deepEqual(Object.keys(plain), ['dv1', 'dv2', 'tof']);
  assert.equal(typeof m.f64.trueFromMean(1, 0.5), 'number');
  assert.throws(() => m.f64.trueFromMean('1', 0.5), /expected a number/);
});

test('measured results agree with the plain value and with the gradient', () => {
  const plain = m.f64.hohmann(7000, 42000, 398600);
  const r = m.f64.hohmann({ value: 7000, stdDev: 1 }, 42000, { value: 398600, stdDev: 2 });
  assert.equal(r.dv1.value, plain.dv1);
  assert.equal(r.dv1.gradient.length, 3);
  const u = [1, 0, 2];
  near(r.dv1.stdDev ** 2, variance(r.dv1.gradient, u, [[1, 0, 0], [0, 1, 0], [0, 0, 1]]), 1e-9);
  assert.deepEqual(r.dv1.warnings, []);
});

test('zero deviations add no variance and exact inputs give zero deviation', () => {
  const r = m.f64.trueFromMean({ value: 1, stdDev: 0 }, { value: 0.5, stdDev: 0 });
  assert.equal(r.stdDev, 0);
  assert.equal(r.value, m.f64.trueFromMean(1, 0.5));
  const q = m.f64.trueFromMean({ value: 1, stdDev: 0.01 }, 0.5);
  near(q.stdDev, Math.abs(q.gradient[0]) * 0.01, 1e-12);
});

test('correlated variance comes from the returned gradient', () => {
  const r = m.f64.trueFromMean({ value: 1, stdDev: 0.01 }, { value: 0.5, stdDev: 0.02 });
  const [g0, g1] = r.gradient;
  const full = variance(r.gradient, [0.01, 0.02], [[1, 0.5], [0.5, 1]]);
  near(full, (g0 * 0.01) ** 2 + (g1 * 0.02) ** 2 + 2 * 0.5 * g0 * g1 * 0.01 * 0.02, 1e-12);
  near(r.stdDev ** 2, variance(r.gradient, [0.01, 0.02], [[1, 0], [0, 1]]), 1e-12);
});

test('invalid inputs: Uncertain object, standard deviation, nominal point', () => {
  const r = m.f64.trueFromMean({ value: 1, stdDev: 0.01 }, 0.5);
  assert.throws(() => m.f64.trueFromMean(r, 0.5), /correlation/);
  assert.throws(() => m.f64.trueFromMean(r, { value: 0.5, stdDev: 0 }), /correlation/);
  for (const bad of [-1, Infinity, NaN]) {
    assert.throws(() => m.f64.trueFromMean({ value: 1, stdDev: bad }, 0.5),
      e => e instanceof wrapper.OrbitError && e.input === 'std_dev');
  }
  assert.throws(() => m.f64.trueFromMean({ value: 1, stdDev: 0 }, -1),
    e => e instanceof wrapper.OrbitError && e.input === 'e' && e.reason.length > 0);
});

test('near limit: warning in the array and in console.warn, result complete', () => {
  const [r, lines] = warned(() => m.f64.trueFromMean(1, { value: 0.99, stdDev: 0.01 }));
  assert.deepEqual(r.warnings, [{ kind: 'near_limit', input: 'e' }]);
  assert.deepEqual(lines, ['near_limit: e']);
  assert.ok(Number.isFinite(r.stdDev));
});

test('f32 and record inputs work, vectors of outputs are frozen', () => {
  const r = m32.classicalToState({ p: 7000, e: 0.1, i: 0.5, raan: 0, argp: 0, nu: { value: 1, stdDev: 0.01 } }, 398600);
  assert.equal(r.r.length, 3);
  assert.equal(r.r[0].gradient.length, 7);
  assert.ok(Object.isFrozen(r.r) && Object.isFrozen(r.r[0]) && Object.isFrozen(r.r[0].gradient));
  assert.equal(r.r[0].value, m32.classicalToState({ p: 7000, e: 0.1, i: 0.5, raan: 0, argp: 0, nu: 1 }, 398600).r[0]);
});

test('declarations list the plain overload first and the documents show both calls', () => {
  const dts = readFileSync(join(root, 'wasm', 'js', 'orbit.d.ts'), 'utf8').split('\n');
  const at = dts.findIndex(l => l.startsWith('  hohmann('));
  assert.match(dts[at], /r1: number/);
  assert.match(dts[at + 1], /r1: Input/);
  const readme = readFileSync(join(root, 'wasm', 'js', 'README.md'), 'utf8');
  const head = readme.slice(0, readme.indexOf('## Measured numbers'));
  assert.doesNotMatch(head, /stdDev|uncertain/i);
  const section = readme.slice(readme.indexOf('## Measured numbers'), readme.indexOf('\n## Errors'));
  assert.match(section, /f64\.trueFromMean\(1\.0, 0\.1\)/);
  assert.match(section, /\{ value: 1\.0, stdDev: 0\.01 \}/);
  assert.match(section, /Plain calls do not change/);
  assert.match(section, /inputs of this call are independent/);
  assert.match(section, /g\[i\] \* g\[j\] \* u\[i\] \* u\[j\] \* r\[i\]\[j\]/);
  const docs = readFileSync(join(root, 'docs', 'wasm.md'), 'utf8');
  assert.match(docs, /## Measured numbers[\s\S]*Plain calls do not change/);
});

test('the measured example prints the output shown in the README', () => {
  const out = execFileSync('node', [join(root, 'wasm', 'tests', 'measured_example.mjs'), path], { encoding: 'utf8' });
  const readme = readFileSync(join(root, 'wasm', 'js', 'README.md'), 'utf8');
  const shown = readme.split('```text\n1.179469\n')[1].split('```')[0];
  assert.deepEqual(out.trimEnd().split('\n').slice(0, 3), ['1.179469', ...shown.trimEnd().split('\n')]);
  assert.match(readme, /console\.log\(Math\.sqrt\(variance\)\.toFixed\(6\)\); \/\/ 0\.013260/);
  assert.equal(out.trimEnd().split('\n')[3], '0.013260');
});
