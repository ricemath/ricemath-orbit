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


def line_of(lines: list[str], needle: str) -> int:
    """Return the 1-based number of the first line that contains needle."""
    return next((i for i, line in enumerate(lines, 1) if needle in line), 1)


def job_span(lines: list[str], index: int) -> tuple[str, int, int]:
    """Return (job name, first line index, end index) of the job that holds lines[index]."""
    jobs_start = next((i for i, line in enumerate(lines) if line.rstrip() == "jobs:"), -1)
    starts = [
        (i, JOB.match(line).group(1))  # type: ignore[union-attr]
        for i, line in enumerate(lines)
        if i > jobs_start and JOB.match(line)
    ]
    best = ("", 0, len(lines))
    for pos, (start, name) in enumerate(starts):
        if start <= index:
            end = starts[pos + 1][0] if pos + 1 < len(starts) else len(lines)
            best = (name, start, end)
    return best


def check_trigger(name: str, text: str, lines: list[str]) -> list[str]:
    """Check the tag pattern and the manual trigger."""
    errors: list[str] = []
    if not TAG_PATTERN.search(text):
        number = line_of(lines, "tags:")
        errors.append(f"{name}:{number}: tag pattern must be npm-v* (tags: ['npm-v*'])")
    if not DISPATCH.search(text):
        errors.append(f"{name}:1: workflow_dispatch trigger is required")
    return errors


def check_tag_version(name: str, text: str) -> list[str]:
    """Check that a tag is compared with npm-v + the package version, else exit 1."""
    if TAG_CHECK.search(text) and "exit 1" in text:
        return []
    return [
        f"{name}:1: tag/version check is missing: the tag must equal npm-v + the version "
        "of wasm/js/package.json, else exit 1"
    ]


def check_pins(name: str, lines: list[str]) -> list[str]:
    """Check that every uses: line pins its action by a 40-character commit sha."""
    errors: list[str] = []
    for number, line in enumerate(lines, 1):
        uses = USES.match(line)
        if uses and not PINNED.match(uses.group(1)):
            errors.append(f"{name}:{number}: action is not pinned by a 40-character commit sha")
    return errors


def check_publish_lines(name: str, lines: list[str]) -> list[str]:
    """Check each npm publish line that has no --dry-run: tag conditions and environment."""
    errors: list[str] = []
    for number, line in enumerate(lines, 1):
        if line.lstrip().startswith("#") or "npm publish" not in line or "--dry-run" in line:
            continue
        _, start, end = job_span(lines, number - 1)
        job_lines = lines[start:end]
        conditions = " ".join(
            match.group(1) for match in map(IF_LINE.match, job_lines) if match
        )
        if not all(token in conditions for token in TAG_CONDITIONS):
            errors.append(
                f"{name}:{number}: npm publish without --dry-run can run on "
                "workflow_dispatch: it needs the tag conditions (github.event_name == "
                "'push', github.ref_type == 'tag', startsWith(github.ref_name, 'npm-v'))"
            )
        if not any(ENV_NPM.match(job_line) for job_line in job_lines):
            errors.append(f"{name}:{number}: the job of npm publish has no environment: npm")
    return errors


def check_text(name: str, text: str) -> list[str]:
    """Return the error strings for the text of one npm workflow file."""
    lines = text.splitlines()
    return (
        check_trigger(name, text, lines)
        + check_tag_version(name, text)
        + check_pins(name, lines)
        + check_publish_lines(name, lines)
    )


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

PUBLISH_IF = (
    "    if: github.event_name == 'push' && github.ref_type == 'tag' "
    "&& startsWith(github.ref_name, 'npm-v')\n"
)
PUBLISH_RUN = "        run: npm publish --provenance --access public"
CHECKOUT_PIN = "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683"
TAG_LINE = 'expected="npm-v$(node -p "require(\'./package.json\').version")"'


def expect_clean(label: str, text: str, failures: list[str]) -> None:
    """Record a failure when the text gives errors."""
    errors = check_text(label, text)
    if errors:
        failures.append(f"{label}: expected no errors, got {errors}")


def expect_error(label: str, text: str, needle: str, failures: list[str]) -> None:
    """Record a failure when no error of the text contains needle."""
    errors = check_text(label, text)
    if not any(needle in error for error in errors):
        failures.append(f"{label}: expected an error with {needle!r}, got {errors}")


def self_test() -> int:
    """Run the good sample and one bad sample per rule. Return 0 when all cases hold."""
    failures: list[str] = []
    expect_clean("good", GOOD, failures)
    no_if = GOOD.replace(PUBLISH_IF, "")
    publish_number = no_if.splitlines().index(PUBLISH_RUN) + 1
    expect_error(
        "dispatch",
        no_if,
        f"dispatch:{publish_number}: npm publish without --dry-run",
        failures,
    )
    expect_error(
        "no-env", GOOD.replace("    environment: npm\n", ""), "environment: npm", failures
    )
    expect_error(
        "tag-pattern", GOOD.replace("tags: ['npm-v*']", "tags: ['npm-*']"), "tag pattern", failures
    )
    expect_error(
        "no-tag-check",
        GOOD.replace(TAG_LINE, 'expected="npm-v1.0.0"'),
        "tag/version check",
        failures,
    )
    expect_error(
        "unpinned",
        GOOD.replace(CHECKOUT_PIN, "actions/checkout@v4"),
        "not pinned",
        failures,
    )
    if failures:
        for failure in failures:
            print(failure, file=sys.stderr)
        return 1
    print("check_npm_workflow self-test: ok")
    return 0


def main(argv: list[str]) -> int:
    """Check the workflow file given as argument, or run the self-test."""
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
