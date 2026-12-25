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
CITATION = re.compile(r"^\s*-?\s*(%s):" % "|".join(CITATION_KEYS))


def problems_in_line(text: str) -> list[str]:
    found = []
    if PLAN_ROW.search(text):
        found.append("`plan row` or `plan rows`")
    if TASK_NAME.search(text):
        found.append("a task name")
    if TASK_REF.search(text):
        found.append("`Row ` or `task ` before a task name")
    return found


def scan_markdown(path: pathlib.Path) -> list[str]:
    out = []
    in_code = False
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if line.lstrip().startswith("```"):
            in_code = not in_code
            continue
        if in_code:
            continue
        for reason in problems_in_line(line):
            out.append(f"{path}:{number}: {reason}")
    return out


def scan_spec(path: pathlib.Path) -> list[str]:
    out = []
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if not CITATION.match(line):
            continue
        for reason in problems_in_line(line):
            out.append(f"{path}:{number}: {reason}")
    return out


def scan_src(path: pathlib.Path) -> list[str]:
    out = []
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        stripped = line.lstrip()
        if not (stripped.startswith("///") or stripped.startswith("//!")):
            continue
        for reason in problems_in_line(stripped):
            out.append(f"{path}:{number}: {reason}")
    return out


def files_to_check(root: pathlib.Path) -> tuple[list[pathlib.Path], list[pathlib.Path], list[pathlib.Path]]:
    md: list[pathlib.Path] = []
    for name in ("README.md", "CHANGELOG.md"):
        if (root / name).is_file():
            md.append(root / name)
    md += sorted(root.glob("*/README.md"))
    md += sorted(p for p in root.glob("docs/*.md") if p.name not in EXCLUDED_NOTES)
    for folder in ("docs/pages", "docs/guide", "docs/validation"):
        if (root / folder).is_dir():
            md += sorted(p for p in (root / folder).rglob("*.md"))
    specs = sorted((root / "spec").glob("*.yaml"))
    rs = sorted((root / "src").rglob("*.rs"))
    return md, specs, rs


def check(root: pathlib.Path) -> list[str]:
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
    failures = []

    def expect(text: str, want: bool, label: str) -> None:
        got = bool(problems_in_line(text))
        if got != want:
            failures.append(f"self-test: {label}: expected {'fail' if want else 'pass'} for {text!r}")

    expect("the plan row ASTRO-2 names it", True, "plan row")
    expect("two plan rows", True, "plan rows")
    expect("see ORBIT-PAGES-SAY-WHAT-A-USER-CAN-DO-TODAY", True, "task name")
    expect("Row ORBIT-X", True, "Row before task name")
    expect("task ORBIT-A-B", True, "task before ORBIT- word fails")
    expect("CALL STATIC RM-ORBIT-ERROR-DETAIL", False, "COBOL name passes")
    expect("RM-ORBIT-STATUS-OK and RM-ORBIT-CHECK-ANY", False, "COBOL names pass")
    expect("Vallado, D. A., Fundamentals (book; not on this machine)", False, "plain citation passes")
    return failures


def main(argv: list[str]) -> int:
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
        print(f"check_user_text: {len(problems)} line(s) with work-task words", file=sys.stderr)
        return 1
    print("check_user_text: user text is clean")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
