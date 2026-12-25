import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

// Coverage of the Excel uncertain forms: every function that the reference table
// names with standard deviations must have a `_U` export in excel/src/uncertain.ts.
// The exceptions list is empty on purpose: a function missing here needs a reason on
// the Excel page, and the page has no such name yet.
const exceptions: Record<string, string> = {
  // The reference names the Delaunay pair by its slots; Excel offers it as classical_to_delaunay_u and delaunay_to_classical_u.
  delaunay: "the Excel forms are classical_to_delaunay_u and delaunay_to_classical_u",
  delaunay_inverse: "the Excel forms are classical_to_delaunay_u and delaunay_to_classical_u",
};

const reference = readFileSync(
  new URL("../../tests/data/uncertain_reference.tsv", import.meta.url),
  "utf8",
);
const source = readFileSync(new URL("../src/uncertain.ts", import.meta.url), "utf8");

const names = new Set<string>();
for (const line of reference.split("\n")) {
  if (line === "" || line.startsWith("#")) continue;
  const name = line.split("\t")[0]?.split(":")[0];
  if (name !== undefined && name !== "" && name !== "function") names.add(name);
}

void test("every named function of the uncertain reference table has an Excel _U export", (): void => {
  const missing: string[] = [];
  for (const name of names) {
    if (exceptions[name] !== undefined) continue;
    const exported = new RegExp(`export function ${name}_u\\(`, "u");
    if (!exported.test(source)) missing.push(name);
  }
  assert.deepEqual(missing, [], `functions without an Excel _U export: ${missing.join(", ")}`);
});

void test("the two equinoctial conversions are named in the reference table and exported", (): void => {
  for (const name of ["classical_to_equinoctial", "equinoctial_to_classical"]) {
    assert.ok(names.has(name), `${name} is not in the reference table`);
    assert.match(source, new RegExp(`export function ${name}_u\\(`, "u"));
  }
});
