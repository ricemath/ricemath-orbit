import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { load } from '../js/orbit.js';
import { inventory } from '../js/number-forms.js';
import { examples } from './number-forms-examples.mjs';

const m = await load(readFileSync('target/wasm/ricemath_orbit_wasm.wasm'));
const data = new Map(examples);
const map = (value, leaf) => typeof value === 'number' ? leaf(value) : Array.isArray(value) ?
  value.map(x => map(x, leaf)) : Object.fromEntries(Object.entries(value).map(([k, v]) => [k, map(v, leaf)]));
function fraction(x) {
  const [base, exponent = '0'] = String(x).split('e');
  const places = (base.split('.')[1]?.length ?? 0) - Number(exponent);
  return places < 0 ? { num: BigInt(base.replace('.', '')) * 10n ** BigInt(-places), den: 1n } :
    { num: BigInt(base.replace('.', '')), den: 10n ** BigInt(places) };
}
function outcome(fn) {
  try { return { value: fn() }; }
  catch (error) { return { error: error.code ?? error.constructor.name, input: error.input }; }
}
const indexed = readFileSync('docs/number-forms.tsv', 'utf8').trimEnd().split('\n');
test('every indexed form is installed and no dash form is installed', () => {
  const rows = new Map(indexed.slice(1).map(line => { const r = line.split('\t'); return [r[1], r]; }));
  for (const [member, core, , , modes] of inventory) {
    for (const [suffix, col] of [['F32', 3], ['Ratio', 5]]) {
      assert.equal(modes.includes(suffix), rows.get(core)[col] !== '-', core + suffix);
      for (const type of ['f64', 'f32']) assert.equal(typeof m[type][member + suffix],
        modes.includes(suffix) ? 'function' : 'undefined', type + '.' + member + suffix);
    }
    rows.delete(core);
  }
  for (const [core, r] of rows) assert.ok(r[3] === '-' && r[5] === '-', core);
});
for (const [member, , spec, , modes, formula] of inventory) {
  if (!modes.length) continue;
  const args = data.get(member);
  assert.ok(args, member + ' example');
  const fields = spec.split(' ');
  const realArgs = (leaf) => args.map((x, i) => ['revs', 'direction', 'right_branch'].includes(fields[i]) ? x : map(x, leaf));
  for (const type of ['f64', 'f32']) {
    if (modes.includes('F32')) test(`${type}.${member}F32 indexed example`, () => {
      assert.deepEqual(outcome(() => m[type][member + 'F32'](...args)),
        outcome(() => m.f32[member](...realArgs(Math.fround))));
    });
    if (modes.includes('Ratio')) test(`${type}.${member}Ratio indexed example and integers`, () => {
      const inputs = realArgs(fraction);
      const expected = outcome(() => m.f64[member](...realArgs(x => {
        const r = fraction(x); return Number(r.num) / Number(r.den);
      })));
      const actual = outcome(() => m[type][member + 'Ratio'](...inputs));
      if (formula && actual.value) {
        assert.equal(typeof actual.value.num, 'bigint');
        assert.equal(typeof actual.value.den, 'bigint');
        const got = Number(actual.value.num) / Number(actual.value.den);
        assert.ok(Math.abs(got - expected.value) <= 4 * Number.EPSILON * Math.abs(expected.value));
      } else assert.deepEqual(actual, expected);
      const integerArgs = realArgs(x => BigInt(Math.trunc(x)));
      const mixed = integerArgs.map((x, i) => i % 2 ? map(args[i], y => ({ num: BigInt(Math.trunc(y)), den: 1n })) : x);
      // Preserve count selectors in mixed calls.
      fields.forEach((key, i) => { if (['revs', 'direction', 'right_branch'].includes(key)) mixed[i] = args[i]; });
      assert.deepEqual(outcome(() => m[type][member + 'Ratio'](...mixed)),
        outcome(() => m[type][member + 'Ratio'](...integerArgs)));
    });
  }
  if (modes.includes('Ratio')) test(`${member}Ratio validates every real input`, () => {
    fields.forEach((field, i) => {
      if (['revs', 'direction', 'right_branch'].includes(field)) return;
      for (const bad of [{ num: 1n, den: 0n }, 1n << 63n, -(1n << 63n) - 1n,
        ...(!formula ? [2n ** 53n + 1n, { num: 2n ** 53n + 1n, den: 1n }] : [])]) {
        const inputs = realArgs(fraction);
        inputs[i] = map(args[i], () => bad);
        assert.throws(() => m.f64[member + 'Ratio'](...inputs), RangeError, field);
      }
    });
  });
}
test('large integer remains exact; negative denominators reduce; f32 overflow errors', () => {
  const large = 2n ** 53n + 1n;
  assert.deepEqual(m.f64.constantAccelerationTimeRatio(large, 1n), { num: large, den: 1n });
  assert.deepEqual(m.f64.constantAccelerationTimeRatio({ num: -3n, den: -2n }, 3n), { num: 1n, den: 2n });
  assert.throws(() => m.f64.stumpffC2F32(1e40));
  assert.throws(() => m.f64.cr3bpMassRatioRatio(large - 1n, large), /m2/);
});

test('each exact formula preserves integer identities beyond double precision', () => {
  const x = 2n ** 53n + 1n;
  const fn = m.f64;
  assert.deepEqual(fn.constantAccelerationTimeRatio(x, 1n), { num: x, den: 1n });
  assert.deepEqual(fn.groundTrackShiftRatio(x, 1n), { num: -x, den: 1n });
  assert.deepEqual(fn.hillDriftRateRatio(2n, x), { num: -3n * x, den: 1n });
  assert.deepEqual(fn.cr3bpMassRatioRatio(x, 1n), { num: 1n, den: x + 1n });
  assert.deepEqual(fn.cr3bpTimeToSiRatio(x, 1n), { num: x, den: 1n });
  assert.deepEqual(fn.cr3bpTimeFromSiRatio(x, 1n), { num: x, den: 1n });
});
