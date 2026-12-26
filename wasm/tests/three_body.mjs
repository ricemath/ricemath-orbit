// Given the three-body reference file, every row must agree within 64 eps times its scale.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, OrbitError, STATUS } from '../js/orbit.js';

const m = (await load(readFileSync(process.argv[2] ?? 'target/wasm/ricemath_orbit_wasm.wasm'))).f64;
const text = readFileSync(new URL('../../tests/data/three_body.tsv', import.meta.url), 'utf8');
const sample = () => {
  const p = Array.from({ length: 6 }, () => Array(6).fill(0));
  [1e-6, 2e-6, 1.5e-6, 1e-12, 3e-12, 2e-12].forEach((d, i) => { p[i][i] = d; });
  p[0][3] = p[3][0] = 3e-10;
  p[1][4] = p[4][1] = -5e-10;
  return p;
};
const eps = 2 ** -52;
let rows = 0;
for (const line of text.split('\n').filter(l => l && !l.startsWith('#')).slice(1)) {
  const f = line.split('\t');
  const a = f.slice(2, 10).map(Number).map(x => (Number.isNaN(x) ? 0 : x));
  const oracle = Number(f[10]), scale = Number(f[11]);
  const idx = i => f[1].charCodeAt(i) - 48;
  const state = { r: a.slice(0, 3), v: a.slice(3, 6) };
  const unit = Math.max(Math.abs(oracle), 1);
  let got, bound = unit;
  switch (f[0]) {
    case 'lagrange_points': got = Object.values(m.lagrangePoints(a[0]))[idx(1) - 1][0]; break;
    case 'jacobi_constant':
      if (f[1][0] === 'L') {
        got = m.jacobiConstant(Object.values(m.lagrangePoints(a[0]))[idx(1) - 1], [0, 0, 0], a[0]);
      } else got = m.jacobiConstant(a.slice(0, 3), a.slice(3, 6), a[6]);
      break;
    case 'cr3bp_acceleration': got = m.cr3bpAcceleration(a.slice(0, 3), a.slice(3, 6), a[6])[idx(0)]; break;
    case 'state_transition_matrix': got = m.stateTransitionMatrix(state, a[6], a[7])[idx(0)][idx(1)]; bound = scale; break;
    case 'cr3bp_mass_ratio': got = m.cr3bpMassRatio(a[0], a[1]); bound = Math.abs(oracle); break;
    case 'cr3bp_angular_rate': got = m.cr3bpAngularRate(a[0], a[1]); bound = Math.abs(oracle); break;
    case 'cr3bp_to_si': case 'cr3bp_from_si': {
      const o = (f[0] === 'cr3bp_to_si' ? m.cr3bpToSi : m.cr3bpFromSi)(state, a[6], a[7]);
      got = [...o.r, ...o.v][idx(0)]; bound = Math.abs(oracle); break;
    }
    case 'cr3bp_time_to_si': got = m.cr3bpTimeToSi(a[0], a[1]); bound = Math.abs(oracle); break;
    case 'cr3bp_time_from_si': got = m.cr3bpTimeFromSi(a[0], a[1]); bound = Math.abs(oracle); break;
    case 'propagate_covariance':
      got = m.propagateCovariance(state, sample(), a[6], a[7])[idx(0)][idx(1)]; bound = scale; break;
    case 'propagate_covariance_with_noise':
      got = m.propagateCovarianceWithNoise(state, sample(), sample(), a[6], a[7])[idx(0)][idx(1)]; bound = scale; break;
    default: assert.fail(`unknown function ${f[0]}`);
  }
  const ratio = Math.abs(got - oracle) / (eps * bound);
  assert.ok(ratio <= 64, `${f[0]} ${f[1]}: got ${got}, oracle ${oracle}, ratio ${ratio}`);
  rows += 1;
}
assert.ok(rows > 500, `rows ${rows}`);

// One invalid input per area: the error names the argument.
const bad = (call, input) => assert.throws(call, e => e instanceof OrbitError &&
  e.status % 256 === STATUS.INVALID_INPUT && e.input === input);
bad(() => m.lagrangePoints(0.6), 'm');
bad(() => m.cr3bpMassRatio(1, 2), 'm2');
bad(() => m.propagateCovariance({ r: [1, 0, 0], v: [0, 1, 0] }, sample().map((r, i) => r.map((x, j) => (i === 0 && j === 0 ? -1 : x))), 1, 1), 'cov');
bad(() => m.stateTransitionMatrix({ r: [0, 0, 0], v: [0, 1, 0] }, 1, 1), 'r');
assert.throws(() => m.propagateCovariance({ r: [1, 0, 0], v: [0, 1, 0] }, [[1]], 1, 1), e => e instanceof OrbitError);
console.log(`three-body: ${rows} rows ok`);
