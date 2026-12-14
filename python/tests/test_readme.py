"""The PyPI page python/README.md has true examples, absolute links and a function section each."""

import contextlib
import io
import re
import tomllib
from pathlib import Path

import pyrmathorbit

PACKAGE = Path(__file__).resolve().parents[1]
README = (PACKAGE / "README.md").read_text(encoding="utf-8")
SECTIONS = [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
]
PAIRS = re.findall(r"```python\n(.*?)```\n\n(?:The example prints:\n\n)?```text\n(.*?)```", README, re.DOTALL)


def test_sections_are_in_order() -> None:
    """Given the README, when its level-two headings are read, then they follow the page order."""
    headings = re.findall(r"^## (.+)$", README, re.MULTILINE)
    assert headings == SECTIONS


def test_every_example_prints_the_documented_output() -> None:
    """Given each python block with a text block after it, when run, then it prints that text."""
    assert len(PAIRS) > 50
    for code, expected in PAIRS:
        printed = io.StringIO()
        with contextlib.redirect_stdout(printed):
            exec(compile(code, "<readme>", "exec"), {"__name__": "__readme__"})
        assert printed.getvalue() == expected, code


def test_each_public_function_has_a_full_section() -> None:
    """Given the public functions, when the README is read, then each has all the fields."""
    names = [n for n in pyrmathorbit.__all__ if not n.endswith("_f32")]
    assert len(names) >= 55
    fields = ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method")
    for name in names:
        match = re.search(rf"^### `{name}`\n(.*?)(?=^##)", README + "\n## end", re.DOTALL | re.MULTILINE)
        assert match, f"no section for {name}"
        assert [f for f in fields if f"**{f}:**" not in match.group(1)] == [], name
        assert f"`{name}_f32`" in match.group(1)
        assert f"(#{name})" in README


def test_pyproject_uses_the_readme() -> None:
    """Given pyproject.toml, when read, then it has a short description, keywords and the URLs."""
    text = (PACKAGE / "pyproject.toml").read_text(encoding="utf-8")
    project = tomllib.loads(text)["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    assert project["keywords"]
    assert {"Homepage", "Documentation", "Repository", "Issues", "Changelog"} <= project["urls"].keys()
    assert not [c for c in project["classifiers"] if c.startswith("License ::")]


def test_every_link_is_absolute() -> None:
    """Given the README, when its links are read, then each starts with https:// or #."""
    inline = re.findall(r"\]\(([^)]*)\)", README)
    reference = re.findall(r"^\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    tags = re.findall(r"(?:href|src)=[\"']([^\"']*)", README)
    links = inline + reference + tags
    assert links
    assert not [link for link in links if not link.startswith(("https://", "#"))]
    assert "http://" not in README


def test_no_repository_work_text() -> None:
    """Given the README, when read, then it has no text about the work on the repository."""
    banned = ("factory-progress", "dev-0", "owner", "path/to/", "PLAN.md", "fixture", "mutants")
    assert not [word for word in banned if word in README]
