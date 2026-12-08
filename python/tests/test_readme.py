"""The PyPI page python/README.md has a true example, absolute links and no repository work text."""

import re
import subprocess
import sys
import tomllib
from pathlib import Path

PACKAGE = Path(__file__).resolve().parents[1]
README = (PACKAGE / "README.md").read_text(encoding="utf-8")


def test_example_prints_the_documented_output() -> None:
    """Given the first python block, when run, then it prints the block that follows it."""
    found = re.search(r"```python\n(.*?)```.*?```text\n(.*?)```", README, re.DOTALL)
    assert found, "no python block with an output block after it"
    code, expected = found.groups()
    assert expected.strip()
    assert subprocess.check_output([sys.executable, "-c", code], text=True) == expected


def test_pyproject_uses_the_readme() -> None:
    """Given pyproject.toml, when read, then it names README.md and the four URLs."""
    text = (PACKAGE / "pyproject.toml").read_text(encoding="utf-8")
    project = tomllib.loads(text)["project"]
    assert project["readme"] == "README.md"
    assert {"Homepage", "Documentation", "Repository", "Issues"} <= project["urls"].keys()


def test_every_link_is_absolute() -> None:
    """Given the README, when its links are read, then each starts with https://."""
    inline = re.findall(r"\]\(([^)]*)\)", README)
    reference = re.findall(r"^\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    tags = re.findall(r"(?:href|src)=[\"']([^\"']*)", README)
    links = inline + reference + tags
    assert links
    assert not [link for link in links if not link.startswith("https://")]
    assert "http://" not in README


def test_no_repository_work_text() -> None:
    """Given the README, when read, then it has no text about the work on the repository."""
    lowered = README.lower()
    banned = ("factory-progress", "dev-0", "owner", "path/to/")
    assert not [word for word in banned if word in lowered]
