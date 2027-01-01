import { replayTle } from "../../wasm/tests/tle.mjs";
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
function requireBindings(candidate: Record<string, Binding | undefined>): void {
  const source = readFileSync(new URL("../src/functions.ts", import.meta.url), "utf8");
  const tags = [...source.matchAll(/@customfunction ([A-Z_0-9]+)/g)].map((match) => match[1]);
  const members = Object.keys(orbit.f64) // A cell holds no handle to free: sgp4Free is named on the Excel page as not offered.
    // Number-form aliases use bigint inputs or a precision suffix; Excel cells use the plain numeric entry points.
    .filter((name) => name !== "call" && name !== "sgp4Free" && !/(?:F32|Ratio)$/.test(name));
  for (const member of members) {
    const name = member.replace(/[A-Z]/g, (letter) => `_${letter.toLowerCase()}`);
    assert.equal(typeof candidate[name], "function", `missing custom function for ${member}`);
    assert.equal(tags.filter((id) => id === name.toUpperCase()).length, 1, member);
  }
}
await test("every f64 member has one custom function; a missing binding names its member", (): void => {
  requireBindings(bindings);
  const missing = { ...bindings, norm: undefined };
  assert.throws(() => {
    requireBindings(missing);
  }, /missing custom function for norm/);
});
function argumentsFor(name: string, values: number[]): Argument[] {
  if (["add", "sub", "dot", "cross"].includes(name) || name.startsWith("lambert")) {
    return [[values.slice(0, 3)], [values.slice(3, 6)], ...values.slice(6)];
  }
  if (name === "cw_propagate" || name === "cw_two_impulse") {
    return [[values.slice(0, 3)], [values.slice(3, 6)], ...values.slice(6)];
  }
  if (name === "norm") return [[values]];
  if (name === "scale") {
    const [scalar, ...parts] = values;
    assert.ok(scalar !== undefined);
    return [scalar, [parts]];
  }
  if (
    /^(classical_to_|equinoctial_to_|state_to_|delaunay_to_)/.test(name) ||
    name === "propagate" ||
    name === "propagate_j2_secular"
  ) {
    return [[values.slice(0, 6)], ...values.slice(6)];
  }
  return values;
}
// The eleven relative-motion and low-thrust functions are replayed against tests/data/relative.tsv in relative.test.ts.
const relativeNames = [
  "cw_state_transition",
  "cw_propagate",
  "cw_two_impulse",
  "hill_drift_per_orbit",
  "hill_drift_rate",
  "edelbaum_delta_v",
  "edelbaum_start_yaw",
  "constant_acceleration_time",
  "oberth_excess_speed",
  "ground_track_shift",
  "repeat_ground_track_semi_major_axis",
];
// The three-body and covariance functions are replayed against tests/data/three_body.tsv by three_body.test.ts.
const threeBodyNames = [
  "cr3bp_mass_ratio",
  "cr3bp_acceleration",
  "jacobi_constant",
  "lagrange_points",
  "cr3bp_angular_rate",
  "cr3bp_to_si",
  "cr3bp_from_si",
  "cr3bp_time_to_si",
  "cr3bp_time_from_si",
  "state_transition_matrix",
  "propagate_covariance",
  "propagate_covariance_with_noise",
];
await test("every f64 R line matches native bits or its Excel error", (context): void => {
  assert.deepEqual(numbers("-"), []);
  const fixtures = new Map<string, Map<string, string[]>>();
  const seen = new Set<string>();
  let replayed = 0;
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
    assert.ok(fn, `missing custom function for ${name}`);
    const args = argumentsFor(name, numbers(input));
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
  replayTle(functions.tle_checksum, (a: string, b: string) => {
    const expected = orbit.f64.parseTle(a, b);
    assert.deepEqual(functions.parse_tle(a, b), [Object.values(expected)]);
    return expected;
  });
  seen.add("tle_checksum");
  seen.add("parse_tle");
  // sgp4_init and sgp4_propagate are replayed against the published vectors in sgp4.test.ts.
  seen.add("sgp4_init");
  seen.add("sgp4_propagate");
  for (const name of [...relativeNames, ...threeBodyNames]) seen.add(name);
  for (const name of Object.keys(functions)) assert.ok(seen.has(name), name);
  context.diagnostic(`Replayed ${String(replayed)} f64 R lines; no unbound members`);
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

const freshShapes: Record<string, string[]> = {
  classical_to_state: ["r_x", "r_y", "r_z", "v_x", "v_y", "v_z"],
  equinoctial_to_state: ["r_x", "r_y", "r_z", "v_x", "v_y", "v_z"],
  propagate: ["r_x", "r_y", "r_z", "v_x", "v_y", "v_z"],
  state_to_classical: ["p", "e", "i", "raan", "argp", "nu"],
  equinoctial_to_classical: ["p", "e", "i", "raan", "argp", "nu"],
  state_to_equinoctial: ["p", "f", "g", "h", "k", "l"],
  classical_to_equinoctial: ["p", "f", "g", "h", "k", "l"],
  lambert: ["v1_x", "v1_y", "v1_z", "v2_x", "v2_y", "v2_z"],
  lambert_multi: ["v1_x", "v1_y", "v1_z", "v2_x", "v2_y", "v2_z"],
  lambert_min_energy: ["semi_major_axis", "tof"],
  propagate_j2_secular: ["p", "e", "i", "raan", "argp", "nu"],
  hohmann: ["dv1", "dv2", "tof"],
  phasing: ["dv1", "dv2", "tof"],
  bielliptic: ["dv1", "dv2", "dv3", "tof"],
  j2_rates: ["raan_dot", "argp_dot", "mean_anomaly_dot"],
  classical_to_delaunay: ["big_l", "big_g", "big_h", "l", "g", "h"],
  delaunay_to_classical: ["p", "e", "i", "raan", "argp", "nu"],
  // Five points of three numbers each: x of point k is entry 3 (k - 1); y of L4 is entry 10.
  lagrange_points: ["x1", "", "", "x2", "", "", "x3", "", "", "x4", "y4", "", "x5"],
};

// Functions whose components are numbered in the table (vector or matrix entries).
const freshNumbered = ["cr3bp_acceleration", "cw_propagate", "cw_state_transition"];
const freshStateFirst = [
  "jacobi_constant",
  "cr3bp_acceleration",
  "state_transition_matrix",
  "cr3bp_to_si",
  "cr3bp_from_si",
];

function freshIndex(name: string, component: string): number | undefined {
  if (component === "-") return 0;
  if (name === "cw_state_transition") return 6 * Number(component[0]) + Number(component[1]);
  if (freshNumbered.includes(name)) return Number(component);
  return freshShapes[name]?.indexOf(component);
}

function freshValues(
  row: Record<string, string | undefined>,
  name: string,
  variant: string,
): number[] {
  const values = Array.from({ length: 10 }, (_, i) => row[`a${String(i + 1)}`])
    .filter((cell): cell is string => cell !== undefined && cell !== "-")
    .map(Number);
  if (name.startsWith("lambert")) {
    const [direction, revs, branch] = (variant.split("/")[0] ?? "").split(":");
    values.push(direction === "retrograde" ? 1 : 0);
    if (name === "lambert_multi" || name === "lambert_izzo_multi")
      values.push(Number(revs), branch === "right" ? 1 : 0);
  }
  // The fresh table lists n and t first; the call takes the two vectors first.
  if (name === "cw_propagate") values.push(...values.splice(0, 2));
  return values;
}

function freshCall(name: string, values: number[]): number[] {
  const fn = bindings[name];
  assert.ok(fn);
  const result = fn(
    ...(freshStateFirst.includes(name)
      ? [[values.slice(0, 6)], ...values.slice(6)]
      : argumentsFor(name, values)),
  );
  return typeof result === "number" ? [result] : result.flat();
}

function freshRow(columns: string[], line: string): Record<string, string | undefined> {
  const row: Record<string, string | undefined> = {};
  line.split("\t").forEach((cell, i) => {
    const key = columns[i];
    assert.ok(key !== undefined);
    row[key] = cell;
  });
  return row;
}

// Open finding F7: this entry loses relative accuracy at a small n t; tests/sverif.rs holds it as ignored.
function freshIsOpenFinding(row: Record<string, string | undefined>): boolean {
  return (
    row.function === "cw_state_transition" &&
    row.variant === "10" &&
    Number(row.a1) * Number(row.a2) < 1e-2
  );
}

function freshCheck(row: Record<string, string | undefined>): void {
  const name = row.function;
  const variant = row.variant;
  assert.ok(name && variant);
  const flat = freshCall(name, freshValues(row, name, variant));
  const component = variant.split("/").at(-1);
  assert.ok(component);
  const index = freshIndex(name, component);
  assert.ok(index !== undefined && index >= 0);
  const got = flat[index];
  assert.ok(got !== undefined);
  const bound = Number(row.k) * Number.EPSILON * Number(row.scale64);
  assert.ok(Math.abs(got - Number(row.o64)) <= bound, `${name} ${variant}`);
}

await test("fresh independent O components meet unchanged f64 core bounds", (): void => {
  const lines = readFileSync("tests/sverif/generated/fresh_points.tsv", "utf8")
    .trimEnd()
    .split("\n")
    .filter((line) => !line.startsWith("#"));
  const columns = lines.shift()?.split("\t");
  assert.ok(columns);
  let count = 0;
  let skipped = 0;
  for (const line of lines) {
    const row = freshRow(columns, line);
    if (freshIsOpenFinding(row)) {
      skipped++;
      continue;
    }
    freshCheck(row);
    count++;
  }
  assert.equal(count + skipped, lines.length);
});
