// Given generated TLE text, when a language binding calls the functions, then every value
// meets the Rust tolerance and every invalid row names the first bad field.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { load, OrbitError, STATUS } from '../js/orbit.js';

/** @param {(line: string) => number} checksum
 * @param {(a: string, b: string) => import('../js/orbit.js').Tle} parse */
export function replayTle(checksum, parse) {
  const counts = [0, 0, 0];
  for (const line of readFileSync(new URL('../../tests/data/tle.tsv', import.meta.url), 'utf8').trimEnd().split('\n')) {
    if (line.startsWith('#')) continue;
    const f = line.split('\t');
    if (f[0] === 'tle_checksum') {
      assert.equal(checksum(f[2]), Number(f[3])); counts[2]++; continue;
    }
    if (f[1] !== '-') {
      assert.throws(() => parse(f[2], f[3]), e => e instanceof Error && e.message.includes(f[1]));
      counts[1]++; continue;
    }
    const t = parse(f[2], f[3]);
    const values = [t.satnum, t.epoch_year, t.epoch_day, t.ndot, t.nddot, t.bstar,
      t.eccentricity, t.inclination, t.raan, t.arg_perigee, t.mean_anomaly,
      t.mean_motion, t.rev_number, t.element_number];
    values.forEach((v, i) => {
      const want = Number(f[4 + i]);
      assert.ok(Math.abs(v - want) <= 2.3e-16 * Math.abs(want), `${i}: ${v} vs ${want}`);
    });
    assert.equal(t.classification, f[2][7]);
    assert.equal(t.designator, f[2].slice(9, 17));
    assert.equal(t.ephemeris_type, Number(f[2][62]));
    assert.deepEqual(parse(f[2] + '\r\n', f[3] + '\n'), t);
    counts[0]++;
  }
  assert.deepEqual(counts, [80, 26, 40]);
  assert.equal(checksum('1 -5-'), 8);
  // The parser example is taken directly from the published page, so edits are checked.
  const page = readFileSync(new URL('../../docs/wasm.md', import.meta.url), 'utf8');
  const section = page.split('### parseTle\n')[1];
  assert.ok(section);
  const bodies = section.match(/```text\n([^\n]+)\n([^\n]+)\n```/);
  assert.ok(bodies);
  const example = parse(bodies[1] + checksum(bodies[1]), bodies[2] + checksum(bodies[2]));
  assert.equal(example.satnum, 5);
  assert.equal(example.epoch_year, 2000);
  assert.throws(() => parse('1', '2'));
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const m = await load(readFileSync(process.argv[2] ?? 'target/wasm/ricemath_orbit_wasm.wasm'));
  for (const precision of [m.f64, m.f32]) {
    replayTle(precision.tleChecksum, precision.parseTle);
    assert.throws(() => precision.parseTle('1', '2'),
      e => e instanceof OrbitError && e.status % 256 === STATUS.INVALID_INPUT && e.input === 'line1');
    assert.throws(() => precision.call('tle_checksum', [256]), OrbitError);
  }
  console.log('tle: 146 reference rows and examples passed in both interfaces');
}
