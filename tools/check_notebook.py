"""Gate check: the stored outputs of notebooks/first_steps.ipynb agree with the package.

Usage: python3 -I tools/check_notebook.py [--self-test]

Runs the code cells of the notebook in plain Python (no Jupyter) with the package of the gate:
the folder python/ and the C library named by RICEMATH_ORBIT_LIB, as for the Python tests.
Each stored text is compared with the new text: the words are equal and each number agrees to
1e-12 relative. The notebook must also hold the lines of PAGE_LINES, numbers that the guide and
README pages print. A failure names the cell (its position, its id and its first line).
"""

from __future__ import annotations

import importlib.util
import json
import math
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
NOTEBOOK = ROOT / "notebooks" / "first_steps.ipynb"
NUMBER = re.compile(r"[-+]?\d+\.?\d*(?:[eE][-+]?\d+)?")
TOLERANCE = 1e-12

# Lines that the python/README.md quick start and the uncertainty examples print, and the value of
# true_from_mean(1.0, 0.1) on docs/guide/numbers-with-an-uncertainty.md.
PAGE_LINES = (
    "dv1 = 2.3368 km/s",
    "dv2 = 1.4339 km/s",
    "tof = 19178.2 s",
    "quarter orbit: y = 1.000000, vx = -1.000000",
    "plain dv1 2.397509",
    "measured dv1 2.397509 +- 0.000280",
    "true anomaly for M = 1, e = 0.1: 1.179469 rad",
    "invalid_input 1 e",
    "must be finite, at least 0 and less than 1",
)


def load_generator() -> object:
    """Load tools/gen_notebook.py, which holds the cell runner."""
    path = ROOT / "tools" / "gen_notebook.py"
    spec = importlib.util.spec_from_file_location("gen_notebook", path)
    if spec is None or spec.loader is None:
        message = "cannot load tools/gen_notebook.py"
        raise SystemExit(message)
    module = importlib.util.module_from_spec(spec)
    sys.modules["gen_notebook"] = module
    spec.loader.exec_module(module)
    return module


def stored_text(cell: dict) -> tuple[str, str | None]:
    """Return the stored printed text and the stored last value of a code cell."""
    printed, value = "", None
    for output in cell["outputs"]:
        if output["output_type"] == "stream":
            printed += "".join(output["text"])
        else:
            value = "".join(output["data"]["text/plain"])
    return printed, value


def same(stored: str | None, fresh: str | None) -> bool:
    """Compare two texts: equal words, numbers equal to 1e-12 relative."""
    if stored is None or fresh is None:
        return stored == fresh
    if NUMBER.sub("#", stored) != NUMBER.sub("#", fresh):
        return False
    return all(
        math.isclose(float(a), float(b), rel_tol=TOLERANCE, abs_tol=0.0)
        for a, b in zip(NUMBER.findall(stored), NUMBER.findall(fresh), strict=True)
    )


def problems(notebook: dict) -> list[str]:
    """Return one message for each cell that disagrees, and for each missing page line."""
    generator = load_generator()
    cells = [cell for cell in notebook["cells"] if cell["cell_type"] == "code"]
    fresh = generator.run_all(["".join(cell["source"]) for cell in cells])  # type: ignore[attr-defined]
    found = []
    seen = ""
    for cell, (printed, value) in zip(cells, fresh, strict=True):
        stored_printed, stored_value = stored_text(cell)
        seen += stored_printed
        if not (same(stored_printed, printed) and same(stored_value, value)):
            first = "".join(cell["source"]).splitlines()[0]
            where = notebook["cells"].index(cell) + 1
            found.append(
                f"cell {where} ({cell['id']}, starts `{first}`): "
                "stored output differs from the package"
            )
    found.extend(f"no stored line: {line}" for line in PAGE_LINES if line not in seen.splitlines())
    return found


def self_test() -> None:
    """Change a stored number in a copy; the check must fail and name the cell."""
    notebook = json.loads(NOTEBOOK.read_text(encoding="utf-8"))
    assert not same("1.0 and x", "1.00000000001 and x")
    assert same("1.0 and x", "1.00000000000000001 and x")
    assert not same("1.0", "1.0 y")
    target = ""
    for cell in notebook["cells"]:
        if cell["cell_type"] == "code" and cell["outputs"] and "dv1 = 2.3368" in "".join(
            cell["outputs"][0].get("text", [])
        ):
            lines = cell["outputs"][0]["text"]
            lines[0] = lines[0].replace("2.3368", "2.3369")
            target = cell["id"]
    messages = problems(notebook)
    assert target
    assert any(target in message for message in messages), messages


def main(argv: list[str]) -> int:
    """Check the notebook; with --self-test, check the check."""
    if argv == ["--self-test"]:
        self_test()
        return 0
    if argv:
        sys.stderr.write(__doc__ or "")
        return 2
    found = problems(json.loads(NOTEBOOK.read_text(encoding="utf-8")))
    for message in found:
        sys.stderr.write(message + "\n")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
