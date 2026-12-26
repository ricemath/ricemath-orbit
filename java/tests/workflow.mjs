import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const workflow = readFileSync(".github/workflows/maven.yml", "utf8");
const cRelease = readFileSync(".github/workflows/c-release.yml", "utf8");

function check(text) {
  assert.match(text, /^on:\n  push:\n    tags: \['v\*'\]\n  workflow_dispatch:/m);
  for (const line of text.split("\n").filter(line => /^\s*(?:-\s*)?uses:/.test(line))) {
    assert.match(line, /uses: [\w-]+\/[\w-]+@[a-f0-9]{40} # /);
    assert.doesNotMatch(line, /uses: ricemath\/|\/\.github\/workflows\//);
  }
  const publish = text.slice(text.indexOf("\n  publish:\n"));
  assert.match(publish, /needs: \[assemble, replay\]/);
  assert.match(publish, /if: github.event_name == 'push' && github.ref_type == 'tag' && startsWith\(github.ref_name, 'v'\)/);
  assert.match(publish, /environment: maven-central/);
  assert.match(publish, /Missing Maven Central publishing secret/);
  for (const secret of ["MAVEN_CENTRAL_USERNAME", "MAVEN_CENTRAL_PASSWORD", "MAVEN_GPG_PRIVATE_KEY", "MAVEN_GPG_PASSPHRASE"]) {
    assert.ok(publish.includes(`secrets.${secret}`), secret);
  }
  assert.match(publish, /repo\.maven\.apache\.org\/maven2\/com\/ricemath\/ricemath-orbit/);
  assert.match(publish, /if error.code != 404:\n\s+raise/);
  assert.match(publish, /os\.environ\['TAG'\] != 'v' \+ version/);
  const signing = publish.slice(publish.indexOf("      - name: Sign and publish"));
  assert.match(signing, /if: steps.version.outputs.exists == 'false'/);
  assert.match(signing, /run: bash java\/publish.sh/);
  // Every publishing command is confined to the tag-gated job.
  assert.doesNotMatch(text.slice(0, text.indexOf("\n  publish:\n")), /publish\.sh|central\.py publish|mvn[^\n]*deploy/);
  // Maven ships the baseline natives only: skip level archives and Windows ARM64 (no Java native yet).
  const pairs = source => [...source.matchAll(/- target: (\S+)\n\s+os: (\S+)(?:\n\s+shared: \S+\n\s+static: \S+\n\s+level: (\S+))?/g)]
    .filter(m => (m[3] === undefined || m[3] === "baseline") && m[1] !== "aarch64-pc-windows-msvc")
    .map(m => `${m[1]} ${m[2]}`);
  assert.deepEqual(pairs(text), pairs(cRelease));
  for (const [, runner] of cRelease.matchAll(/\n\s+os: (?!windows-11-arm)(\S+)/g)) {
    assert.ok(text.includes(`os: [ubuntu-24.04, ubuntu-24.04-arm, macos-15-intel, macos-15, windows-2025]`) && text.includes(runner));
  }
  assert.match(text, /needs: assemble[\s\S]*name: java-maven[\s\S]*bash java\/package.sh --replay/);
}

// Given the workflow, when checked offline, then tag, pins, native matrix and replay policies hold.
test("Maven workflow builds and replays every C platform and publishes only a version tag", () => check(workflow));

for (const [name, from, to] of [
  ["manual publish", "github.event_name == 'push'", "github.event_name == 'workflow_dispatch'"],
  ["branch publish", "github.ref_type == 'tag'", "github.ref_type == 'branch'"],
  ["unpinned action", "@3d3c42e5aac5ba805825da76410c181273ba90b1", "@v7"],
  ["foreign workflow", "actions/checkout@", "ricemath/project/.github/workflows/release.yml@"],
  ["wrong environment", "environment: maven-central", "environment: other"],
  ["missing idempotency guard", "if: steps.version.outputs.exists == 'false'", "if: always()"],
  ["missing replay dependency", "needs: [assemble, replay]", "needs: assemble"],
  ["runner drift", "os: macos-15-intel", "os: macos-15"],
]) {
  test(`Maven workflow rejects ${name}`, () => {
    // Replace every occurrence so the last publish step is covered too.
    assert.throws(() => check(workflow.replaceAll(from, to)));
  });
}

// Given synthetic HTTP replies, when Central upload runs, then it waits for publication and rejects failures.
for (const outcome of ["published", "failed", "timeout", "http-error"]) {
  test(`Central upload handles ${outcome} without network access`, async () => {
    const { spawnSync } = await import("node:child_process");
    const result = spawnSync("python3", ["-I", "-c", `
import base64
import io
import json
import os
import pathlib
import runpy
import tempfile
import urllib.error
import urllib.request

module = runpy.run_path('java/central.py')
os.environ['CENTRAL_USERNAME'] = 'synthetic-user'
os.environ['CENTRAL_PASSWORD'] = 'synthetic-password'
requests = []
module['time'].sleep = lambda seconds: None
outcome = ${JSON.stringify(outcome)}
def fake(request, timeout):
    requests.append(request)
    assert request.method == 'POST'
    assert request.headers['Authorization'] == 'Bearer ' + base64.b64encode(b'synthetic-user:synthetic-password').decode()
    if len(requests) == 1:
        assert request.full_url.endswith('/upload?publishingType=AUTOMATIC')
        assert b'name="bundle"' in request.data and b'archive-bytes' in request.data
        assert 'multipart/form-data; boundary=' in request.headers['Content-type']
        if outcome == 'http-error':
            raise urllib.error.HTTPError(request.full_url, 503, 'unavailable', {}, None)
        return io.BytesIO(b'deployment-id')
    assert request.full_url.endswith('/status?id=deployment-id')
    state = {'published': 'PUBLISHED', 'failed': 'FAILED', 'timeout': 'VALIDATING'}[outcome]
    if outcome == 'published' and len(requests) == 2:
        state = 'VALIDATING'
    return io.BytesIO(json.dumps({'deploymentState': state, 'errors': {'bundle': 'invalid'}}).encode())
urllib.request.urlopen = fake
with tempfile.TemporaryDirectory() as folder:
    bundle = pathlib.Path(folder) / 'bundle.zip'
    bundle.write_bytes(b'archive-bytes')
    try:
        module['publish'](bundle)
    except SystemExit as error:
        assert outcome in ('failed', 'timeout'), str(error)
        assert ('rejected' if outcome == 'failed' else '15 minutes') in str(error)
    except urllib.error.HTTPError as error:
        assert outcome == 'http-error' and error.code == 503
    else:
        assert outcome == 'published'
assert len(requests) == {'published': 3, 'failed': 2, 'timeout': 91, 'http-error': 1}[outcome]
`], { encoding: "utf8", timeout: 30000 });
    assert.equal(result.error, undefined);
    assert.equal(result.status, 0, result.stdout + result.stderr);
    assert.doesNotMatch(result.stdout + result.stderr, /synthetic-password/);
  });
}

for (const [name, status, tag, expected] of [
  ["already published", 200, "v0.1.2", "true"],
  ["not published", 404, "v0.1.2", "false"],
  ["service unavailable", 503, "v0.1.2", null],
  ["wrong tag", 200, "v9.9.9", null],
]) {
  test(`Central version check handles ${name} without network access`, async () => {
    const { spawnSync } = await import("node:child_process");
    const step = workflow.split("      - name: Check the tag and skip")[1].split("      - name: Require publishing secrets")[0];
    const code = step.split("python3 - <<'PY'\n")[1].split("          PY")[0]
      .split("\n").map(line => line.slice(10)).join("\n");
    const result = spawnSync("python3", ["-I", "-c", `
import io
import os
import pathlib
import tempfile
import urllib.error
import urllib.request
os.environ['TAG'] = ${JSON.stringify(tag)}
class Reply(io.BytesIO):
    status = 200
def fake(url, timeout):
    assert url == 'https://repo.maven.apache.org/maven2/com/ricemath/ricemath-orbit/0.1.2/ricemath-orbit-0.1.2.pom'
    if ${status} != 200:
        raise urllib.error.HTTPError(url, ${status}, 'synthetic', {}, None)
    return Reply(b'pom')
urllib.request.urlopen = fake
with tempfile.TemporaryDirectory() as folder:
    output_path = pathlib.Path(folder) / 'output'
    os.environ['GITHUB_OUTPUT'] = str(output_path)
    exec(${JSON.stringify(code)})
    print(output_path.read_text())
`], { encoding: "utf8", timeout: 30000 });
    assert.equal(result.error, undefined);
    if (expected === null) {
      assert.notEqual(result.status, 0);
    } else {
      assert.equal(result.status, 0, result.stdout + result.stderr);
      assert.ok(result.stdout.includes(`exists=${expected}`));
    }
  });
}
