import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import test from "node:test";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const gate = readFileSync(join(root, "tools/gate.sh"), "utf8");
const tools = [
  "c++", "cargo", "cc", "clang-tidy", "cppcheck", "dotnet", "g++", "gcc", "go",
  "gofumpt", "goimports", "golangci-lint", "java", "javac", "javadoc", "mh_lint", "mh_metric", "mh_style",
  "mkoctfile", "node", "octave", "perl", "perlcritic", "perltidy", "prove",
  "python3", "pyright", "ruff", "rustup", "staticcheck", "tsc", "wine",
  "x86_64-w64-mingw32-gcc", "eslint", "prettier", "R", "Rscript",
];
const targets = ["thumbv7em-none-eabihf", "wasm32-unknown-unknown", "x86_64-pc-windows-gnu"];

function sandbox(t, { missing, missingTarget, rustupFails, module, component } = {}) {
  const dir = mkdtempSync(join(tmpdir(), "orbit-gate-"));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const bin = join(dir, "bin");
  mkdirSync(bin);
  mkdirSync(join(dir, "tools"));
  copyFileSync(join(root, "tools/gate.sh"), join(dir, "tools/gate.sh"));
  symlinkSync("/usr/bin/dirname", join(bin, "dirname"));
  for (const tool of tools) {
    if (tool === missing) continue;
    let body = "exit 0\n";
    if (tool === "cargo") body = `
if [[ "$2" == --version && ( "$1" == fmt || "$1" == clippy ) ]]; then
  [[ "$1" != "${component ?? ""}" ]]; exit $?
fi
printf 'unexpected cargo invocation\\n' >&2
exit 73
`;
    if (tool === "rustup") body = rustupFails ? "exit 9\n" :
      `printf '%s\\n' ${targets.filter((target) => target !== missingTarget).join(" ")}\n`;
    if (tool === "perl" && module?.startsWith("Perl")) body =
      `[[ "$1" != "-M${module.slice(5)}" ]]\n`;
    if (tool === "python3" && module === "Python pytest") body = "exit 1\n";
    writeFileSync(join(bin, tool), `#!/bin/bash\n${body}`, { mode: 0o755 });
  }
  const jsTools = join(dir, "js-tools");
  for (const name of ["@types/node", "typescript-eslint"]) {
    if (name !== module) mkdirSync(join(jsTools, "node_modules", name), { recursive: true });
  }
  const env = { HOME: dir, PATH: bin, RICEMATH_JS_TOOLS: jsTools };
  return { dir, env };
}

function failsBeforeBuild(t, options, message) {
  const { dir, env } = sandbox(t, options);
  const result = spawnSync("/bin/bash", [join(dir, "tools/gate.sh")], {
    env, encoding: "utf8", timeout: 30000,
  });
  assert.equal(result.error, undefined);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

for (const tool of tools) {
  test(`missing tool ${tool} fails before cargo`, (t) => {
    failsBeforeBuild(t, { missing: tool }, `required tool ${tool} is not installed`);
  });
}
for (const target of targets) {
  test(`missing Rust target ${target} fails before cargo`, (t) => {
    failsBeforeBuild(t, { missingTarget: target },
      `required Rust target ${target} is not installed (rustup target add ${target})`);
  });
}
test("rustup failure is reported before cargo", (t) => {
  failsBeforeBuild(t, { rustupFails: true }, "cannot list installed Rust targets");
});
for (const module of ["Perl FFI::Platypus", "Perl Test2::V0", "Python pytest"]) {
  test(`missing ${module} fails before builds`, (t) => {
    failsBeforeBuild(t, { module }, `required ${module.split(" ")[0]} module ${module.split(" ")[1]} is missing`);
  });
}
for (const component of ["fmt", "clippy"]) {
  test(`missing cargo ${component} component fails before builds`, (t) => {
    failsBeforeBuild(t, { component }, `required Rust component ${component === "fmt" ? "rustfmt" : "clippy"} is not installed`);
  });
}
for (const module of ["@types/node", "typescript-eslint"]) {
  test(`missing Office.js package ${module} fails before builds`, (t) => {
    failsBeforeBuild(t, { module }, `required JavaScript package ${module} is not installed`);
  });
}

test("all prerequisites reach the first build check", (t) => {
  const { dir, env } = sandbox(t);
  const result = spawnSync("/bin/bash", [join(dir, "tools/gate.sh")], { env, encoding: "utf8", timeout: 30000 });
  assert.equal(result.status, 73, result.stdout + result.stderr);
  assert.match(result.stderr, /unexpected cargo invocation/);
});

for (const fallback of [false, true]) {
  test(`XLL cargo commands use ${fallback ? "fallback" : "active"} Windows toolchain`, () => {
    const start = gate.indexOf('XLL_CARGO_PLUS=""');
    const end = gate.indexOf("\nfor tool in", start);
    assert.ok(start >= 0 && end > start);
    const commands = gate.split("\n").filter((line) =>
      line.includes("cargo ") && line.includes('--target "$XLL_TARGET"'));
    assert.equal(commands.length, 2);
    const result = spawnSync("/bin/bash", ["-c", `
set -euo pipefail
fail() { printf '%s\\n' "$*" >&2; exit 1; }
rustup() {
  case "$*" in
    "target list --installed") printf '%s\\n' ${fallback ? "x86_64-unknown-linux-gnu" : "x86_64-pc-windows-gnu"} ;;
    "toolchain list") printf '%s\\n' 'candidate (default)' ;;
    "+candidate target list --installed") printf '%s\\n' x86_64-pc-windows-gnu ;;
    *) return 9 ;;
  esac
}
${gate.slice(start, end)}
require_target x86_64-pc-windows-gnu
cargo() {
  [[ "$1" == "${fallback ? "+candidate" : "build"}" || "$1" == "${fallback ? "+candidate" : "rustc"}" ]] || return 71
  printf 'cargo-command-checked\\n'
}
XLL_TARGET=x86_64-pc-windows-gnu
J='-j 2'
${commands.join("\n")}
printf '%s\\n' "$NATIVE"
`], { encoding: "utf8", timeout: 30000 });
    assert.equal(result.error, undefined);
    assert.equal(result.status, 0, result.stdout + result.stderr);
    assert.equal(result.stdout.match(/cargo-command-checked/g)?.length, 2);
  });
}

for (const [name, line, status] of [
  ["no workflows", null, 0],
  ["unpinned action", "      - uses: actions/checkout@v4", 1],
  ["full hash and tag", `      - uses: actions/checkout@${"a".repeat(40)} # v4`, 0],
  ["missing tag", `      - uses: actions/checkout@${"a".repeat(40)}`, 1],
  ["short hash", `      - uses: actions/checkout@${"a".repeat(39)} # v4`, 1],
  ["action subpath", `      uses: owner/repo/path@${"A".repeat(40)} # v1`, 0],
]) {
  test(`workflow pin check: ${name}`, (t) => {
    const { dir } = sandbox(t);
    if (line !== null) {
      mkdirSync(join(dir, ".github/workflows"), { recursive: true });
      writeFileSync(join(dir, ".github/workflows/ci.yml"), `${line}\n`);
    }
    const start = gate.indexOf('step "workflow actions are pinned by full commit hash"');
    assert.ok(start >= 0, "workflow pin gate step exists");
    const end = gate.indexOf('\nstep "', start + 1);
    assert.ok(end > start);
    const result = spawnSync("/bin/bash", ["-c", `
set -euo pipefail
step() { :; }
fail() { printf 'gate: ERROR: %s\\n' "$*" >&2; exit 1; }
${gate.slice(start, end)}
`], { cwd: dir, encoding: "utf8", timeout: 30000 });
    assert.equal(result.status, status, result.stdout + result.stderr);
    if (status === 1) assert.match(result.stderr, /gate: ERROR:.*uses:/);
  });
}

test("remaining skips guard repository files only", () => {
  const skips = gate.split("\n").filter((line) => line.includes("SKIPPED:"));
  assert.ok(skips.length > 0);
  for (const line of skips) {
    assert.match(line, /SKIPPED: (no C files|no JavaScript files|excel\/(tools\/addin\.mjs|manifest\.xml) is not present)/);
  }
  assert.doesNotMatch(gate, /\bhave(?:_go)?\b|\bxll_ready\b/);
});

test("XLL link commands produce binaries without external compiler runtime DLLs", (t) => {
  const { dir } = sandbox(t);
  const commands = gate.split("\n").filter((line) => line.startsWith("$XLL_CC "));
  assert.equal(commands.length, 2);
  for (const path of ["excel-xll/src", "excel-xll/tests", "target/xll"]) {
    mkdirSync(join(dir, path), { recursive: true });
  }
  // Wide division forces a compiler-runtime call in both link modes.
  const source = `
__extension__ typedef __int128 Wide;
Wide divide(Wide a, Wide b);
Wide divide(Wide a, Wide b) { return a / b; }
int main(int argc, char **argv) { (void)argv; return divide(argc, 3) != 0; }
`;
  for (const path of ["excel-xll/src/xll.c", "excel-xll/tests/harness.c"]) {
    writeFileSync(join(dir, path), source);
  }
  writeFileSync(join(dir, "library.c"), "int placeholder(void); int placeholder(void) { return 0; }\n");
  const flags = gate.split("\n").find((line) => line.startsWith("XLL_FLAGS="));
  const result = spawnSync("/bin/bash", ["-c", `
set -euo pipefail
XLL_CC=x86_64-w64-mingw32-gcc
${flags}
$XLL_CC -c library.c -o library.o
XLL_LIB=library.o
NATIVE=
${commands.join("\n")}
`], { cwd: dir, encoding: "utf8", timeout: 30000 });
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  for (const path of ["target/xll/ricemath_orbit.xll", "target/xll/harness.exe"]) {
    const binary = readFileSync(join(dir, path)).toString("latin1");
    assert.equal(/lib(?:gcc_s[^\0]*|winpthread[^\0]*)\.dll/i.test(binary), false,
      `${path} must load without external compiler runtime DLLs`);
  }
});

function releaseCheck(t, citation, zenodo) {
  const dir = mkdtempSync(join(tmpdir(), "orbit-release-"));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  writeFileSync(join(dir, "CITATION.cff"), citation);
  writeFileSync(join(dir, ".zenodo.json"), zenodo);
  const start = gate.indexOf('step "release files: CITATION.cff and .zenodo.json"');
  assert.ok(start >= 0, "release metadata gate step exists");
  const end = gate.indexOf('\nstep "', start + 1);
  assert.ok(end > start);
  return spawnSync("/bin/bash", ["-c", `
set -euo pipefail
step() { :; }
${gate.slice(start, end)}
`], { cwd: dir, encoding: "utf8", timeout: 30000 });
}

test("release files: real metadata passes with blank owner fields", (t) => {
  const result = releaseCheck(t, readFileSync(join(root, "CITATION.cff"), "utf8"),
    readFileSync(join(root, ".zenodo.json"), "utf8"));
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

for (const [name, changeCitation, changeZenodo] of [
  ["citation doi", (s) => `${s}\ndoi: "10.1234/example"\n`, (z) => z],
  ["citation orcid", (s) => s.replace('given-names: "Kevin J."',
    'given-names: "Kevin J."\n    orcid: "filled"'), (z) => z],
  ["citation date-released", (s) => `${s}\ndate-released: "2026-12-04"\n`, (z) => z],
  ["citation version", (s) => s.replace("cff-version: 1.2.0", "cff-version: 1.1.0"), (z) => z],
  ["citation license", (s) => s.replace("MIT OR Apache-2.0", "MIT"), (z) => z],
  ["zenodo doi", (s) => s, (z) => ({ ...z, doi: "10.1234/example" })],
  ["zenodo publication_date", (s) => s, (z) => ({ ...z, publication_date: "2026-12-04" })],
  ["zenodo creator orcid", (s) => s, (z) => ({ ...z, creators: [...z.creators, { name: "Rice, Kevin J.", orcid: "filled" }] })],
  ["zenodo license", (s) => s, (z) => ({ ...z, license: "MIT" })],
  ["title mismatch", (s) => s, (z) => ({ ...z, title: "other" })],
]) {
  test(`release files reject ${name}`, (t) => {
    const citation = readFileSync(join(root, "CITATION.cff"), "utf8");
    const zenodo = JSON.parse(readFileSync(join(root, ".zenodo.json"), "utf8"));
    const result = releaseCheck(t, changeCitation(citation), JSON.stringify(changeZenodo(zenodo)));
    assert.equal(result.error, undefined);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /release files:/);
  });
}

test("release files accept explicit empty citation owner fields", (t) => {
  const citation = readFileSync(join(root, "CITATION.cff"), "utf8");
  const result = releaseCheck(t, `${citation}\norcid: ""\ndoi: ""\ndate-released: ""\n`,
    readFileSync(join(root, ".zenodo.json"), "utf8"));
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

test("release files reject malformed Zenodo JSON", (t) => {
  const result = releaseCheck(t, readFileSync(join(root, "CITATION.cff"), "utf8"), "{");
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /release files:/);
});

function packageCheck(t, stub) {
  const dir = mkdtempSync(join(tmpdir(), "orbit-package-"));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const bin = join(dir, "bin");
  mkdirSync(bin);
  writeFileSync(join(bin, "cargo"), `#!/bin/sh\n${stub}\n`, { mode: 0o755 });
  const start = gate.indexOf('step "crates.io package: file list and size"');
  assert.ok(start >= 0, "crates.io package gate step exists");
  const end = gate.indexOf('\nstep "', start + 1);
  assert.ok(end > start);
  return spawnSync("/bin/bash", ["-c", `
set -euo pipefail
step() { :; }
${gate.slice(start, end)}
`], { cwd: dir, encoding: "utf8", timeout: 10000, env: { ...process.env, PATH: `${bin}:${process.env.PATH}` } });
}

let repositoryList;
function packageList() {
  if (repositoryList === undefined) {
    const result = spawnSync("cargo", ["package", "--list", "--allow-dirty", "--offline"],
      { cwd: root, encoding: "utf8", timeout: 300000 });
    assert.equal(result.status, 0, result.stderr);
    repositoryList = result.stdout.split("\n").filter((line) => line !== "");
  }
  return repositoryList;
}

function listStub(lines) {
  return `cat <<'LIST'\n${lines.join("\n")}\nLIST`;
}

test("crates.io package: the list of this repository passes", (t) => {
  const result = packageCheck(t, listStub(packageList()));
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
});

test("crates.io package: an extra path fails and is named", (t) => {
  const result = packageCheck(t, listStub([...packageList(), "tools/gate.sh"]));
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /crates\.io package: .*tools\/gate\.sh/);
});

test("crates.io package: a list without LICENSE-MIT fails", (t) => {
  const result = packageCheck(t, listStub(packageList().filter((line) => line !== "LICENSE-MIT")));
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /crates\.io package: .*LICENSE-MIT/);
});

test("crates.io package: a failing cargo fails", (t) => {
  const result = packageCheck(t, "exit 1");
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /crates\.io package: cargo package --list failed/);
});

function checkReleaseWorkflow(workflow) {
  assert.match(workflow, /^name: release$/m);
  assert.match(workflow, /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:$/m);
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.doesNotMatch(workflow, /secrets\./);
  assert.equal(workflow.match(/CARGO_REGISTRY_TOKEN/g)?.length, 1);
  assert.match(workflow, /^          CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}$/m);
  const check = workflow.slice(workflow.indexOf("\n  check:\n"), workflow.indexOf("\n  publish-crate:\n"));
  const publish = workflow.slice(workflow.indexOf("\n  publish-crate:\n") + 1);
  assert.ok(check.length > 0 && publish.length > 0);
  assert.doesNotMatch(check, /id-token|environment:/);
  assert.doesNotMatch(check, /tools\/gate\.sh/);
  assert.match(publish, /^    needs: check$/m);
  assert.match(publish, /^    if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
  assert.match(publish, /^    environment: crates-io$/m);
  assert.match(publish, /^    permissions:\n      contents: read\n      id-token: write$/m);
  for (const line of workflow.split("\n").filter((text) => /^\s*(-\s*)?uses:/.test(text))) {
    assert.match(line, /uses: [\w.-]+\/[\w.-]+@[0-9a-f]{40} # \S+$/, line);
  }
  assert.match(workflow, /^  LIB_CRATE_INDEX_PATH: ri\/ce\/ricemath-orbit$/m);
  assert.match(publish, /id: exists/);
  assert.match(publish, /curl -sf "https:\/\/index\.crates\.io\/\$\{LIB_CRATE_INDEX_PATH\}"/);
  assert.match(publish, /found=true/);
  assert.match(publish, /found=false/);
  assert.match(publish, /^      - run: cargo publish --locked\n        if: steps\.exists\.outputs\.found == 'false'\n        env:\n          CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}$/m);
}

// Given the release workflow, when checked, then it publishes by trusted publishing from a version tag only.
test("release workflow publishes with trusted publishing from a version tag only", () => {
  checkReleaseWorkflow(readFileSync(join(root, ".github/workflows/release.yml"), "utf8"));
});

// Given a changed release workflow, when the same check runs, then it rejects each change.
const releaseMutations = [
  ["a stored secret token", (w) => w.replace("${{ steps.auth.outputs.token }}", "${{ secrets.CARGO_REGISTRY_TOKEN }}")],
  ["id-token in the check job", (w) => w.replace("      id-token: write\n", "")
    .replace("  check:\n    runs-on: ubuntu-24.04\n", "  check:\n    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n")],
  ["no crates-io environment", (w) => w.replace("    environment: crates-io\n", "")],
  ["the full gate in the check job", (w) => w.replace("      - run: cargo package --locked\n",
    "      - run: nice -n 10 tools/gate.sh\n      - run: cargo package --locked\n")],
];
for (const [name, mutate] of releaseMutations) {
  test(`release workflow rejects ${name}`, () => {
    const workflow = readFileSync(join(root, ".github/workflows/release.yml"), "utf8");
    const changed = mutate(workflow);
    assert.notEqual(changed, workflow);
    assert.throws(() => checkReleaseWorkflow(changed));
  });
}


test("release workflow runs provisioning, prerequisite tests and the gate in order", () => {
  const workflow = readFileSync(join(root, ".github/workflows/ci.yml"), "utf8");
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:$/m);
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.match(workflow, /^  gate:\n    runs-on: ubuntu-24\.04$/m);
  assert.match(workflow, /^    container:\n      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[a-f0-9]{64}$/m);
  assert.match(workflow, /actions\/checkout@[a-f0-9]{40} # v[\w.]+\n\s+with:\n\s+fetch-depth: 0/);
  assert.match(workflow, /git config --global --add safe\.directory "\$GITHUB_WORKSPACE"/);
  assert.doesNotMatch(workflow, /rustup toolchain install|setup-node|setup-go/);
  const commands = ["bash .github/workflows/gate-setup.sh",
    "node --test .github/workflows/gate-prerequisites.mjs", "nice -n 10 tools/gate.sh"];
  let previous = -1;
  for (const command of commands) {
    const at = workflow.indexOf(`- run: ${command}`);
    assert.ok(at > previous, `${command} must run in order`);
    previous = at;
  }
  const setup = readFileSync(join(root, ".github/workflows/gate-setup.sh"), "utf8");
  assert.match(setup, /git ls-files '\*Cargo\.lock'/);
  assert.match(setup, /cargo fetch --locked --manifest-path "\$folder\/Cargo\.toml"/);
});

test("setup fetches every tracked Cargo.lock", (t) => {
  const dir = mkdtempSync(join(tmpdir(), "orbit-setup-"));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const bin = join(dir, "bin");
  mkdirSync(bin);
  const output = join(dir, "cargo-calls");
  writeFileSync(join(bin, "cargo"), `#!/bin/bash\nprintf '%s\\n' "$*" >> '${output}'\n`, { mode: 0o755 });
  const result = spawnSync("/bin/bash", [join(root, ".github/workflows/gate-setup.sh")], {
    cwd: root, encoding: "utf8", timeout: 30000,
    env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
  });
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, result.stderr);
  const locks = spawnSync("git", ["ls-files", "*Cargo.lock"], { cwd: root, encoding: "utf8" });
  assert.equal(locks.status, 0, locks.stderr);
  const expected = locks.stdout.trim().split("\n").map((lock) =>
    `fetch --locked --manifest-path ${dirname(lock)}/Cargo.toml`);
  assert.deepEqual(readFileSync(output, "utf8").trim().split("\n"), expected);
});

test("minimum Rust check probes the requested toolchain", () => {
  assert.match(gate, /if rustup run "\$msrv_toolchain" rustc --version >\/dev\/null 2>&1; then/);
});
