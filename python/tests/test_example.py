"""The Python example prints the documented block, which equals the C example block."""

import os
import re
import subprocess
import sys
from pathlib import Path

import ricemath_orbit as orbit

ROOT = Path(__file__).resolve().parents[2]


def block(path: str, marker: str) -> str:
    """Return the text block that follows a marker comment in a document."""
    text = (ROOT / path).read_text()
    found = re.search(re.escape(marker) + r"\n```text\n(.*?)```", text, re.DOTALL)
    assert found, f"{marker} not found in {path}"
    return found.group(1)


def test_example_matches_documents() -> None:
    """Given the example, when run, then output equals the Python and C blocks."""
    env = {**os.environ, "PYTHONPATH": str(ROOT / "python")}
    output = subprocess.check_output(
        [sys.executable, "python/examples/example.py"], cwd=ROOT, env=env, text=True
    )
    python_marker = "<!-- expected output of python/examples/example.py -->"
    c_marker = "<!-- expected output of capi/examples/example.c -->"
    python_block = block("docs/python.md", python_marker)
    assert python_block.strip()
    assert output == python_block
    assert python_block == block("docs/c-api.md", c_marker)


def test_api_table_names_every_export() -> None:
    """Given docs/python.md, when read, then the API section names every name of __all__."""
    text = (ROOT / "docs/python.md").read_text()
    section = text.split("## API", 1)[1].split("\n## ", 1)[0]
    missing = [name for name in orbit.__all__ if f"`{name}`" not in section]
    assert not missing, missing
