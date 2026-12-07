import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load, OrbitError, STATUS } from "../../wasm/js/orbit.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

await test("engine requires initialization", (): void => {
  assert.throws((): void => {
    engine();
  }, /engine/i);
});

const wasm = process.env.RICEMATH_ORBIT_WASM;
assert.ok(wasm, "RICEMATH_ORBIT_WASM must name the wasm module");
const orbit = await load(await readFile(wasm));
setEngine(orbit);

await test("four Excel functions preserve f64 bits at ordinary and boundary inputs", (): void => {
  const pairs = [
    [functions.true_from_eccentric, orbit.f64.trueFromEccentric.bind(orbit.f64), 0.5],
    [functions.eccentric_from_true, orbit.f64.eccentricFromTrue.bind(orbit.f64), 0.5],
    [
      functions.mean_from_eccentric,
      orbit.f64.meanFromEccentric.bind(orbit.f64),
      1 - Number.EPSILON,
    ],
    [
      functions.true_from_hyperbolic,
      orbit.f64.trueFromHyperbolic.bind(orbit.f64),
      1 + Number.EPSILON,
    ],
  ] as const;
  for (const [excel, wrapper, e] of pairs) {
    for (const anomaly of [-20, -0, 0, 1e-12, 0.7, 20]) {
      assert.ok(Object.is(excel(anomaly, e), wrapper(anomaly, e)));
    }
  }
});

await test("invalid input maps to NUM and names the input", (): void => {
  assert.throws((): number => functions.true_from_eccentric(0, 1), /#NUM!.*e/);
  assert.throws((): number => functions.true_from_hyperbolic(NaN, 2), /#NUM!.*hyperbolic_anomaly/);
});

await test("Orbit errors map by kind and other exceptions pass through", (): void => {
  for (const [status, expected] of [
    [STATUS.NO_VALUE, "#NUM!"],
    [STATUS.NO_CONVERGENCE, "#VALUE!"],
    [STATUS.NULL_POINTER, "#VALUE!"],
    [STATUS.PANIC, "#VALUE!"],
    [STATUS.UNKNOWN_ERROR, "#VALUE!"],
    [99, "#VALUE!"],
  ] as const) {
    assert.throws(
      (): never =>
        call((): never => {
          throw new OrbitError(status, "failure", "input", "reason");
        }),
      (error: unknown): boolean => error instanceof Error && error.message.includes(expected),
    );
  }
  const original = new Error("original");
  assert.throws(
    (): never =>
      call((): never => {
        throw original;
      }),
    (error: unknown): boolean => error === original,
  );
});

await test("Office error factory receives the mapped code and message", (): void => {
  setErrorFactory((code: string, message: string): Error => new TypeError(`${code}: ${message}`));
  assert.throws(
    (): number => functions.eccentric_from_true(0, -1),
    (error: unknown): boolean =>
      error instanceof TypeError &&
      error.message.startsWith("#NUM!:") &&
      error.message.includes("(e)"),
  );
  setErrorFactory((code: string, message: string): Error => new Error(`${code}: ${message}`));
});
