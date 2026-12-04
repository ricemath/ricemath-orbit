import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/orbit.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, fixture, numbers, results } from "./lib/fixtures.ts";

type Argument = number | number[][];
type Binding = (...args: Argument[]) => number | number[][];
const bindings = functions as unknown as Record<string, Binding | undefined>;
const rows = results();
const wasm = process.env.RICEMATH_ORBIT_WASM;
assert.ok(wasm, "RICEMATH_ORBIT_WASM must name the wasm module");
const orbit = await load(readFileSync(wasm));
setEngine(orbit);

await test("part 2 exports every required custom function", (): void => {
  for (const name of `hyperbolic_from_true mean_from_hyperbolic j2_rates
    sun_synchronous_inclination nodal_period apsidal_period sun_synchronous_semi_major_axis
    eccentric_from_mean hyperbolic_from_mean true_from_parabolic_mean parabolic_mean_from_true
    true_from_mean time_of_flight true_at_time hohmann bielliptic plane_change
    combined_plane_change departure_delta_v phasing rendezvous_phase_angle stumpff_c2 stumpff_c3
    add sub scale`.split(/\s+/)) {
    assert.equal(typeof bindings[name], "function", name);
  }
});

await test("every bound f64 R line matches native bits or its Excel error", (context): void => {
  assert.deepEqual(numbers("-"), []);
  const fixtures = new Map<string, Map<string, string[]>>();
  const seen = new Set<string>();
  let replayed = 0;
  let unbound = 0;
  for (const row of rows) {
    const [, precision, id, label, input, output, status] = row;
    assert.ok(id && label && input && output && status && row.length === 8);
    const [file] = label.split(":");
    assert.ok(file);
    if (!file.startsWith("vector_")) {
      if (!fixtures.has(file)) fixtures.set(file, fixture(file));
      const source = fixtures.get(file)?.get(label);
      assert.ok(source, label);
      assert.equal(source[0], orbit.functionNames[Number(id)], label);
    }
    if (precision !== "f64") continue;
    const name = orbit.functionNames[Number(id)];
    assert.ok(name);
    const fn = bindings[name];
    if (!fn) {
      unbound++;
      continue;
    }
    const values = numbers(input);
    let args: Argument[] = values;
    if (name === "add" || name === "sub") {
      args = [[values.slice(0, 3)], [values.slice(3)]];
    } else if (name === "scale") {
      assert.ok(values[0] !== undefined);
      args = [values[0], [values.slice(1)]];
    }
    if (Number(status) === 0) {
      const result = fn(...args);
      const flat = typeof result === "number" ? [result] : result.flat();
      assert.deepEqual(flat.map(bits), numbers(output).map(bits), `${name} ${label}`);
    } else {
      const kind = Number(status) % 256;
      const code = kind === 1 || kind === 2 ? "#NUM!" : "#VALUE!";
      assert.throws(
        () => fn(...args),
        (error: unknown): boolean => error instanceof Error && error.message.startsWith(`${code}:`),
        `${name} ${label}`,
      );
    }
    seen.add(name);
    replayed++;
  }
  assert.ok(replayed > 0);
  for (const name of Object.keys(functions)) assert.ok(seen.has(name), name);
  context.diagnostic(
    `Replayed ${String(replayed)} bound f64 R lines; ${String(unbound)} unbound f64 R lines`,
  );
});

await test("phasing validates the u32 count before calling wasm", (): void => {
  for (const count of [NaN, Infinity, -1, 0.5, 4294967296]) {
    assert.throws(() => functions.phasing(1, 0, count, 1), /#VALUE!.*revs/);
  }
  assert.throws(() => functions.phasing(1, 0, 0, 1), /#NUM!.*revs/);
  assert.deepEqual(
    functions.phasing(1, 0, 4294967295, 1).map((row) => row.length),
    [3],
  );
});

await test("ranges flatten row by row, vectors spill as columns and records as rows", (): void => {
  const a = [[1, -0, 3]];
  const b = [[4], [5], [6]];
  assert.deepEqual(functions.add(a, b), [[5], [5], [9]]);
  assert.deepEqual(functions.sub(b, a), [[3], [5], [3]]);
  assert.deepEqual(functions.scale(-1, a), [[-1], [0], [-3]]);
  assert.deepEqual(functions.scale(1, [[1, 2], [3]]), [[1], [2], [3]]);
  for (const bad of [[], [[1, 2]], [[1, 2, 3, 4]]]) {
    assert.throws(() => functions.add(bad, b), /#VALUE!.*three numbers/);
    assert.throws(() => functions.sub(a, bad), /#VALUE!.*three numbers/);
    assert.throws(() => functions.scale(1, bad), /#VALUE!.*three numbers/);
  }
  assert.ok(Number.isNaN(functions.add([[NaN, 0, 0]], a)[0]?.[0]));
  assert.equal(functions.scale(Infinity, [[1, 1, 1]])[0]?.[0], Infinity);
  assert.deepEqual(
    functions.j2_rates(1, 0, 0, 1, 0, 1).map((row) => row.length),
    [3],
  );
  assert.deepEqual(
    functions.hohmann(1, 2, 1).map((row) => row.length),
    [3],
  );
  assert.deepEqual(
    functions.bielliptic(1, 3, 2, 1).map((row) => row.length),
    [4],
  );
});
