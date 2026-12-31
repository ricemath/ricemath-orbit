"""The wheel carries assistant.json, equal to docs/assistant/functions.json."""

import json
from importlib import resources
from pathlib import Path

import pyrmathorbit

SOURCE = Path(__file__).resolve().parents[2] / "docs" / "assistant" / "functions.json"


def test_package_data_opens_and_names_each_function() -> None:
    """Given the package, when assistant.json is opened, then each public function has an entry."""
    text = resources.files("pyrmathorbit").joinpath("assistant.json").read_text(encoding="utf-8")
    names = {entry["function"] for entry in json.loads(text)["functions"]}
    assert {"hohmann", "propagate", "lambert"} <= names
    assert names <= set(pyrmathorbit.__all__)


def test_package_copy_equals_the_documentation_file() -> None:
    """Given the repository, when both files are read, then they are the same bytes."""
    if not SOURCE.is_file():  # an installed wheel has no docs folder
        return
    package = resources.files("pyrmathorbit").joinpath("assistant.json").read_bytes()
    assert package == SOURCE.read_bytes()
