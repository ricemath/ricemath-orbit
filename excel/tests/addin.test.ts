import assert from "node:assert/strict";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import { test } from "node:test";

function sandbox(): string {
  const root = mkdtempSync(join(tmpdir(), "orbit-addin-"));
  cpSync(new URL("../", import.meta.url), join(root, "excel"), { recursive: true });
  return root;
}
function run(root: string, ...args: string[]): ReturnType<typeof spawnSync> {
  return spawnSync(process.execPath, [join(root, "excel/tools/addin.mjs"), ...args], {
    encoding: "utf8",
  });
}
await test("metadata check detects changed parameter text and names its function", (): void => {
  const root = sandbox();
  assert.equal(run(root, "functions-json", "--check").status, 0);
  const path = join(root, "excel/src/functions.ts");
  const source = readFileSync(path, "utf8");
  writeFileSync(
    path,
    source.replace("Eccentric anomaly in radians;", "Changed anomaly in radians;"),
  );
  const result = run(root, "functions-json", "--check");
  assert.notEqual(result.status, 0);
  assert.match(String(result.stderr), /TRUE_FROM_ECCENTRIC.*line/);
});
await test("missing descriptions and parameter text identify the function", (): void => {
  for (const [before, after] of [
    ["The true anomaly of an ellipse from the eccentric anomaly, preserving turns.", ""],
    [
      "@param eccentric_anomaly Eccentric anomaly in radians; any finite angle.",
      "@param eccentric_anomaly",
    ],
  ]) {
    assert.ok(before !== undefined && after !== undefined);
    const root = sandbox(),
      path = join(root, "excel/src/functions.ts");
    writeFileSync(path, readFileSync(path, "utf8").replace(before, after));
    const result = run(root, "functions-json");
    assert.notEqual(result.status, 0);
    assert.match(String(result.stderr), /TRUE_FROM_ECCENTRIC/);
  }
});
await test("manifest rejects wrong namespace, missing resource and malformed XML", (): void => {
  for (const [before, after] of [
    ['DefaultValue="ORBIT"', 'DefaultValue="OTHER"'],
    ["functions.html", "missing.html"],
    ["</Hosts>", "</Hostz>"],
  ]) {
    assert.ok(before !== undefined && after !== undefined);
    const root = sandbox(),
      path = join(root, "excel/manifest.xml");
    assert.equal(run(root, "check-manifest").status, 0);
    writeFileSync(path, readFileSync(path, "utf8").replace(before, after));
    assert.notEqual(run(root, "check-manifest").status, 0);
  }
});
await test("registration map matches all 55 metadata ids and function names", async (): Promise<void> => {
  const globals = globalThis as unknown as {
    Office: { onReady: (fn: () => Promise<void>) => void };
  };
  globals.Office = { onReady: (): void => {} };
  const { registrations } = await import("../src/register.ts");
  const metadata: unknown = JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  );
  assert.ok(metadata && typeof metadata === "object" && "functions" in metadata);
  const rows = metadata.functions as { id: string; name: string }[];
  assert.equal(rows.length, 55);
  assert.deepEqual(Object.keys(registrations).sort(), rows.map((row) => row.id).sort());
  for (const { id, name } of rows) assert.equal(registrations[id]?.name.toUpperCase(), name);
});
