import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
export function bits(value: number): string {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value);
  return view.getBigUint64(0).toString(16).padStart(16, "0");
}
export function numbers(field: string): number[] {
  if (field === "-") return [];
  return field.split(",").map((hex): number => {
    assert.match(hex, /^[\da-f]{16}$/i);
    const view = new DataView(new ArrayBuffer(8));
    view.setBigUint64(0, BigInt(`0x${hex}`));
    return view.getFloat64(0);
  });
}
export function results(): string[][] {
  const path = process.env.RICEMATH_ORBIT_RESULTS;
  assert.ok(path, "RICEMATH_ORBIT_RESULTS must name the native results file");
  const text = readFileSync(path, "utf8");
  const rows = text.split(/\r?\n/).filter((line) => line.startsWith("R\t"));
  assert.ok(rows.length > 0, "native results must contain R lines");
  assert.equal(text.trimEnd().split(/\r?\n/).at(-1), `END ${String(rows.length)}`);
  return rows.map((line) => line.split("\t"));
}
export function fixture(name: string): Map<string, string[]> {
  assert.match(name, /^[a-z0-9_]+$/);
  const folder = name.startsWith("values") ? "fixtures" : "data";
  // The single-precision Izzo rows replay the double-precision table: no separate f32 file exists.
  // The single-precision relative-motion rows replay tests/data/relative.tsv for the same reason.
  const file =
    name === "lambert_izzo_f32" ? "lambert_izzo" : name === "relative_f32" ? "relative" : name;
  const text = readFileSync(
    new URL(`../../../tests/${folder}/${file}.tsv`, import.meta.url),
    "utf8",
  );
  const rows = new Map<string, string[]>();
  for (const [index, line] of text.split(/\r?\n/).entries()) {
    if (line && !line.startsWith("#") && !line.startsWith("function\t")) {
      rows.set(`${name}:${String(index + 1)}`, line.split("\t"));
    }
  }
  return rows;
}
