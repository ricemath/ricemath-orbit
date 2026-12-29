"""Make notebooks/first_steps.ipynb from notebooks/first_steps.md (standard library only).

Usage: python3 -I tools/gen_notebook.py [--check | --self-test]

The text file holds ordinary paragraphs and ```python blocks. Text between two code blocks is one
text cell; each code block is one code cell. The generator runs the code cells one after the other
in one namespace, and stores the printed text and the value of the last expression. A line that
starts with `%` is stored but not run. The same input gives the same bytes.

The package folder python/ is put on the import path; set RICEMATH_ORBIT_LIB to the C library
that the gate builds, as for the Python tests of the gate.
With --check the file is not written: the exit code is 1 when it differs from the new text.
"""

from __future__ import annotations

import ast
import contextlib
import hashlib
import io
import json
import pathlib
import re
import sys
import types

ROOT = pathlib.Path(__file__).resolve().parent.parent
SOURCE = ROOT / "notebooks" / "first_steps.md"
TARGET = ROOT / "notebooks" / "first_steps.ipynb"
FENCE = re.compile(r"^```python\n(.*?)^```\n", re.DOTALL | re.MULTILINE)


def parse(text: str) -> list[tuple[str, str]]:
    """Split the text into ("markdown", text) and ("code", text) parts, in order."""
    parts: list[tuple[str, str]] = []
    position = 0
    for match in FENCE.finditer(text):
        prose = text[position : match.start()].strip("\n")
        if prose:
            parts.append(("markdown", prose))
        parts.append(("code", match.group(1).rstrip("\n")))
        position = match.end()
    tail = text[position:].strip("\n")
    if tail:
        parts.append(("markdown", tail))
    return parts


def lines_of(text: str) -> list[str]:
    """Return the notebook form of a text: lines that keep their newline, except the last."""
    return text.splitlines(keepends=True)


def run_cell(source: str, namespace: dict[str, object]) -> tuple[str, str | None]:
    """Run one code cell; return the printed text and the repr of the last expression."""
    code = "\n".join(line for line in source.splitlines() if not line.startswith("%"))
    tree = ast.parse(code)
    last = None
    if tree.body and isinstance(tree.body[-1], ast.Expr):
        final = tree.body.pop()
        assert isinstance(final, ast.Expr)
        last = ast.Expression(final.value)
    buffer = io.StringIO()
    value = None
    with contextlib.redirect_stdout(buffer):
        # A module code object run as a function body: no exec or eval call is needed.
        types.FunctionType(compile(tree, "<cell>", "exec"), namespace)()
        if last is not None:
            expression = compile(ast.fix_missing_locations(last), "<cell>", "eval")
            value = types.FunctionType(expression, namespace)()
    return buffer.getvalue(), None if value is None else repr(value)


def run_all(sources: list[str]) -> list[tuple[str, str | None]]:
    """Run the code cells in one namespace; return one result per cell."""
    package_folder = str(ROOT / "python")
    if package_folder not in sys.path:
        sys.path.insert(0, package_folder)
    namespace: dict[str, object] = {"__name__": "__main__"}
    return [run_cell(source, namespace) for source in sources]


def build() -> str:
    """Return the text of the notebook."""
    parts = parse(SOURCE.read_text(encoding="utf-8"))
    results = iter(run_all([text for kind, text in parts if kind == "code"]))
    cells = []
    count = 0
    for index, (kind, text) in enumerate(parts, start=1):
        cell_id = "cell-" + hashlib.sha256(f"{index}:{text}".encode()).hexdigest()[:8]
        if kind == "markdown":
            cells.append(
                {"cell_type": "markdown", "id": cell_id, "metadata": {}, "source": lines_of(text)}
            )
            continue
        count += 1
        printed, value = next(results)
        outputs: list[dict[str, object]] = []
        if printed:
            outputs.append({"name": "stdout", "output_type": "stream", "text": lines_of(printed)})
        if value is not None:
            outputs.append(
                {
                    "data": {"text/plain": lines_of(value)},
                    "execution_count": count,
                    "metadata": {},
                    "output_type": "execute_result",
                }
            )
        cells.append(
            {
                "cell_type": "code",
                "execution_count": count,
                "id": cell_id,
                "metadata": {},
                "outputs": outputs,
                "source": lines_of(text),
            }
        )
    notebook = {
        "cells": cells,
        "metadata": {
            "kernelspec": {"display_name": "Python 3", "language": "python", "name": "python3"},
            "language_info": {"name": "python"},
        },
        "nbformat": 4,
        "nbformat_minor": 5,
    }
    return json.dumps(notebook, indent=1, sort_keys=True, ensure_ascii=False) + "\n"


def self_test() -> None:
    """Check the parser and the cell runner on a small text."""
    parts = parse("Hello.\n\n```python\n%pip install x\nprint(1)\n2 + 3\n```\n\nEnd.\n")
    assert [kind for kind, _ in parts] == ["markdown", "code", "markdown"], parts
    assert run_all([parts[1][1]]) == [("1\n", "5")]
    assert build() == build()


def main(argv: list[str]) -> int:
    """Write the notebook, or with --check compare it."""
    if argv == ["--self-test"]:
        self_test()
        return 0
    text = build()
    if argv == ["--check"]:
        if not TARGET.exists() or TARGET.read_text(encoding="utf-8") != text:
            sys.stderr.write("notebooks/first_steps.ipynb differs from the output of this tool\n")
            return 1
        return 0
    if argv:
        sys.stderr.write(__doc__ or "")
        return 2
    TARGET.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
