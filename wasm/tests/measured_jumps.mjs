// Given seams near the nominal point, when measured calls run, then corners give near_limit with a
// larger deviation, jumps give an unavailable output (an error when no output is left), and the
// outputs that a seam does not touch stay. Run: node --test wasm/tests/measured_jumps.mjs
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import * as wrapper from '../js/orbit.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const path = [join(root, 'wasm', 'js', 'orbit.wasm'), join(root, 'target', 'wasm', 'ricemath_orbit_wasm.wasm'),
  join(root, 'target', 'wasm32-unknown-unknown', 'release', 'ricemath_orbit_wasm.wasm')].find(existsSync);
const { f64 } = await wrapper.load(readFileSync(path));
const elements = { p: 7000, e: 0.1, i: 0.5, raan: 0, argp: 0, nu: 1 };
const j2 = [0, 398600, 1.08e-3, 6378];
const quiet = run => { const w = console.warn; console.warn = () => {}; try { return run(); } finally { console.warn = w; } };

test('a wrapped angle near its seam is unavailable and the other outputs stay', () => {
  const r = f64.propagateJ2Secular({ ...elements, nu: { value: 3.14159, stdDev: 1e-3 } }, ...j2);
  assert.equal(r.nu.value, null);
  assert.equal(r.nu.stdDev, null);
  assert.equal(r.nu.gradient, null);
  assert.match(r.nu.unavailable, /jumps/);
  assert.equal(r.p.value, 7000);
  assert.equal(r.p.stdDev, 0);
  assert.equal(r.raan.unavailable, undefined);
});

test('a jump of the only output raises an error', () => {
  assert.throws(() => f64.meanLongitudeFromTrue(0, 0, { value: 6.283185, stdDev: 1e-3 }),
    e => e instanceof wrapper.OrbitError && /jumps/.test(e.reason));
  assert.throws(() => f64.trueFromMean(0.5, { value: 1, stdDev: 1e-6 }),
    e => e instanceof wrapper.OrbitError && e.status === wrapper.STATUS.NO_VALUE);
});

test('a corner gives near_limit, a larger deviation and a whole gradient', () => {
  const r = quiet(() => f64.phasing(1, { value: 0, stdDev: 1e-6 }, 1, 1));
  for (const out of Object.values(r)) {
    assert.deepEqual(out.warnings, [{ kind: 'near_limit', input: 'phase' }]);
    assert.equal(out.gradient.length, 3);
    assert.ok(out.stdDev >= 0);
  }
  assert.ok(r.dv1.stdDev > 0);
});
