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
  assert.match(workflow, /RUSTUP_TOOLCHAIN: 1\.100\.1/);
  assert.match(workflow, /rustup toolchain install 1\.100\.1 --profile minimal --component clippy,rustfmt\n\s+rustup default 1\.100\.1/);
  assert.doesNotMatch(workflow, /dtolnay\/rust-toolchain/);
  assert.match(workflow, /node-version: '22\.22\.1'/);
  assert.match(workflow, /go-version: '1\.26\.11'\n\s+cache: false/);
  const commands = ["bash .github/workflows/gate-setup.sh",
    "node --test .github/workflows/gate-prerequisites.mjs", "nice -n 10 tools/gate.sh"];
  let previous = -1;
  for (const command of commands) {
    const at = workflow.indexOf(`- run: ${command}`);
    assert.ok(at > previous, `${command} must run in order`);
    previous = at;
  }
  const setup = readFileSync(join(root, ".github/workflows/gate-setup.sh"), "utf8");
  assert.match(setup, /cargo fetch --locked\n/);
  for (const match of gate.matchAll(/--manifest-path ([\w/.-]+)/g)) {
    assert.ok(setup.includes(`cargo fetch --locked --manifest-path ${match[1]}`));
  }
});

// Given the gate requirements, when setup runs, then every provider is provisioned.
function provision(t, setup) {
  const dir = mkdtempSync(join(tmpdir(), "orbit-setup-"));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const bin = join(dir, "bin");
  mkdirSync(bin);
  for (const command of ["sudo", "rustup", "python3", "npm", "go", "cargo"]) {
    writeFileSync(join(bin, command), `#!/bin/bash
printf '%s' '${command}'
printf ' %s' "$@"
printf '\\n'
`, { mode: 0o755 });
  }
  const result = spawnSync("/bin/bash", ["-c", setup, join(root, ".github/workflows/gate-setup.sh")], {
    cwd: root, encoding: "utf8", timeout: 30000,
    env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
  });
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, result.stderr);
  return result.stdout;
}

function checkProvision(output) {
  for (const [name, pattern] of [
    ["maturin", /python3 -m pip install [^\n]* maturin==\d+\.\d+\.\d+(?: |$)/m],
    ["ruff", /python3 -m pip install [^\n]* ruff==\d+\.\d+\.\d+(?: |$)/m],
    ["pytest", /python3 -m pip install [^\n]* pytest==\d+\.\d+\.\d+(?: |$)/m],
    ["miss_hit", /python3 -m pip install [^\n]* miss_hit==\d+\.\d+\.\d+(?: |$)/m],
    ["pyright", /python3 -m pip install [^\n]* pyright==\d+\.\d+\.\d+(?: |$)/m],
    ["python3-venv", /sudo apt-get --snapshot \d{8}T\d{6}Z install [^\n]* python3-venv(?: |$)/m],
    ["python3-dev", /sudo apt-get --snapshot \d{8}T\d{6}Z install [^\n]* python3-dev(?: |$)/m],
    ["python3-pip", /sudo apt-get --snapshot \d{8}T\d{6}Z install [^\n]* python3-pip(?: |$)/m],
  ]) {
    assert.match(output, pattern, `setup must install ${name}`);
  }
}

test("setup installs the wheel builder and Python support with pinned pip versions", (t) => {
  checkProvision(provision(t, readFileSync(join(root, ".github/workflows/gate-setup.sh"), "utf8")));
});

// Given a removed provider, when setup is checked, then the failure names it.
for (const name of ["maturin", "ruff", "pytest", "miss_hit", "python3-venv", "python3-dev", "python3-pip"]) {
  test(`setup coverage rejects removed ${name}`, (t) => {
    const setup = readFileSync(join(root, ".github/workflows/gate-setup.sh"), "utf8");
    const changed = setup.replace(new RegExp(`${name}(?:==[0-9.]+)?`, "g"), "removed-provider");
    assert.throws(() => checkProvision(provision(t, changed)), new RegExp(name));
  });
}

// These commands come from the Ubuntu runner image or the workflow toolchains.
const runnerTools = new Set([
  "bash", "sh", "awk", "basename", "cat", "cmp", "cp", "cut", "diff", "dirname",
  "env", "find", "git", "grep", "head", "mkdir", "mktemp", "nice", "rm", "sed",
  "sort", "tail", "tar", "wc", "xargs", "python3", "perl", "prove", "podchecker",
  "cargo", "rustup", "node", "go",
]);
const providers = {
  "c++": "build-essential", cc: "build-essential", "g++": "build-essential", gcc: "build-essential",
  "clang-tidy": "clang-tidy", cppcheck: "cppcheck", "x86_64-w64-mingw32-gcc": "gcc-mingw-w64-x86-64",
  mkoctfile: "octave-dev", octave: "octave", perlcritic: "libperl-critic-perl", perltidy: "perltidy",
  wine: "wine", "FFI::Platypus": "libffi-platypus-perl", "Test2::V0": "libtest2-suite-perl",
  mh_lint: "miss_hit", mh_metric: "miss_hit", mh_style: "miss_hit",
  tsc: "typescript", "golangci-lint": "golangci-lint", java: "openjdk-25-jdk-headless", dotnet: "dotnet-sdk-10.0",
  javac: "openjdk-25-jdk-headless", javadoc: "openjdk-25-jdk-headless", R: "r-base", Rscript: "r-base",
};

function checkCoverage(output, workflow) {
  checkProvision(output);
  const snapshot = output.match(/^sudo apt-get --snapshot (\d{8}T\d{6}Z) update$/m)?.[1];
  assert.ok(snapshot, "setup must pin the Ubuntu archive snapshot");
  assert.ok(output.includes(`sudo apt-get --snapshot ${snapshot} install -y `),
    "setup must install Ubuntu packages from the same snapshot");
  const commands = gate.match(/for tool in ([\s\S]*?); do/)[1].replaceAll("\\\n", " ").trim().split(/\s+/);
  for (const match of gate.matchAll(/command -v ([\w-]+)/g)) commands.push(match[1]);
  const modules = [...gate.matchAll(/perl -M([\w:]+)/g)].map((match) => match[1]);
  const packages = gate.match(/for package in ([^;]+); do/)[1].trim().split(/\s+/);
  const tokens = output.trim().split(/\s+/);
  for (const name of [...commands, ...modules, ...packages]) {
    if (runnerTools.has(name)) continue;
    const provider = providers[name] ?? name;
    assert.ok(tokens.some((token) => token === provider || token.startsWith(`${provider}==`) ||
      token.startsWith(`${provider}@`) || token.includes(`/${provider}@v`)),
    `setup must install ${name} (provider ${provider})`);
  }
  for (const token of tokens) {
    if (/^(?:@types\/node|typescript-eslint|eslint|prettier|typescript)@/.test(token)) {
      assert.match(token, /@\d+\.\d+\.\d+$/, `setup must pin ${token}`);
    }
    if (token.includes("@v")) assert.match(token, /@v\d+\.\d+\.\d+$/, `setup must pin ${token}`);
  }
  const requiredTargets = gate.match(/for target in ([^;]+); do/)[1].trim().split(/\s+/);
  for (const target of requiredTargets) assert.ok(tokens.includes(target), `setup must install ${target}`);
  for (const component of ["clippy", "rustfmt"]) {
    assert.match(workflow, new RegExp(`rustup toolchain install \\d+\\.\\d+\\.\\d+ .*--component [^\\n]*${component}`));
  }
  for (const language of ["node", "go"]) {
    assert.match(workflow, new RegExp(`${language}-version: ['"]?\\d+\\.\\d+\\.\\d+`), `${language} must have a fixed version`);
  }
  const manifests = new Set(["Cargo.toml", "capi/Cargo.toml", "wasm/Cargo.toml",
    ...[...gate.matchAll(/--manifest-path ([\w/.-]+)/g)].map((match) => match[1])]);
  for (const manifest of manifests) {
    const text = readFileSync(join(root, manifest), "utf8");
    const workspace = text.includes("workspace = true") && !text.includes("[workspace]");
    const lock = workspace ? "Cargo.lock" : join(dirname(manifest), "Cargo.lock");
    assert.ok(readFileSync(join(root, lock), "utf8").includes("[[package]]"), lock);
    const command = lock === "Cargo.lock" ? "cargo fetch --locked" :
      `cargo fetch --locked --manifest-path ${manifest}`;
    assert.ok(output.split("\n").includes(command), `setup must fetch ${lock}`);
  }
}

test("setup covers gate tools, modules, targets, components and lockfiles", (t) => {
  checkCoverage(provision(t, readFileSync(join(root, ".github/workflows/gate-setup.sh"), "utf8")),
    readFileSync(join(root, ".github/workflows/ci.yml"), "utf8"));
});

for (const [name, diagnostic] of [
  ["build-essential", /setup must install c\+\+/],
  ["libffi-platypus-perl", /setup must install FFI::Platypus/],
  ["octave-dev", /setup must install mkoctfile/],
  ["gofumpt", /setup must install gofumpt/],
  ["typescript-eslint", /setup must install typescript-eslint/],
  ["wasm32-unknown-unknown", /setup must install wasm32-unknown-unknown/],
  ["python/pyo3/Cargo.toml", /setup must fetch python\/pyo3\/Cargo.lock/],
]) {
  test(`setup coverage names missing ${name}`, (t) => {
    const setup = readFileSync(join(root, ".github/workflows/gate-setup.sh"), "utf8").replaceAll(name, "removed-provider");
    assert.throws(() => checkCoverage(provision(t, setup),
      readFileSync(join(root, ".github/workflows/ci.yml"), "utf8")), diagnostic);
  });
}

for (const [name, change] of [
  ["missing snapshot", (text) => text.replaceAll(/--snapshot \d{8}T\d{6}Z /g, "")],
  ["different install snapshot", (text) => text.replace(/(--snapshot )\d{8}T\d{6}Z( install)/,
    (_match, flag, command) => `${flag}20001231T000000Z${command}`)],
]) {
  test(`setup rejects ${name}`, (t) => {
    const output = provision(t, readFileSync(join(root, ".github/workflows/gate-setup.sh"), "utf8"));
    assert.throws(() => checkCoverage(change(output),
      readFileSync(join(root, ".github/workflows/ci.yml"), "utf8")), /snapshot|python3-venv/);
  });
}
