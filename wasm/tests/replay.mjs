import { replayTle } from './tle.mjs';
// Given native R rows, every precision must reproduce status, detail and all result bits.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, OrbitError, STATUS } from '../js/orbit.js';

const module = await WebAssembly.compile(readFileSync(process.argv[3] ?? 'target/wasm/ricemath_orbit_wasm.wasm'));
assert.deepEqual(WebAssembly.Module.imports(module), [], 'module must have no imports');
const m = await load(module);
const buffer = new ArrayBuffer(8), view = new DataView(buffer);
const fromBits = hex => {
  assert.match(hex, /^[0-9a-f]{16}$/);
  view.setBigUint64(0, BigInt(`0x${hex}`), true);
  return view.getFloat64(0, true);
};
const bits = value => {
  view.setFloat64(0, value, true);
  return view.getBigUint64(0, true).toString(16).padStart(16, '0');
};
const hex = values => values.length ? values.map(bits).join(',') : '-';
const fields = {
  classical: ['p', 'e', 'i', 'raan', 'argp', 'nu'],
  equinoctial: ['p', 'f', 'g', 'h', 'k', 'l'],
  delaunay: ['big_l', 'big_g', 'big_h', 'l', 'g', 'h'],
};
function namedArgs(name, values) {
  const a = [...values];
  if (name.startsWith('lambert') || ['add', 'sub', 'dot', 'cross', 'cw_propagate', 'cw_two_impulse', 'cr3bp_acceleration', 'jacobi_constant'].includes(name)) {
    return [a.splice(0, 3), a.splice(0, 3), ...a];
  }
  if (name === 'norm') return [a];
  if (name === 'scale') return [a.shift(), a];
  let shape;
  if (name.startsWith('classical_to_') || name === 'propagate_j2_secular') shape = 'classical';
  if (name.startsWith('equinoctial_to_')) shape = 'equinoctial';
  if (name.startsWith('delaunay_to_')) shape = 'delaunay';
  if (name.startsWith('state_to_') || name === 'propagate') {
    return [{ r: a.splice(0, 3), v: a.splice(0, 3) }, ...a];
  }
  if (shape) return [Object.fromEntries(fields[shape].map(key => [key, a.shift()])), ...a];
  return a;
}
const member = name => name.replace(/_([a-z0-9])/g, (_, letter) => letter.toUpperCase());
const flatten = value => typeof value === 'number' ? [value] :
  Object.values(value).flatMap(flatten);
function namedCall(type, name, args) {
  return flatten(m[type][member(name)](...namedArgs(name, args)));
}
let rows = 0, differences = 0, end;
const seen = { f64: new Set(), f32: new Set() };
const cases = new Set();
for (const line of readFileSync(process.argv[2] ?? 'target/wasm/fixture_results.tsv', 'utf8').trimEnd().split('\n')) {
  if (line.startsWith('END ')) {
    assert.equal(end, undefined, 'one END line');
    assert.match(line, /^END \d+$/);
    end = Number(line.slice(4));
    continue;
  }
  assert.equal(end, undefined, 'END must be last');
  const cells = line.split('\t');
  assert.equal(cells.length, 8, 'R columns');
  const [tag, type, number, case_, arguments_, expected, status, detail] = cells;
  assert.equal(tag, 'R');
  assert.ok(Object.hasOwn(seen, type), 'precision');
  assert.match(number, /^\d+$/);
  const name = m.functionNames[Number(number)];
  assert.ok(name, `unknown function ${number}`);
  assert.ok(!cases.has(case_), `duplicate case ${case_}`);
  cases.add(case_);
  seen[type].add(Number(number));
  const args = arguments_ === '-' ? [] : arguments_.split(',').map(fromBits);
  let result = [], actualStatus = 0, actualDetail = '-';
  try { result = m[type].call(name, args); }
  catch (error) {
    if (!(error instanceof OrbitError)) throw error;
    actualStatus = error.status;
    actualDetail = error.input || '-';
  }
  const actual = `${actualStatus}\t${actualDetail}\t${hex(result)}`;
  const want = `${status}\t${detail}\t${expected}`;
  if (actual !== want) {
    if (differences < 20) console.error(`${case_} ${type} ${name}: expected ${want}; got ${actual}`);
    differences++;
  }
  let namedStatus = 0, namedDetail = '-', namedResult = [];
  try { namedResult = namedCall(type, name, args); }
  catch (error) {
    if (!(error instanceof OrbitError)) throw error;
    namedStatus = error.status;
    namedDetail = error.input || '-';
  }
  assert.equal(`${namedStatus}\t${namedDetail}\t${hex(namedResult)}`, want,
    `named wrapper: ${type} ${name} ${case_}`);
  rows++;
}
assert.equal(rows, end, 'row count must equal END');
for (const type of ['f64', 'f32']) {
  replayTle(m[type].tleChecksum, m[type].parseTle);
  // The text functions have their own tests; the three-body and covariance functions are
  // replayed against tests/data/three_body.tsv by three_body.mjs.
  for (const name of ['tle_checksum', 'parse_tle', 'sgp4_init', 'sgp4_propagate', 'sgp4_free',
    'cr3bp_mass_ratio', 'cr3bp_acceleration', 'jacobi_constant', 'lagrange_points',
    'cr3bp_angular_rate', 'cr3bp_to_si', 'cr3bp_from_si', 'cr3bp_time_to_si',
    'cr3bp_time_from_si', 'state_transition_matrix', 'propagate_covariance',
    'propagate_covariance_with_noise']) seen[type].add(m.functionNames.indexOf(name));
  for (const [number, name] of m.functionNames.entries()) {
    assert.ok(seen[type].has(number), `${type}: no fixture row for ${number} ${name}`);
  }
  const f = m[type];
  assert.equal(hex([f.trueFromEccentric(0.7, 0.2)]), hex(f.call('true_from_eccentric', [0.7, 0.2])));
  const burn = f.hohmann(1, 2, 1);
  assert.equal(hex([burn.dv1, burn.dv2, burn.tof]), hex(f.call('hohmann', [1, 2, 1])));
  assert.equal(hex(f.cross([1, 2, 3], [4, 5, 6])), hex(f.call('cross', [1, 2, 3, 4, 5, 6])));
}
assert.equal(differences, 0, `${differences} differing fixture rows`);
console.log(`wasm replay: ${rows} fixture rows with equal bits`);

// Given independent O points, when raw and named calls run, then every component meets the core bound.
const freshLines = readFileSync('tests/sverif/generated/fresh_points.tsv', 'utf8')
  .trimEnd().split('\n').filter(line => !line.startsWith('#'));
const columns = freshLines.shift().split('\t');
let freshCount = 0;
for (const line of freshLines) {
  const row = Object.fromEntries(line.split('\t').map((cell, i) => [columns[i], cell]));
  const args = Array.from({ length: 10 }, (_, i) => row[`a${i + 1}`]).filter(x => x !== '-').map(Number);
  // The table lists n and t first; the call takes the two vectors first.
  if (row.function === 'cw_propagate') args.push(...args.splice(0, 2));
  if (row.function.startsWith('lambert')) {
    const [direction, revs, branch] = row.variant.split('/')[0].split(':');
    args.push(direction === 'retrograde' ? 1 : 0);
    if (row.function === 'lambert_multi') args.push(Number(revs), branch === 'right' ? 1 : 0);
  }
  // Open finding F7: this entry loses relative accuracy at a small n t; tests/sverif.rs holds it as ignored.
  if (row.function === 'cw_state_transition' && row.variant === '10' && args[0] * args[1] < 1e-2) continue;
  for (const type of ['f64', 'f32']) {
    const outputs = m[type].call(row.function, args);
    const named = namedCall(type, row.function, args);
    assert.equal(hex(named), hex(outputs), `fresh named ${row.function}`);
    const component = row.variant.split('/').at(-1);
    const shapes = {
      classical_to_state: ['r_x', 'r_y', 'r_z', 'v_x', 'v_y', 'v_z'],
      equinoctial_to_state: ['r_x', 'r_y', 'r_z', 'v_x', 'v_y', 'v_z'],
      propagate: ['r_x', 'r_y', 'r_z', 'v_x', 'v_y', 'v_z'],
      state_to_classical: fields.classical, equinoctial_to_classical: fields.classical,
      state_to_equinoctial: fields.equinoctial, classical_to_equinoctial: fields.equinoctial,
      lambert: ['v1_x', 'v1_y', 'v1_z', 'v2_x', 'v2_y', 'v2_z'],
      lambert_multi: ['v1_x', 'v1_y', 'v1_z', 'v2_x', 'v2_y', 'v2_z'],
      lambert_min_energy: ['semi_major_axis', 'tof'], propagate_j2_secular: fields.classical,
      hohmann: ['dv1', 'dv2', 'tof'], phasing: ['dv1', 'dv2', 'tof'],
      bielliptic: ['dv1', 'dv2', 'dv3', 'tof'],
      j2_rates: ['raan_dot', 'argp_dot', 'mean_anomaly_dot'],
      classical_to_delaunay: ['big_l', 'big_g', 'big_h', 'l', 'g', 'h'],
      delaunay_to_classical: fields.classical,
      // Five points of three numbers each: x of point k is entry 3 (k - 1); y of L4 is entry 10.
      lagrange_points: ['x1', null, null, 'x2', null, null, 'x3', null, null, 'x4', 'y4', null, 'x5'],
    };
    // Functions whose components are numbered in the table (vector or matrix entries).
    const numbered = ['cr3bp_acceleration', 'cw_propagate', 'cw_state_transition'];
    assert.ok(component === '-' || numbered.includes(row.function) || shapes[row.function],
      `fresh component shape missing for ${row.function}`);
    const index = component === '-' ? 0 :
      row.function === 'cw_state_transition' ? 6 * Number(component[0]) + Number(component[1]) :
      numbered.includes(row.function) ? Number(component) : shapes[row.function].indexOf(component);
    assert.ok(index >= 0, `fresh component ${row.function} ${component}`);
    const suffix = type.slice(1);
    const oracle = Number(row[`o${suffix}`]);
    const bound = Number(row.k) * 2 ** (type === 'f64' ? -52 : -23) * Number(row[`scale${suffix}`]);
    assert.ok(Math.abs(outputs[index] - oracle) <= bound, `fresh O ${type} ${row.function} ${component}`);
    freshCount++;
  }
}
assert.ok(freshCount > 0);
// Given transport misuse, when rejected, then results clear and the next valid call succeeds.
assert.match(readFileSync('Cargo.toml', 'utf8'), new RegExp(`version = "${m.version.replaceAll('.', '\\.')}"`));
assert.deepEqual(STATUS, { OK: 0, INVALID_INPUT: 1, NO_VALUE: 2, NO_CONVERGENCE: 3,
  NULL_POINTER: 4, PANIC: 5, UNKNOWN_ERROR: 6, BAD_CALL: 100 });
const badCall = fn => assert.throws(fn, error => error instanceof OrbitError && error.status === STATUS.BAD_CALL);
for (const type of ['f64', 'f32']) {
  badCall(() => m[type].call('missing', []));
  badCall(() => m[type].call('stumpff_c2', []));
  badCall(() => m[type].call('stumpff_c2', [0, 0]));
  badCall(() => m[type].call('stumpff_c2', { length: 16777217 }));
  badCall(() => m[type].call('stumpff_c2', ['0']));
  badCall(() => m[type].cross([1, 2], [1, 2, 3]));
  badCall(() => m[type].stumpffC2());
  // Given a public Kepler call that exhausts its iteration budget, preserve the
  // convergence category and allow the following ordinary call to succeed.
  const maximum = type === 'f64' ? Number.MAX_VALUE : (2 ** 128 - 2 ** 104);
  const epsilon = 2 ** (type === 'f64' ? -52 : -23);
  assert.throws(() => m[type].hyperbolicFromMean(maximum, 1 + epsilon),
    error => error instanceof OrbitError && error.status === STATUS.NO_CONVERGENCE);
  assert.equal(m.exports.rm_orbit_wasm_result_len(), 0);
  assert.equal(m[type].stumpffC2(0), 0.5);
  const saved = m[type].cross([1, 2, 3], [4, 5, 6]);
  assert.ok(Object.isFrozen(saved));
  assert.throws(() => m[type].trueFromEccentric(NaN, 0), OrbitError);
  assert.equal(m.exports.rm_orbit_wasm_result_len(), 0);
  assert.deepEqual(saved, [-3, 6, -3]);
  assert.equal(m[type].stumpffC2(0), 0.5);
}
for (const invoke of [m.exports.rm_orbit_wasm_call, m.exports.rm_orbit_wasm_call_f32]) {
  assert.equal(invoke(999), STATUS.BAD_CALL);
  assert.equal(m.exports.rm_orbit_wasm_result_len(), 0);
}
assert.equal(m.exports.rm_orbit_wasm_args(16777217), 0);
assert.equal(m.exports.rm_orbit_wasm_result_len(), 0);
console.log(`wasm fresh O: ${freshCount} component/precision checks, raw and named`);
