// Given the rows of tests/data/relative.tsv, when each function runs through the module,
// then the value is within k * eps * scale of the oracle (f64) and an error row throws the named error.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, OrbitError, STATUS } from '../js/orbit.js';

const module = await WebAssembly.compile(readFileSync(process.argv[2] ?? 'target/wasm/ricemath_orbit_wasm.wasm'));
const { f64 } = await load(module);
const rows = readFileSync(new URL('../../tests/data/relative.tsv', import.meta.url), 'utf8')
  .split('\n').filter(l => l && !l.startsWith('#') && !l.startsWith('function'));
const number = x => ({ nan: NaN, inf: Infinity, '-inf': -Infinity })[x] ?? Number(x);
const vec = (a, at) => [a[at], a[at + 1], a[at + 2]];
const run = (name, variant, a) => {
  const digit = i => variant.charCodeAt(i) - 48;
  switch (name) {
    case 'cw_state_transition': return f64.cwStateTransition(a[0], a[1])[digit(0)][digit(1)];
    case 'cw_propagate': {
      const s = f64.cwPropagate(vec(a, 2), vec(a, 5), a[0], a[1]);
      return [...s.r, ...s.v][digit(0)];
    }
    case 'cw_two_impulse': {
      const b = f64.cwTwoImpulse(vec(a, 2), vec(a, 5), a[0], a[1]);
      return (variant.startsWith('dv1') ? b.dv1 : b.dv2)[digit(3)];
    }
    case 'hill_drift_per_orbit': return f64.hillDriftPerOrbit(a[0]);
    case 'hill_drift_rate': return f64.hillDriftRate(a[0], a[1]);
    case 'edelbaum_delta_v': return f64.edelbaumDeltaV(a[0], a[1], a[2]);
    case 'edelbaum_start_yaw': return f64.edelbaumStartYaw(a[0], a[1], a[2]);
    case 'constant_acceleration_time': return f64.constantAccelerationTime(a[0], a[1]);
    case 'oberth_excess_speed': return f64.oberthExcessSpeed(a[0], a[1], a[2], a[3]);
    case 'ground_track_shift': return f64.groundTrackShift(a[0], a[1]);
    case 'repeat_ground_track_semi_major_axis': return f64.repeatGroundTrackSemiMajorAxis(a[0], a[1], a[2], a[3]);
    default: throw new Error(`unknown function ${name}`);
  }
};
const seen = new Set();
for (const line of rows) {
  const f = line.split('\t');
  assert.equal(f.length, 14, line);
  const args = f.slice(2, 10).filter(x => x !== '-').map(number);
  seen.add(f[0]);
  const [error, oracle, scale, k] = [f[10], f[11], f[12], f[13]];
  if (error === '-') {
    const got = run(f[0], f[1], args);
    assert.ok(Math.abs(got - Number(oracle)) <= Number(k) * Number.EPSILON * Number(scale), `${line}: ${got}`);
  } else {
    assert.throws(() => run(f[0], f[1], args), e => e instanceof OrbitError &&
      (error === '!' ? e.status === STATUS.NO_VALUE : e.status === STATUS.INVALID_INPUT && e.input === error), line);
  }
}
assert.equal(seen.size, 11);
console.log(`relative: ${rows.length} rows passed`);
