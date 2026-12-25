import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/orbit.js";
import { setEngine } from "../src/engine.ts";
import * as fn from "../src/functions.ts";

const wasm = process.env.RICEMATH_ORBIT_WASM;
assert.ok(wasm, "RICEMATH_ORBIT_WASM must name the wasm module");
setEngine(await load(readFileSync(wasm)));
const eps = 2 ** -52;
const table = readFileSync(new URL("../../tests/data/three_body.tsv", import.meta.url), "utf8");

function sample(): number[][] {
  const diagonal = [1e-6, 2e-6, 1.5e-6, 1e-12, 3e-12, 2e-12];
  const coupling = new Map([
    ["0,3", 3e-10],
    ["3,0", 3e-10],
    ["1,4", -5e-10],
    ["4,1", -5e-10],
  ]);
  return diagonal.map((_, i) =>
    diagonal.map((d, j) => (i === j ? d : (coupling.get(`${String(i)},${String(j)}`) ?? 0))),
  );
}
function at(rows: number[][], i: number, j: number): number {
  const value = rows[i]?.[j];
  assert.ok(value !== undefined);
  return value;
}

function evaluate(
  name: string,
  variant: string,
  a: number[],
  oracle: number,
  scale: number,
  i: number,
  j: number,
): { got: number; bound: number } {
  const state = [a.slice(0, 6)];
  let got: number;
  let bound = Math.max(Math.abs(oracle), 1);
  switch (name) {
    case "lagrange_points":
      got = at(fn.lagrange_points(arg(0)), j - 1, 0);
      break;
    case "jacobi_constant":
      if (variant.startsWith("L")) {
        const point = fn.lagrange_points(arg(0))[Number(variant.slice(1)) - 1] ?? [];
        got = fn.jacobi_constant([[...point, 0, 0, 0]], arg(0));
      } else got = fn.jacobi_constant(state, arg(6));
      break;
    case "cr3bp_acceleration":
      got = at(fn.cr3bp_acceleration(state, arg(6)), 0, i);
      break;
    case "state_transition_matrix":
      got = at(fn.state_transition_matrix(state, arg(6), arg(7)), i, j);
      bound = scale;
      break;
    case "cr3bp_mass_ratio":
      got = fn.cr3bp_mass_ratio(arg(0), arg(1));
      bound = Math.abs(oracle);
      break;
    case "cr3bp_angular_rate":
      got = fn.cr3bp_angular_rate(arg(0), arg(1));
      bound = Math.abs(oracle);
      break;
    case "cr3bp_to_si":
      got = at(fn.cr3bp_to_si(state, arg(6), arg(7)), 0, i);
      bound = Math.abs(oracle);
      break;
    case "cr3bp_from_si":
      got = at(fn.cr3bp_from_si(state, arg(6), arg(7)), 0, i);
      bound = Math.abs(oracle);
      break;
    case "cr3bp_time_to_si":
      got = fn.cr3bp_time_to_si(arg(0), arg(1));
      bound = Math.abs(oracle);
      break;
    case "cr3bp_time_from_si":
      got = fn.cr3bp_time_from_si(arg(0), arg(1));
      bound = Math.abs(oracle);
      break;
    case "propagate_covariance":
      got = at(fn.propagate_covariance(state, sample(), arg(6), arg(7)), i, j);
      bound = scale;
      break;
    case "propagate_covariance_with_noise":
      got = at(fn.propagate_covariance_with_noise(state, sample(), sample(), arg(6), arg(7)), i, j);
      bound = scale;
      break;
    default:
      assert.fail(`unknown function ${name}`);
  }
  return { got, bound };
}

await test("Given the three-body reference file, every Excel row agrees within 64 eps of its scale", (): void => {
  let count = 0;
  for (const line of table
    .split("\n")
    .filter((l) => l && !l.startsWith("#"))
    .slice(1)) {
    const f = line.split("\t");
    const name = f[0] ?? "";
    const variant = f[1] ?? "";
    const a = f
      .slice(2, 10)
      .map(Number)
      .map((x) => (Number.isNaN(x) ? 0 : x));
    const oracle = Number(f[10]);
    const scale = Number(f[11]);
    const i = variant.charCodeAt(0) - 48;
    const j = variant.charCodeAt(1) - 48;
    const arg = (k: number): number => a[k] ?? 0;
    const { got, bound } = evaluate(name, variant, a, oracle, scale, i, j);
    const ratio = Math.abs(got - oracle) / (eps * bound);
    assert.ok(ratio <= 64, `${name} ${variant}: got ${String(got)}, oracle ${String(oracle)}`);
    count += 1;
  }
  assert.ok(count > 500, `rows ${String(count)}`);
});

await test("Given an invalid input, each three-body area gives the Excel error", (): void => {
  assert.throws(() => fn.lagrange_points(0.6), /^#NUM!: invalid_input \(m\)/);
  assert.throws(() => fn.cr3bp_mass_ratio(1, 2), /^#NUM!: invalid_input \(m2\)/);
  assert.throws(() => fn.state_transition_matrix([[0, 0, 0, 0, 1, 0]], 1, 1), /^#NUM!/);
  assert.throws(() => fn.propagate_covariance([[1, 0, 0, 0, 1, 0]], [[1]], 1, 1), /^#VALUE!/);
});
