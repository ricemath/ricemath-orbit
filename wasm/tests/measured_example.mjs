// The measured example of wasm/js/README.md and docs/wasm.md; its output is in both documents.
// Run: node wasm/tests/measured_example.mjs [module.wasm]
import { readFileSync } from 'node:fs';
import { load } from '../js/orbit.js';

const orbit = await load(readFileSync(process.argv[2] ?? 'target/wasm/ricemath_orbit_wasm.wasm'));
const { f64 } = orbit;

// A plain call: numbers in, numbers out.
const plain = f64.trueFromMean(1.0, 0.1);
// The same call with measured inputs: the inputs are independent.
const r = f64.trueFromMean({ value: 1.0, stdDev: 0.01 }, { value: 0.1, stdDev: 0.002 });
console.log(plain.toFixed(6));
console.log(r.value.toFixed(6), r.stdDev.toFixed(6));
console.log(r.gradient.map(g => g.toFixed(6)).join(' '));

// Correlated inputs: variance = sum of g[i] g[j] u[i] u[j] r[i][j].
const u = [0.01, 0.002], corr = [[1, 0.5], [0.5, 1]];
let variance = 0;
r.gradient.forEach((gi, i) => r.gradient.forEach((gj, j) => { variance += gi * gj * u[i] * u[j] * corr[i][j]; }));
console.log(Math.sqrt(variance).toFixed(6));
