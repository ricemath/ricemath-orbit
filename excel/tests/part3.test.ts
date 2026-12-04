import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/orbit.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits } from "./lib/fixtures.ts";
const wasm = process.env.RICEMATH_ORBIT_WASM;
assert.ok(wasm);
const orbit = await load(readFileSync(wasm));
setEngine(orbit);
type Binding = (...args: (number | number[][])[]) => number | number[][];
const bindings = functions as unknown as Record<string, Binding>;
const members = orbit.f64 as unknown as Record<string, (...args: unknown[]) => unknown>;
function flat(value: unknown): number[] {
  if (typeof value === "number") return [value];
  if (Array.isArray(value)) return value.flatMap(flat);
  assert.ok(value && typeof value === "object");
  return Object.values(value).flatMap(flat);
}
for (const n of [0, 1]) {
  const c = { p: 2, e: n * 0.3, i: n * 0.4, raan: 0.2, argp: 0.3, nu: -0.4 };
  const q = { p: 2, f: n * 0.2, g: -n * 0.1, h: n * 0.3, k: 0.1, l: 0.4 };
  const d = { big_l: 2, big_g: 2 - n * 0.5, big_h: n * 0.5, l: -0.4, g: 0.3, h: 0.2 };
  const s = { r: [1, 0, 0], v: [0, 1, n * 0.2] };
  const a = [1, -0, 3 + n],
    b = [0, 1, n];
  const cases: [string, unknown[]][] = [
    ["dot", [a, b]],
    ["cross", [a, b]],
    ["norm", [a]],
    ["classicalToState", [c, 1]],
    ["stateToClassical", [s, 1]],
    ["classicalToDelaunay", [c, 1]],
    ["delaunayToClassical", [d, 1]],
    ["flightPathAngle", [n * 1.2, -0.3]],
    ["radiusAtTrue", [2, n * 1.2, -0.3]],
    ["speedAtTrue", [2, n * 1.2, -0.3, 1]],
    ["trueAtRadius", [2, 0.5, 2 + n]],
    ["equinoctialToState", [q, 1]],
    ["stateToEquinoctial", [s, 1]],
    ["classicalToEquinoctial", [c]],
    ["equinoctialToClassical", [q]],
    ["meanLongitudeFromTrue", [n * 0.2, -n * 0.3, -0.4]],
    ["eccentricLongitudeFromMean", [n * 0.2, -n * 0.3, -0.4]],
    ["trueLongitudeFromMean", [n * 0.2, -n * 0.3, -0.4]],
    ["lambert", [[1, 0, 0], b, 2, 1, n]],
    ["lambertMulti", [[1, 0, 0], b, 10, 1, n, 1, n]],
    ["lambertMinEnergy", [[1, 0, 0], b, 1, n]],
    ["lambertParabolicTime", [[1, 0, 0], b, 1, n]],
    ["universalAnomaly", [1, 0, 1, n ? -0.5 : 0, 1]],
    ["propagate", [s, n ? -0.5 : 0, 1]],
    ["propagateJ2Secular", [c, n ? -0.5 : 0, 1, 0.001, 1]],
  ];
  for (const [member, args] of cases) {
    await test(`${member}: valid input ${String(n + 1)} matches wrapper bits`, (): void => {
      const name = member.replace(/[A-Z]/g, (letter) => `_${letter.toLowerCase()}`);
      const fn = bindings[name],
        reference = members[member];
      assert.ok(fn, name);
      assert.ok(reference, member);
      const input = args.map((arg) => (typeof arg === "number" ? arg : [flat(arg)]));
      const actual = fn(...input),
        expected = reference(...args);
      assert.deepEqual(flat(actual).map(bits), flat(expected).map(bits));
      if (typeof expected !== "number") {
        assert.deepEqual(
          (actual as number[][]).map((row) => row.length),
          Array.isArray(expected) ? [1, 1, 1] : [flat(expected).length],
        );
      }
    });
  }
}
await test("module errors map to Excel errors", (): void => {
  assert.throws(() => bindings.dot?.([[1, 2]], [[1, 2, 3]]), /#VALUE!/);
  assert.throws(() => bindings.flight_path_angle?.(-1, 0), /#NUM!/);
  assert.throws(() => bindings.mean_longitude_from_true?.(1, 0, 0), /#NUM!/);
  assert.throws(() => bindings.lambert?.([[1, 0, 0]], [[0, 1, 0]], -1, 1, 0), /#NUM!/);
  assert.throws(() => bindings.universal_anomaly?.(0, 0, 1, 0, 1), /#NUM!/);
});
await test("record ranges and Lambert selectors reject malformed inputs", (): void => {
  for (const range of [[], [[1, 2]], [[1, 2, 3, 4, 5, 6, 7]]]) {
    assert.throws(() => bindings.classical_to_state?.(range, 1), /#VALUE!/);
    assert.throws(() => bindings.propagate?.(range, 0, 1), /#VALUE!/);
  }
  for (const bad of [NaN, Infinity, -1, 0.5, 4294967296]) {
    assert.throws(
      () => bindings.lambert_multi?.([[1, 0, 0]], [[0, 1, 0]], 10, 1, 0, bad, 0),
      /#VALUE!.*revs/,
    );
  }
  for (const bad of [NaN, Infinity, -1, 0.5, 2]) {
    assert.throws(
      () => bindings.lambert?.([[1, 0, 0]], [[0, 1, 0]], 2, 1, bad),
      /#VALUE!.*direction/,
    );
    assert.throws(
      () => bindings.lambert_multi?.([[1, 0, 0]], [[0, 1, 0]], 10, 1, 0, 1, bad),
      /#VALUE!.*right_branch/,
    );
  }
});
