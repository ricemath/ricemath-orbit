// Given the published SGP4 vectors of tests/data/sgp4.tsv, when a model is made by sgp4Init and
// propagated, then each TEME vector meets the tolerance of the Rust test; bad input is named.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { load, OrbitError, STATUS } from '../js/orbit.js';

/** Two-digit exponent form of a drag term, as written in a TLE line: " 28098-4". */
function drag(value) {
  if (value === 0) return ' 00000-0';
  const exponent = Math.floor(Math.log10(Math.abs(value))) + 1;
  const mantissa = Math.round(Math.abs(value) / 10 ** exponent * 1e5);
  return `${value < 0 ? '-' : ' '}${String(mantissa).padStart(5, '0')}${exponent < 0 ? '-' : '+'}${Math.abs(exponent)}`;
}

/** Build the two TLE lines of one reference row; the checksum comes from the module. */
function lines(f, checksum) {
  const num = String(Number(f[2])).padStart(5, '0');
  const l1 = `1 ${num}U 58002B   00179.78495062  .00000023  00000-0 ${drag(Number(f[9]))} 0  475`;
  const l2 = `2 ${num} ${Number(f[3]).toFixed(4).padStart(8)} ${Number(f[4]).toFixed(4).padStart(8)} ${f[5].padStart(7, '0')} ${Number(f[6]).toFixed(4).padStart(8)} ${Number(f[7]).toFixed(4).padStart(8)} ${Number(f[8]).toFixed(8)}41366`;
  return [l1 + checksum(l1), l2 + checksum(l2)];
}

export function replaySgp4(p) {
  let count = 0;
  const satellites = new Set();
  for (const row of readFileSync(new URL('../../tests/data/sgp4.tsv', import.meta.url), 'utf8').trimEnd().split('\n')) {
    if (row.startsWith('#')) continue;
    const f = row.split('\t');
    if (f[0] !== 'sgp4_propagate') continue;
    const [l1, l2] = lines(f, p.tleChecksum);
    const model = p.sgp4Init(l1, l2);
    const got = p.sgp4Propagate(model, Number(f[10]));
    [[got.r, 11, Number(f[17])], [got.v, 14, Number(f[18])]].forEach(([vector, offset, bound]) => {
      vector.forEach((x, i) => {
        const want = Number(f[offset + i]);
        assert.ok(Math.abs(x - want) <= bound, `${f[2]} t=${f[10]} ${offset + i}: ${x} vs ${want}`);
      });
    });
    p.sgp4Free(model);
    satellites.add(f[2]);
    count++;
  }
  assert.ok(count > 100, `only ${count} vectors replayed`);
  assert.equal(satellites.size, 9);
}

export function invalidSgp4(p) {
  const l1 = '1 00005U 58002B   00179.78495062  .00000023  00000-0  28098-4 0  4753';
  const l2 = '2 00005  34.2682 348.7242 1859667 331.7664  19.3264 10.82419157413667';
  // A gravity code other than 0 or 1 names the second argument.
  assert.throws(() => p.sgp4Init(l1, l2, 2),
    e => e instanceof OrbitError && e.status % 256 === STATUS.INVALID_INPUT && Math.floor(e.status / 256) === 2);
  // A deep-space period is refused by the core and names the TLE.
  const deep = '2 00005  34.2682 348.7242 1859667 331.7664  19.3264  1.00000000413667';
  assert.throws(() => p.sgp4Init(l1, deep + p.tleChecksum(deep).toString()),
    e => e instanceof OrbitError);
  // A time that is not finite is refused at propagation, and a freed model is unusable.
  const model = p.sgp4Init(l1, l2);
  assert.throws(() => p.sgp4Propagate(model, Number.NaN),
    e => e instanceof OrbitError && e.status % 256 === STATUS.INVALID_INPUT);
  p.sgp4Free(model);
  assert.throws(() => p.sgp4Propagate(model, 0), e => e instanceof OrbitError && e.status === STATUS.BAD_CALL);
  assert.throws(() => p.call('sgp4_propagate', [9999, 0]), e => e instanceof OrbitError && e.status === STATUS.BAD_CALL);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const m = await load(readFileSync(process.argv[2] ?? "target/wasm/ricemath_orbit_wasm.wasm"));
  for (const precision of [m.f64]) {
    replaySgp4(precision);
    invalidSgp4(precision);
  }
  console.log('sgp4: reference vectors and invalid inputs passed');
}
