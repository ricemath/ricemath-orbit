// Given native R rows, every precision must reproduce status, detail and all result bits.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, OrbitError } from '../js/orbit.js';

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
  rows++;
}
assert.equal(rows, end, 'row count must equal END');
for (const type of ['f64', 'f32']) {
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
