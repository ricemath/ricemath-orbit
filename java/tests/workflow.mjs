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
  const pairs = source => [...source.matchAll(/- target: (\S+)\n\s+os: (\S+)/g)].map(m => `${m[1]} ${m[2]}`);
  assert.deepEqual(pairs(text), pairs(cRelease));
  for (const [, runner] of cRelease.matchAll(/\n\s+os: (\S+)/g)) {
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
