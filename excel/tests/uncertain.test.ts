import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/orbit.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import * as uncertain from "../src/uncertain.ts";

const wasm =
  process.env.RICEMATH_ORBIT_WASM ??
  new URL("../../target/wasm/ricemath_orbit_wasm.wasm", import.meta.url).pathname;
assert.ok(wasm);
setEngine(await load(readFileSync(wasm)));

type Arg = number | number[][];
type Cells = (number | string | Error)[][];
type Udf = (...args: Arg[]) => Cells;
const udfs = uncertain as unknown as Record<string, Udf>;
const plain = functions as unknown as Record<string, (...args: Arg[]) => unknown>;
const udf = (name: string): Udf => {
  const f = udfs[name];
  assert.ok(f, name);
  return f;
};

// The reference name, the function, the leading range argument (six cells) and the output rows.
const named: Record<string, [string, boolean, string[]]> = {
  delaunay: ["classical_to_delaunay_u", true, ["big_l", "big_g", "big_h", "l"]],
  delaunay_inverse: ["delaunay_to_classical_u", true, ["p", "e", "i", "raan", "argp", "nu"]],
  classical_to_equinoctial: ["classical_to_equinoctial_u", true, ["p", "f", "g", "h", "k", "l"]],
  equinoctial_to_classical: [
    "equinoctial_to_classical_u",
    true,
    ["p", "e", "i", "raan", "argp", "nu"],
  ],
  j2_rates: ["j2_rates_u", false, ["raan_dot", "argp_dot", "mean_anomaly_dot"]],
  hohmann: ["hohmann_u", false, ["dv1", "dv2", "tof"]],
  bielliptic: ["bielliptic_u", false, ["dv1", "dv2", "dv3", "tof"]],
  phasing: ["phasing_u", false, ["dv", "dv2", "tof"]],
};
function close(a: number, b: number, relative: number, absolute: number, what: string): void {
  assert.ok(
    Math.abs(a - b) <= Math.max(relative * Math.abs(b), absolute),
    `${what}: ${String(a)} vs ${String(b)}`,
  );
}
const SD = 1e-6;
await test("each row of the reference table agrees in value and std_dev", (): void => {
  const table = new URL("../../tests/data/uncertain_reference.tsv", import.meta.url);
  const text = readFileSync(table, "utf8");
  let rows = 0;
  const lines = text.split("\n");
  for (const line of lines) {
    if (line === "" || line.startsWith("#")) continue;
    const columns = line.split("\t");
    const [label = "", slotText = "", inputs = ""] = columns;
    const [valueText = "", derivativeText = ""] = columns.slice(3);
    const [base = "", output] = label.split(":");
    const [fn, ranged, outputs] = named[base] ?? [`${base}_u`, false, [""]];
    const slot = Number(slotText);
    const v = inputs.split(",").map(Number);
    const s = v.map((_, k) => (k === slot ? SD : 0));
    let args: Arg[], devs: Arg[];
    if (ranged) {
      args = [[v.slice(0, 6)], ...v.slice(6)];
      devs = [[s.slice(0, 6)], ...s.slice(6)];
    } else if (base === "phasing") {
      args = [v[0] ?? 0, v[1] ?? 0, 2, v[2] ?? 0];
      devs = [s[0] ?? 0, s[1] ?? 0, s[2] ?? 0];
    } else {
      args = v;
      devs = s;
    }
    const cells = udf(fn)(...args, ...devs);
    const row = cells[Math.max(0, outputs.indexOf(output ?? ""))];
    assert.ok(row, label);
    assert.equal(typeof row[0], "number", `${label}: value`);
    close(Number(row[0]), Number(valueText), 1e-9, 1e-12, `${label} value`);
    const expected = Math.abs(Number(derivativeText)) * SD;
    close(Number(row[1]), expected, 1e-6, 1e-13, `${label} slot ${slotText}`);
    rows += 1;
  }
  assert.ok(rows >= 200, `rows replayed: ${String(rows)}`);
});
await test("the value of a _U result has the bits of the plain result", (): void => {
  const p = plain.hohmann?.(7000, 42000, 398600) as number[][];
  const u = udf("hohmann_u")(7000, 42000, 398600, 1, 0, 2);
  assert.equal(u.length, 3);
  [0, 1, 2].forEach((k) => {
    assert.ok(Object.is(u[k]?.[0], p[0]?.[k]));
  });
});
await test("an empty standard deviation counts as 0 and gives std_dev 0", (): void => {
  const cells = udf("true_from_mean_u")(1, 0.5, "" as unknown as number, 0);
  const first = cells[0];
  assert.ok(first);
  assert.equal(first[1], 0);
  assert.equal(first[2], "");
});
await test("a bad standard deviation names std_dev", (): void => {
  for (const bad of [-1, Infinity, NaN]) {
    assert.throws(() => udf("true_from_mean_u")(1, 0.5, bad, 0), /std_dev/);
  }
});
await test("near the limit the result is complete and the note names the input", (): void => {
  const cells = udf("true_from_mean_u")(1, 0.99, 0, 0.01);
  assert.equal(typeof cells[0]?.[0], "number");
  assert.match(String(cells[0]?.[2]), /near_limit: e/);
});
await test("a function with several outputs gives one row per output", (): void => {
  const elements = [[7000, 0.1, 0.5, 0.3, 0.2, 0.4]];
  const cells = udf("classical_to_state_u")(elements, 398600, [[1, 0, 0, 0, 0, 0]], 0);
  assert.equal(cells.length, 6);
  assert.ok(cells.every((r) => r.length === 3));
});
await test("a nominal value outside the range is an error as in the plain call", (): void => {
  assert.throws(() => udf("true_from_mean_u")(1, -1, 0, 0));
  assert.throws(() => plain.true_from_mean?.(1, -1));
});
