"""Gate check: no work-task words in the text that users read (standard library only).

Usage: python3 -I tools/check_user_text.py [--self-test]

Reads README.md, CHANGELOG.md, */README.md, docs/*.md, docs/pages/, docs/guide/,
docs/validation/, the citation fields of spec/*.yaml (source, via, read, locator, note) and
the doc comments (/// and //!) of src/. Fails, with file and line, on:
  - `plan row` or `plan rows`;
  - a task name: `ORBIT-` followed by at least three more words in capitals joined by `-`;
  - `Row ` or `task ` before a word in capitals that starts with `ORBIT-`.

It does not read cobol/, code blocks (fenced in Markdown), PROVENANCE.md, PLAN.md,
docs/planning/, docs/expansion/ or docs/sources/: names such as `RM-...-OK` are real COBOL
names there. The key `row:` of a spec file is not checked: no page shows it.

Work notes in docs/ that no page links to are listed in EXCLUDED_NOTES, each with a reason.
"""

from __future__ import annotations

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent

# Work notes in docs/ that no page links to. Each entry: file name (relative to docs/) and reason.
EXCLUDED_NOTES = {
    "uncertainty-scope.md": "design note of the scope; no page links to it and it is not published",
}

CITATION_KEYS = ("source", "via", "read", "locator", "note")

# A task name: ORBIT- then at least three more capitalised words joined by '-'.
TASK_NAME = re.compile(r"(?<![A-Za-z0-9-])ORBIT-[A-Z0-9]+(?:-[A-Z0-9]+){2,}")
# A task name written after 'Row ' or 'task '.
TASK_REF = re.compile(r"\b(?:Row|task) ORBIT-[A-Z0-9-]*")
PLAN_ROW = re.compile(r"\bplan rows?\b")
CITATION_ALTERNATIVES = "|".join(CITATION_KEYS)
CITATION = re.compile(rf"^\s*-?\s*({CITATION_ALTERNATIVES}):")


def problems_in_line(text: str) -> list[str]:
    """Return the reasons why one line of user text is not allowed."""
    found = []
    if PLAN_ROW.search(text):
        found.append("`plan row` or `plan rows`")
    if TASK_NAME.search(text):
        found.append("a task name")
    if TASK_REF.search(text):
        found.append("`Row ` or `task ` before a task name")
    return found


def report(path: pathlib.Path, number: int, text: str) -> list[str]:
    """Return one problem line per reason found in a line of text."""
    return [f"{path}:{number}: {reason}" for reason in problems_in_line(text)]


def scan_markdown(path: pathlib.Path) -> list[str]:
    """Return the problems in a Markdown file, skipping fenced code blocks."""
    out: list[str] = []
    in_code = False
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if line.lstrip().startswith("```"):
            in_code = not in_code
        elif not in_code:
            out += report(path, number, line)
    return out


def scan_spec(path: pathlib.Path) -> list[str]:
    """Return the problems in the citation fields of a spec file."""
    out: list[str] = []
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if CITATION.match(line):
            out += report(path, number, line)
    return out


def scan_src(path: pathlib.Path) -> list[str]:
    """Return the problems in the doc comments of a Rust source file."""
    out: list[str] = []
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        stripped = line.lstrip()
        if stripped.startswith(("///", "//!")):
            out += report(path, number, stripped)
    return out


def files_to_check(
    root: pathlib.Path,
) -> tuple[list[pathlib.Path], list[pathlib.Path], list[pathlib.Path]]:
    """List the Markdown, spec and Rust files that users read."""
    md: list[pathlib.Path] = [
        root / name for name in ("README.md", "CHANGELOG.md") if (root / name).is_file()
    ]
    md += sorted(root.glob("*/README.md"))
    md += sorted(p for p in root.glob("docs/*.md") if p.name not in EXCLUDED_NOTES)
    for folder in ("docs/pages", "docs/guide", "docs/validation"):
        if (root / folder).is_dir():
            md += sorted(p for p in (root / folder).rglob("*.md"))
    specs = sorted((root / "spec").glob("*.yaml"))
    rs = sorted((root / "src").rglob("*.rs"))
    return md, specs, rs


def check(root: pathlib.Path) -> list[str]:
    """Return every problem in the repository at root."""
    md, specs, rs = files_to_check(root)
    problems: list[str] = []
    for path in md:
        problems += scan_markdown(path)
    for path in specs:
        problems += scan_spec(path)
    for path in rs:
        problems += scan_src(path)
    return problems


def self_test() -> list[str]:
    """Check the rules on known strings; return the failures."""
    failures = []

    def expect(text: str, *, want: bool, label: str) -> None:
        got = bool(problems_in_line(text))
        if got != want:
            failures.append(
                f"self-test: {label}: expected {'fail' if want else 'pass'} for {text!r}"
            )

    expect("the plan row ASTRO-2 names it", want=True, label="plan row")
    expect("two plan rows", want=True, label="plan rows")
    expect("see ORBIT-PAGES-SAY-WHAT-A-USER-CAN-DO-TODAY", want=True, label="task name")
    expect("Row ORBIT-X", want=True, label="Row before task name")
    expect("task ORBIT-A-B", want=True, label="task before ORBIT- word fails")
    expect("CALL STATIC RM-ORBIT-ERROR-DETAIL", want=False, label="COBOL name passes")
    expect("RM-ORBIT-STATUS-OK and RM-ORBIT-CHECK-ANY", want=False, label="COBOL names pass")
    expect(
        "Vallado, D. A., Fundamentals (book; not on this machine)",
        want=False,
        label="plain citation passes",
    )
    return failures


def main(argv: list[str]) -> int:
    """Run the check, or the self-test when --self-test is given."""
    if "--self-test" in argv:
        failures = self_test()
        for line in failures:
            print(line, file=sys.stderr)
        if failures:
            return 1
        print("check_user_text: self-test passed")
        return 0
    failures = self_test()
    if failures:
        for line in failures:
            print(line, file=sys.stderr)
        return 1
    problems = check(ROOT)
    for line in problems:
        print(line, file=sys.stderr)
    if problems:
        print(
            f"check_user_text: {len(problems)} line(s) with work-task words",
            file=sys.stderr,
        )
        return 1
    print("check_user_text: user text is clean")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
