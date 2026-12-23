import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/orbit.js";
import { replaySgp4 } from "../../wasm/tests/sgp4.mjs";
import { setEngine } from "../src/engine.ts";
import { sgp4_init, sgp4_propagate, tle_checksum } from "../src/functions.ts";

setEngine(
  await load(
    readFileSync(process.env.RICEMATH_ORBIT_WASM ?? "target/wasm/ricemath_orbit_wasm.wasm"),
  ),
);
// The Excel functions are scalar and range functions: a model is a whole-number handle.
const cells = {
  tleChecksum: tle_checksum,
  sgp4Init: (a: string, b: string, g = 0): number => sgp4_init(a, b, g),
  sgp4Propagate: (handle: number, minutes: number): { r: number[]; v: number[] } => {
    const row = sgp4_propagate(handle, minutes)[0] ?? [];
    return { r: row.slice(0, 3), v: row.slice(3) };
  },
  sgp4Free: (): void => undefined,
};
await test("Given the published SGP4 vectors, when Excel initializes and propagates, then they match", (): void => {
  replaySgp4(cells);
  const one = "1 00005U 58002B   00179.78495062  .00000023  00000-0  28098-4 0  4753";
  const two = "2 00005  34.2682 348.7242 1859667 331.7664  19.3264 10.82419157413667";
  assert.equal(sgp4_init(one, two, 0), sgp4_init(one, two, 0));
  assert.throws(() => sgp4_propagate(99999, 0), /#VALUE!/u);
  assert.throws(() => sgp4_init(one, two, 2), /#NUM!/u);
});
