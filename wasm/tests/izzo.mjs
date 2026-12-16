// Given one transfer, when the Izzo exports run in f64 and f32, then they agree with the universal-variable
// solvers (the Rust agreement rule of tests/lambert_izzo.rs: 1e-8 for f64), and bad input throws OrbitError.
// Run: node wasm/tests/izzo.mjs target/wasm/ricemath_orbit_wasm.wasm
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, OrbitError, STATUS } from '../js/orbit.js';

const m = await load(await WebAssembly.compile(readFileSync(process.argv[2] ?? 'target/wasm/ricemath_orbit_wasm.wasm')));
const r1 = [7000, 0, 0], r2 = [0, 8000, 0], mu = 398600.4418;
const near = (a, b, tol) => a.forEach((x, i) => assert.ok(Math.abs(x - b[i]) <= tol * (Math.abs(b[i]) + 1e-3), `${x} vs ${b[i]}`));
{
  const izzo = m.f64.lambertIzzo(r1, r2, 3000, mu, 0), base = m.f64.lambert(r1, r2, 3000, mu, 0);
  near(izzo.v1, base.v1, 1e-8); near(izzo.v2, base.v2, 1e-8);
  const narrow = m.f32.lambertIzzo(r1, r2, 3000, mu, 0);
  near(narrow.v1, izzo.v1, 1e-3);
}
// Izzo `right_branch` 1 is the larger x, the opposite of `lambertMulti`.
for (const right of [0, 1]) {
  const izzo = m.f64.lambertIzzoMulti(r1, r2, 20000, mu, 0, 1, right);
  const base = m.f64.lambertMulti(r1, r2, 20000, mu, 0, 1, 1 - right);
  near(izzo.v1, base.v1, 1e-8); near(izzo.v2, base.v2, 1e-8);
  near(m.f32.lambertIzzoMulti(r1, r2, 20000, mu, 0, 1, right).v1, izzo.v1, 1e-2);
}
assert.throws(() => m.f64.lambertIzzoMulti(r1, r2, 20000, mu, 0, 1, 2),
  e => e instanceof OrbitError && e.status === STATUS.INVALID_INPUT + 256 * 7);
assert.throws(() => m.f64.lambertIzzo(r1, r2, -1, mu, 0), OrbitError);
console.log('wasm izzo: agreement checks passed');
