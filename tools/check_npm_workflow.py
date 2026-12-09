"""Check the npm publish workflow (standard library only, no network).

Rules for .github/workflows/npm.yml:
  1. The trigger is a push of tags npm-v* and a workflow_dispatch.
  2. npm publish without --dry-run runs only on a push of a tag npm-v* (its job and step
     carry the conditions github.event_name == 'push', github.ref_type == 'tag' and
     startsWith(github.ref_name, 'npm-v')), and its job has environment: npm.
  3. A tag is checked against the version of wasm/js/package.json (npm-v + version).
  4. Every uses: line pins the action by a full 40-character commit sha.

Usage:
  python3 -I tools/check_npm_workflow.py FILE   check one workflow file
  python3 -I tools/check_npm_workflow.py --self-test
"""

import pathlib
import re
import sys

JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")
PINNED = re.compile(r"^[^@\s]+@[0-9a-f]{40}$")
TAG_PATTERN = re.compile(r"^    tags:\s*\[\s*'npm-v\*'\s*\]\s*$", re.MULTILINE)
DISPATCH = re.compile(r"^  workflow_dispatch:\s*$", re.MULTILINE)
TAG_CHECK = re.compile(
    r"npm-v\$\(node -p [\"']require\([\"']\./package\.json[\"']\)\.version[\"']\)"
)
ENV_NPM = re.compile(r"^    environment:\s*npm\s*$")
IF_LINE = re.compile(r"^\s*if:\s*(.*)$")
TAG_CONDITIONS = (
    "github.event_name == 'push'",
    "github.ref_type == 'tag'",
    "startsWith(github.ref_name, 'npm-v')",
)


def line_of(lines, needle):
    """Return the 1-based number of the first line that contains needle."""
    return next((i for i, line in enumerate(lines, 1) if needle in line), 1)


def job_span(lines, index):
    """Return (job name, first line index, end index) of the job that holds lines[index]."""
    jobs_start = next((i for i, line in enumerate(lines) if line.rstrip() == "jobs:"), -1)
    starts = [
        (i, JOB.match(line).group(1))
        for i, line in enumerate(lines)
        if i > jobs_start and JOB.match(line)
    ]
    best = ("", 0, len(lines))
    for pos, (start, name) in enumerate(starts):
        if start <= index:
            end = starts[pos + 1][0] if pos + 1 < len(starts) else len(lines)
            best = (name, start, end)
    return best


def check_text(name, text):
    """Return the error strings for the text of one npm workflow file."""
    lines = text.splitlines()
    errors = []

    def err(number, message):
        errors.append(f"{name}:{number}: {message}")

    if not TAG_PATTERN.search(text):
        err(line_of(lines, "tags:"), "tag pattern must be npm-v* (tags: ['npm-v*'])")
    if not DISPATCH.search(text):
        err(1, "workflow_dispatch trigger is required")
    if not TAG_CHECK.search(text) or "exit 1" not in text:
        err(
            1,
            "tag/version check is missing: the tag must equal npm-v + the version "
            "of wasm/js/package.json, else exit 1",
        )

    for number, line in enumerate(lines, 1):
        uses = USES.match(line)
        if uses and not PINNED.match(uses.group(1)):
            err(number, "action is not pinned by a 40-character commit sha")

    for number, line in enumerate(lines, 1):
        if line.lstrip().startswith("#") or "npm publish" not in line or "--dry-run" in line:
            continue
        _, start, end = job_span(lines, number - 1)
        job_lines = lines[start:end]
        conditions = " ".join(
            match.group(1) for match in map(IF_LINE.match, job_lines) if match
        )
        if not all(token in conditions for token in TAG_CONDITIONS):
            err(
                number,
                "npm publish without --dry-run can run on workflow_dispatch: it needs "
                "the tag conditions (github.event_name == 'push', github.ref_type == 'tag', "
                "startsWith(github.ref_name, 'npm-v'))",
            )
        if not any(ENV_NPM.match(line) for line in job_lines):
            err(number, "the job of npm publish has no environment: npm")
    return errors


GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Check the tag against the package version
        if: github.ref_type == 'tag'
        working-directory: wasm/js
        env:
          TAG: ${{ github.ref_name }}
        run: |
          expected="npm-v$(node -p "require('./package.json').version")"
          if [ "$TAG" != "$expected" ]; then
            echo "::error::tag $TAG does not match $expected"
            exit 1
          fi
      - name: Dry run
        if: github.event_name == 'workflow_dispatch'
        working-directory: wasm/js
        run: npm publish --dry-run --access public
  publish:
    if: github.event_name == 'push' && github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    needs: build
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - name: Publish
        working-directory: wasm/js
        run: npm publish --provenance --access public
"""


def self_test():
    """Run the good sample and one bad sample per rule. Return 0 when all cases hold."""
    failures = []

    def expect_clean(label, text):
        errors = check_text(label, text)
        if errors:
            failures.append(f"{label}: expected no errors, got {errors}")

    def expect_error(label, text, needle):
        errors = check_text(label, text)
        if not any(needle in error for error in errors):
            failures.append(f"{label}: expected an error with {needle!r}, got {errors}")

    expect_clean("good", GOOD)
    publish_if = (
        "    if: github.event_name == 'push' && github.ref_type == 'tag' "
        "&& startsWith(github.ref_name, 'npm-v')\n"
    )
    no_if = GOOD.replace(publish_if, "")
    publish_number = no_if.splitlines().index("        run: npm publish --provenance --access public") + 1
    expect_error("dispatch", no_if, f"dispatch:{publish_number}: npm publish without --dry-run")
    expect_error("no-env", GOOD.replace("    environment: npm\n", ""), "environment: npm")
    expect_error("tag-pattern", GOOD.replace("tags: ['npm-v*']", "tags: ['npm-*']"), "tag pattern")
    expect_error(
        "no-tag-check",
        GOOD.replace(
            'expected="npm-v$(node -p "require(\'./package.json\').version")"',
            'expected="npm-v1.0.0"',
        ),
        "tag/version check",
    )
    expect_error(
        "unpinned",
        GOOD.replace("actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683", "actions/checkout@v4"),
        "not pinned",
    )
    if failures:
        for failure in failures:
            print(failure, file=sys.stderr)
        return 1
    print("check_npm_workflow self-test: ok")
    return 0


def main(argv):
    if argv[1:] == ["--self-test"]:
        return self_test()
    if len(argv) != 2:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    path = pathlib.Path(argv[1])
    errors = check_text(str(path), path.read_text(encoding="utf-8"))
    for error in errors:
        print(error, file=sys.stderr)
    if errors:
        return 1
    print(f"{path}: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
