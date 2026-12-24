import { OrbitError, STATUS } from "../../wasm/js/orbit.js";
import { call, engine, errorCell } from "./engine.ts";
/** Rows of a _U result: value, std_dev, note; an error value marks an unavailable output. */
export type Cells = (number | string | Error)[][];
const fields: Record<string, string[]> = {
  classical: ["p", "e", "i", "raan", "argp", "nu"],
  equinoctial: ["p", "f", "g", "h", "k", "l"],
  delaunay: ["big_l", "big_g", "big_h", "l", "g", "h"],
};
interface Leaf {
  value: number | null;
  stdDev: number | null;
  warnings: readonly { kind: string; input: string }[];
  unavailable?: string;
}
const bad = (reason: string): OrbitError =>
  new OrbitError(STATUS.BAD_CALL, "bad_call", "", reason);
/** A standard deviation cell: an empty cell is 0, text is NaN (which the core refuses). */
function deviation(cell: unknown): number {
  if (typeof cell === "number") return cell;
  return cell === "" || cell === null || cell === undefined ? 0 : Number.NaN;
}
function cellsOf(range: unknown, count: number): unknown[] {
  const cells = Array.isArray(range) ? (range as unknown[]).flat() : [range];
  if (cells.length !== count) throw bad(`expected a range of ${String(count)} cells`);
  return cells;
}
function isLeaf(x: unknown): x is Leaf {
  return typeof x === "object" && x !== null && ("stdDev" in x || "unavailable" in x);
}
function collect(x: unknown, out: Leaf[]): void {
  if (Array.isArray(x)) for (const part of x) collect(part, out);
  else if (isLeaf(x)) out.push(x);
  else if (typeof x === "object" && x !== null) {
    for (const part of Object.values(x)) collect(part, out);
  }
}
/**
 * Call the measured form of a plain function. `kinds` has one letter per plain argument: n number,
 * c six-cell range of the element set `set`, r exact whole count (no standard deviation).
 */
export function measured(
  method: string,
  kinds: string,
  set: string,
  values: unknown[],
  devs: unknown[],
): Cells {
  return call(() => {
    let d = 0;
    const letters = Array.from({ length: kinds.length }, (_unused, n) => kinds.charAt(n));
    const args = letters.map((kind, n) => {
      const value = values[n];
      if (kind === "r") return value;
      if (kind === "n") return { value, stdDev: deviation(devs[d++]) };
      const names = fields[set] ?? [];
      const v = cellsOf(value, names.length),
        s = cellsOf(devs[d++], names.length);
      return Object.fromEntries(names.map((f, k) => [f, { value: v[k], stdDev: deviation(s[k]) }]));
    });
    const f64 = engine().f64 as unknown as Record<string, (...a: unknown[]) => unknown>;
    const leaves: Leaf[] = [];
    collect(f64[method]?.(...args), leaves);
    return leaves.map((leaf): (number | string | Error)[] => {
      if (leaf.unavailable !== undefined) {
        const missing = errorCell("#N/A", leaf.unavailable);
        return [missing, missing, leaf.unavailable];
      }
      const note = leaf.warnings.map((w) => `${w.kind}: ${w.input}`).join("; ");
      return [leaf.value ?? Number.NaN, leaf.stdDev ?? Number.NaN, note];
    });
  });
}
