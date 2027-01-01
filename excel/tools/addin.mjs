import {
  readFileSync,
  writeFileSync,
  readdirSync,
  mkdirSync,
  copyFileSync,
  existsSync,
} from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";
const root = fileURLToPath(new URL("../../", import.meta.url));
const read = (path) => readFileSync(resolve(root, path), "utf8");
const fail = (message) => {
  throw new Error(message);
};
const shape = (type) => {
  if (type === "string") return { type: "string", dimensionality: "scalar" };
  if (type === "Cells") return { type: "any", dimensionality: "matrix" };
  if (type === "TleRange") return { type: "any", dimensionality: "matrix" };
  if (!["number", "number[][]", "Range"].includes(type)) fail(`Unsupported type ${type}`);
  return { type: "number", dimensionality: type === "number" ? "scalar" : "matrix" };
};
function metadata() {
  const functions = [];
  for (const file of readdirSync(resolve(root, "excel/src"))
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const source = read(`excel/src/${file}`);
    for (const match of source.matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\(([^)]*)\):\s*([\w[\]]+)/g,
    )) {
      const [, comment, name, signature, resultType] = match;
      if (!comment.includes("@customfunction")) continue;
      const doc = comment.replace(/^\s*\* ?/gm, "").trim();
      const id = /@customfunction\s+(\w+)/.exec(doc)?.[1];
      const description = doc.split("@")[0].trim().replace(/\s+/g, " ");
      if (!id || !description) fail(`${id ?? name}: missing description or id`);
      const docs = new Map(
        [...doc.matchAll(/@param\s+(\w+)\s*([^@]*)/g)].map((m) => [
          m[1],
          m[2].trim().replace(/\s+/g, " "),
        ]),
      );
      const parameters = signature
        .split(",")
        .map((p) => p.trim())
        .filter(Boolean)
        .map((p) => {
          const [parameter, type] = p.split(":").map((s) => s.trim());
          const text = docs.get(parameter);
          if (!text) fail(`${id}: missing @param text for ${parameter}`);
          return { name: parameter, description: text, ...shape(type) };
        });
      if (docs.size !== parameters.length) fail(`${id}: unmatched @param`);
      if (functions.some((f) => f.id === id)) fail(`${id}: duplicate id`);
      functions.push({ id, name: id, description, parameters, result: shape(resultType) });
    }
  }
  if (!functions.length) fail("No custom functions found");
  return { functions };
}
function functionsJson(check) {
  const data = metadata(),
    expected = `${JSON.stringify(data, null, 2)}\n`;
  const path = "excel/generated/functions.json";
  if (check) {
    const actual = read(path).split("\n"),
      lines = expected.split("\n");
    const index = Array.from({ length: Math.max(actual.length, lines.length) }, (_, i) => i).find(
      (i) => actual[i] !== lines[i],
    );
    if (index !== undefined) {
      const prefix = lines.slice(0, index + 1).join("\n");
      const id = [...prefix.matchAll(/"id": "([^"]+)"/g)].at(-1)?.[1] ?? "metadata";
      fail(`${id}: functions.json differs at line ${index + 1}`);
    }
  } else {
    mkdirSync(resolve(root, "excel/generated"), { recursive: true });
    writeFileSync(resolve(root, path), expected);
  }
}
// Parse the manifest's XML subset without DTDs or external entities.
function xml(source) {
  const stack = [],
    nodes = [];
  let roots = 0;
  const tokens = source.match(/<!--[\s\S]*?-->|<\?[\s\S]*?\?>|<[^>]*>|[^<]+/g) ?? [];
  if (tokens.join("") !== source) fail("Malformed XML");
  for (const token of tokens) {
    if (token.startsWith("<!--") || token.startsWith("<?xml ")) continue;
    if (token.startsWith("</")) {
      if (token !== `</${stack.pop()}>`) fail("Mismatched XML element");
    } else if (token.startsWith("<")) {
      const tag = /^<([\w:]+)((?:\s+[\w:]+="[^"<>]*")*)\s*(\/?)>$/.exec(token);
      if (!tag) fail("Malformed XML tag");
      if (!stack.length && ++roots !== 1) fail("Multiple XML roots");
      const attrs = [...tag[2].matchAll(/([\w:]+)="([^"]*)"/g)];
      if (new Set(attrs.map((a) => a[1])).size !== attrs.length) fail("Duplicate XML attribute");
      nodes.push({ name: tag[1], attrs: Object.fromEntries(attrs.map((a) => [a[1], a[2]])) });
      if (!tag[3]) stack.push(tag[1]);
    } else if (!stack.length && token.trim()) fail("Text outside XML root");
    if (/&(?!(?:amp|lt|gt|quot|apos|#\d+|#x[\da-fA-F]+);)/.test(token)) fail("Invalid XML entity");
  }
  if (stack.length || roots !== 1) fail("Unclosed XML element");
  return nodes;
}
const assets = {
  "excel/src/functions.html": "excel/src/functions.html",
  "excel/src/register.js": "excel/src/register.ts",
  "excel/generated/functions.json": "excel/generated/functions.json",
};
function checkManifest() {
  const source = read("excel/manifest.xml"),
    nodes = xml(source);
  if (!/<Id>[\da-fA-F]{8}(?:-[\da-fA-F]{4}){3}-[\da-fA-F]{12}<\/Id>/.test(source))
    fail("Invalid manifest GUID Id");
  if (!source.includes(`<Version>${JSON.parse(read("excel/package.json")).version}.0</Version>`))
    fail("Manifest version mismatch");
  const strings = nodes.filter((n) => n.name === "bt:String");
  const namespace = nodes.find((n) => n.name === "Namespace")?.attrs.resid;
  if (!strings.some((n) => n.attrs.id === namespace && n.attrs.DefaultValue === "ORBIT"))
    fail("Manifest namespace must be ORBIT");
  const urls = nodes
    .filter((n) => ["bt:Url", "SourceLocation"].includes(n.name) && n.attrs.DefaultValue)
    .map((n) => n.attrs.DefaultValue);
  for (const value of urls) {
    const url = new URL(value),
      path = url.pathname.slice(1);
    if (
      url.origin !== "https://localhost:3000" ||
      url.search ||
      url.hash ||
      !assets[path] ||
      !existsSync(resolve(root, assets[path]))
    )
      fail(`Missing manifest resource: ${value}`);
  }
  for (const node of nodes.filter((n) => n.attrs.resid)) {
    if (!nodes.some((n) => n.attrs.id === node.attrs.resid))
      fail(`Missing resource id: ${node.attrs.resid}`);
  }
  if (!urls.length) fail("Manifest has no resource URLs");
}
function build(output) {
  if (!output) fail("build requires an output directory");
  checkManifest();
  functionsJson(true);
  const out = resolve(output);
  const compiled = spawnSync(
    "tsc",
    ["-p", resolve(root, "excel/tsconfig.json"), "--rootDir", root, "--outDir", out],
    { stdio: "inherit" },
  );
  if (compiled.error || compiled.status !== 0) fail("TypeScript build failed");
  const copy = (source, destination = source) => {
    const target = resolve(out, destination);
    mkdirSync(dirname(target), { recursive: true });
    copyFileSync(resolve(root, source), target);
  };
  for (const path of [
    "wasm/js/orbit.js",
    "wasm/js/number-forms.js",
    "wasm/js/package.json",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "excel/manifest.xml",
  ])
    copy(path);
  const module = "target/wasm/ricemath_orbit_wasm.wasm";
  if (existsSync(resolve(root, module))) copy(module, "excel/src/ricemath_orbit_wasm.wasm");
  else console.log("SKIPPED: wasm module is not built");
}
try {
  const [command, argument] = process.argv.slice(2);
  if (command === "functions-json" && (!argument || argument === "--check"))
    functionsJson(argument === "--check");
  else if (command === "check-manifest" && !argument) checkManifest();
  else if (command === "build") build(argument);
  else fail("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
