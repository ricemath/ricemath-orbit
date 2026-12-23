import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/orbit.js";
import type { Tle } from "../../wasm/js/orbit.js";
import { replayTle } from "../../wasm/tests/tle.mjs";
import { setEngine } from "../src/engine.ts";
import { parse_tle, tle_checksum } from "../src/functions.ts";

const orbit = await load(
  readFileSync(process.env.RICEMATH_ORBIT_WASM ?? "target/wasm/ricemath_orbit_wasm.wasm"),
);
setEngine(orbit);
await test("Given generated TLE rows, when Excel parses them, then fields and errors match", (): void => {
  replayTle(tle_checksum, (a: string, b: string): Tle => {
    const row = parse_tle(a, b)[0];
    assert.ok(row);
    const keys = [
      "satnum",
      "classification",
      "designator",
      "epoch_year",
      "epoch_day",
      "ndot",
      "nddot",
      "bstar",
      "ephemeris_type",
      "element_number",
      "inclination",
      "raan",
      "eccentricity",
      "arg_perigee",
      "mean_anomaly",
      "mean_motion",
      "rev_number",
    ];
    return Object.fromEntries(keys.map((key, i) => [key, row[i]])) as Tle;
  });
  assert.throws(() => parse_tle("1", "2"), /#NUM!.*line1/u);
  assert.equal(tle_checksum("1 -5-"), 8);
});
