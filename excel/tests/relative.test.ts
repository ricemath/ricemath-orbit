import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/orbit.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

setEngine(
  await load(
    readFileSync(process.env.RICEMATH_ORBIT_WASM ?? "target/wasm/ricemath_orbit_wasm.wasm"),
  ),
);
const lines = readFileSync(new URL("../../tests/data/relative.tsv", import.meta.url), "utf8")
  .split("\n")
  .filter((line) => line !== "" && !line.startsWith("#") && !line.startsWith("function"));
const special: Record<string, number> = { nan: NaN, inf: Infinity, "-inf": -Infinity };
const parse = (text: string): number => special[text] ?? Number(text);
const three = (a: number[], at: number): number[][] => [a.slice(at, at + 3)];
const digit = (variant: string, at: number): number => variant.charCodeAt(at) - 48;
function run(name: string, variant: string, a: number[]): number {
  const at = (index: number): number => a[index] ?? NaN;
  switch (name) {
    case "cw_state_transition":
      return (
        functions.cw_state_transition(at(0), at(1))[digit(variant, 0)]?.[digit(variant, 1)] ?? NaN
      );
    case "cw_propagate":
      return (
        functions.cw_propagate(three(a, 2), three(a, 5), at(0), at(1))[0]?.[digit(variant, 0)] ??
        NaN
      );
    case "cw_two_impulse": {
      const base = variant.startsWith("dv1") ? 0 : 3;
      const out = functions.cw_two_impulse(three(a, 2), three(a, 5), at(0), at(1));
      return out[0]?.[base + digit(variant, 3)] ?? NaN;
    }
    case "hill_drift_per_orbit":
      return functions.hill_drift_per_orbit(at(0));
    case "hill_drift_rate":
      return functions.hill_drift_rate(at(0), at(1));
    case "edelbaum_delta_v":
      return functions.edelbaum_delta_v(at(0), at(1), at(2));
    case "edelbaum_start_yaw":
      return functions.edelbaum_start_yaw(at(0), at(1), at(2));
    case "constant_acceleration_time":
      return functions.constant_acceleration_time(at(0), at(1));
    case "oberth_excess_speed":
      return functions.oberth_excess_speed(at(0), at(1), at(2), at(3));
    case "ground_track_shift":
      return functions.ground_track_shift(at(0), at(1));
    case "repeat_ground_track_semi_major_axis":
      return functions.repeat_ground_track_semi_major_axis(at(0), at(1), at(2), at(3));
    default:
      throw new Error(`unknown function ${name}`);
  }
}
await test("Given tests/data/relative.tsv, when each Excel function runs, then it is within k * eps * scale or gives #NUM!", (): void => {
  const seen = new Set<string>();
  for (const line of lines) {
    const f = line.split("\t");
    assert.equal(f.length, 14, line);
    const [name, variant, error, oracle, scale, k] = [f[0], f[1], f[10], f[11], f[12], f[13]];
    assert.ok(name && variant !== undefined && error && oracle && scale && k, line);
    const args = f
      .slice(2, 10)
      .filter((x) => x !== "-")
      .map(parse);
    seen.add(name);
    if (error === "-") {
      const got = run(name, variant, args);
      assert.ok(
        Math.abs(got - Number(oracle)) <= Number(k) * Number.EPSILON * Number(scale),
        `${line}: ${String(got)}`,
      );
    } else {
      assert.throws(() => run(name, variant, args), /^Error: #NUM!/u, line);
    }
  }
  assert.equal(seen.size, 11);
});
await test("Given a bad range, when CW_PROPAGATE runs, then it gives #VALUE!", (): void => {
  assert.throws(() => functions.cw_propagate([[1, 2]], [[0, 0, 0]], 0.001, 10), /#VALUE!/u);
  assert.throws(() => functions.hill_drift_rate(-1, 1), /#NUM!/u);
});
