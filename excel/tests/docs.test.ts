import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const documentUrl = new URL("../../docs/excel.md", import.meta.url);
const exampleUrl = new URL("../examples/example.ts", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->";

function outputBlock(document: string): { output: string; line: number } {
  const start = document.indexOf(marker);
  assert.ok(start >= 0, "missing example output marker");
  const prefix = document.slice(0, start + marker.length);
  const match = /^\s*```text\n([\s\S]*?)```/u.exec(document.slice(prefix.length));
  assert.ok(match, "missing text block after example output marker");
  const output = match[1];
  assert.ok(output !== undefined);
  const offset = prefix.length + match[0].indexOf("```text\n") + "```text\n".length;
  return { output, line: document.slice(0, offset).split("\n").length };
}

function compareOutput(document: string, actual: string): void {
  const { output, line } = outputBlock(document);
  const expectedLines = output.split("\n");
  const actualLines = actual.split("\n");
  for (let index = 0; index < Math.max(expectedLines.length, actualLines.length); index++) {
    assert.equal(
      actualLines[index],
      expectedLines[index],
      `docs/excel.md line ${String(line + index)} differs from example output`,
    );
  }
}

await test("document output equals the example run over RICEMATH_ORBIT_WASM", (): void => {
  const document = readFileSync(documentUrl, "utf8");
  const wasm = process.env.RICEMATH_ORBIT_WASM;
  assert.ok(wasm, "RICEMATH_ORBIT_WASM must name the wasm module");
  const result = spawnSync(
    process.execPath,
    ["--experimental-strip-types", exampleUrl.pathname, wasm],
    { encoding: "utf8", timeout: 10_000 },
  );
  assert.equal(result.status, 0, result.stderr);
  compareOutput(document, result.stdout);
});

await test("a changed output line fails with its document line number", (): void => {
  const document = readFileSync(documentUrl, "utf8");
  const { output, line } = outputBlock(document);
  const lines = output.split("\n");
  assert.ok(lines.length >= 8, "example must include formulas and two error cells");
  const index = 2;
  lines[index] = "changed output cell";
  const changed = document.replace(output, lines.join("\n"));
  assert.throws(
    (): void => {
      compareOutput(changed, output);
    },
    new RegExp(`docs/excel\\.md line ${String(line + index)} differs`, "u"),
  );
});

await test("document embeds the exact example source", (): void => {
  const document = readFileSync(documentUrl, "utf8");
  const blocks = [...document.matchAll(/^```ts\n([\s\S]*?)^```/gmu)];
  assert.equal(blocks.length, 1, "expected one complete TypeScript example");
  assert.equal(blocks[0]?.[1], readFileSync(exampleUrl, "utf8"));
});

await test("document lists every metadata id with its parameters and Rust function", (): void => {
  const document = readFileSync(documentUrl, "utf8");
  const metadata: unknown = JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  );
  assert.ok(metadata && typeof metadata === "object" && "functions" in metadata);
  const all = metadata.functions as { id: string; parameters: { name: string }[] }[];
  const functions = all.filter(({ id }) => !id.endsWith("_U"));
  assert.equal(all.length, 126);
  assert.equal(functions.length, 84);
  for (const { id, parameters } of functions) {
    const rows = document
      .split("\n")
      .filter((row: string): boolean => row.startsWith(`| [\`ORBIT.${id}\`]`));
    assert.equal(rows.length, 1, `missing or duplicate function row: ${id}`);
    const row = rows[0];
    assert.ok(row);
    assert.ok(row.includes(`\`${id.toLowerCase()}\``), `missing Rust function: ${id}`);
    for (const { name } of parameters) {
      assert.ok(row.includes(`\`${name}\``), `${id}: missing parameter ${name}`);
    }
  }
});

await test("document covers status, errors, runtime, owner setup and checks", (): void => {
  const document = readFileSync(documentUrl, "utf8");
  for (const heading of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ]) {
    assert.ok(document.includes(`## ${heading}\n`), `missing section: ${heading}`);
  }
  assert.doesNotMatch(document, /TODO/u);
  assert.match(document, /Do these steps by hand on your computer/u);
  assert.match(document, /nothing (?:is )?published/iu);
  for (const heading of ["How it works", "Lint and tests", "Example program"]) {
    assert.ok(document.includes(`### ${heading}\n`), `missing section: ${heading}`);
  }
  assert.match(document, /XLL/u);
  assert.match(document, /double precision/u);
  assert.match(document, /office-addin-manifest validate/u);
});
