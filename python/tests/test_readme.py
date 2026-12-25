"""The PyPI page python/README.md has true examples, absolute links and a function section each."""

import contextlib
import io
import re
import runpy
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
    "Numbers with an uncertainty",
    "Accuracy",
    "Release notes",
    "Help",
]
PAIRS = re.findall(
    r"```python\n(.*?)```(?:\n\n(?:The example prints:\n\n)?```text\n(.*?)```)?",
    README,
    re.DOTALL,
)


def test_sections_are_in_order() -> None:
    """Given the README, when its level-two headings are read, then they follow the page order."""
    headings = re.findall(r"^## (.+)$", README, re.MULTILINE)
    assert headings == SECTIONS


def test_every_example_prints_the_documented_output(tmp_path: Path) -> None:
    """Given each python block with a text block after it, when run, then it prints that text."""
    assert len(PAIRS) > 50
    assert len(PAIRS) == len(re.findall(r"^```python$", README, re.MULTILINE))
    example = tmp_path / "readme_example.py"
    for code, expected in PAIRS:
        example.write_text(code, encoding="utf-8")
        printed = io.StringIO()
        with contextlib.redirect_stdout(printed):
            runpy.run_path(str(example), run_name="__readme__")
        assert printed.getvalue() == expected, code


def test_each_public_function_has_a_full_section() -> None:
    """Given the public functions, when the README is read, then each has all the fields."""
    names = [n for n in pyrmathorbit.__all__ if f"{n}_f32" in pyrmathorbit.__all__]
    assert len(names) >= 55
    fields = ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method")
    for name in names:
        match = re.search(
            rf"^### `{name}`\n(.*?)(?=^##)", README + "\n## end", re.DOTALL | re.MULTILINE
        )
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
    required_urls = {"Homepage", "Documentation", "Repository", "Issues", "Changelog"}
    assert required_urls <= project["urls"].keys()
    assert project["urls"]["Repository"] == "https://github.com/ricemath/ricemath-orbit"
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


def test_tle_functions_have_sections_or_are_named_missing() -> None:
    """Given the TLE functions, when the README is read, then each has a section or is omitted."""
    for name in ("sgp4_init", "tle_checksum", "parse_tle"):
        assert f"\n### `{name}`\n" in README
        assert hasattr(pyrmathorbit, name)
    assert not hasattr(pyrmathorbit, "sgp4_propagate")
    assert re.search(r"(?m)^Not in this language: sgp4_propagate$", README)
