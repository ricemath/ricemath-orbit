import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/orbit.js";
import { setEngine } from "../src/engine.ts";
import * as orbit from "../src/functions.ts";

const modulePath = process.argv[2];
if (!modulePath) throw new Error("Usage: example.ts <ricemath_orbit_wasm.wasm>");
setEngine(await load(readFileSync(modulePath)));

type Cell = number | number[][];
function display(value: Cell): string {
  if (typeof value === "number") return value.toPrecision(12);
  return value.map((row: number[]): string => row.map(display).join("  ")).join("; ");
}
function print(formula: string, calculate: () => Cell): void {
  try {
    console.log(`${formula} | ${display(calculate())}`);
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!:/u.test(error.message)) throw error;
    console.log(`${formula} | ${error.message}`);
  }
}

console.log("Formula | Result (12 significant digits; spilled cells separated by spaces)");
print("=ORBIT.TRUE_FROM_MEAN(1,0.5)", (): Cell => orbit.true_from_mean(1, 0.5));
print("=ORBIT.STUMPFF_C2(0)", (): Cell => orbit.stumpff_c2(0));
print("=ORBIT.RADIUS_AT_TRUE(2,0.5,0)", (): Cell => orbit.radius_at_true(2, 0.5, 0));
print("=ORBIT.HOHMANN(1,2,1)", (): Cell => orbit.hohmann(1, 2, 1));
print("=ORBIT.J2_RATES(1,0,0,1,0.001,1)", (): Cell => orbit.j2_rates(1, 0, 0, 1, 0.001, 1));
print("=ORBIT.TRUE_FROM_MEAN(0,-1)", (): Cell => orbit.true_from_mean(0, -1));
print("=ORBIT.NORM(A1:A2)", (): Cell => orbit.norm([[3], [4]]));
print("=ORBIT.CR3BP_MASS_RATIO(1,0.5)", (): Cell => orbit.cr3bp_mass_ratio(1, 0.5));
print("=ORBIT.JACOBI_CONSTANT(A1:A6,0.01)", (): Cell =>
  orbit.jacobi_constant([[0.8], [0], [0.1], [0], [0.2], [0]], 0.01),
);
print("=ORBIT.LAGRANGE_POINTS(0.01)", (): Cell => orbit.lagrange_points(0.01));
print("=ORBIT.CR3BP_MASS_RATIO(1,2)", (): Cell => orbit.cr3bp_mass_ratio(1, 2));
