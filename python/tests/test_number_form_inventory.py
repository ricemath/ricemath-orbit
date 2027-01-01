"""Exercise every indexed Python form and check every unavailable form has a reason."""

import ast
import csv
import re
import struct
from collections.abc import Callable
from dataclasses import astuple, is_dataclass
from fractions import Fraction
from pathlib import Path
from typing import Any

import pyrmathorbit as orbit
import pytest
from pyrmathorbit._native import DECLARATIONS
from pyrmathorbit._number_forms_generated import FORMS

ROOT = Path(__file__).resolve().parents[2]
with (ROOT / "docs/number-forms.tsv").open() as stream:
    ROWS = {r["function"]: r for r in csv.DictReader(stream, delimiter="\t")}


def split(text: str) -> list[str]:
    """Split a Rust example at commas outside lists and records."""
    depth, start, parts = 0, 0, []
    for i, char in enumerate(text):
        depth += (char in "[{(") - (char in "]})")
        if char == "," and depth == 0:
            parts.append(text[start:i].strip())
            start = i + 1
    return [*parts, text[start:].strip()] if text else []


def value(text: str, convert: Callable[[Fraction], Any]) -> object:
    """Read only the literal and arithmetic grammar of the indexed Rust examples."""
    text = text.replace("_f64", "").replace("_", "").replace("&", "").strip()
    if "::" in text:
        return int(text.endswith("Retrograde"))

    if "{" in text:
        fields = split(text[text.index("{") + 1 : -1])
        return tuple(x for field in fields for x in flat(value(field.split(":", 1)[1], convert)))
    if text.startswith("["):
        inner = text[1:-1]
        if ";" in inner:
            item, count = inner.split(";")
            return tuple(value(item, convert) for _ in range(int(count)))
        return tuple(x for part in split(inner) for x in flat(value(part, convert)))
    if "/" in text:
        left, right = text.split("/")
        return convert(Fraction(left.strip()) / Fraction(right.strip()))
    return int(text == "true") if text in ("false", "true") else convert(Fraction(text))


def flat(item: object) -> tuple:
    """Flatten record fields but keep the argument boundary outside this helper."""
    return item if isinstance(item, tuple) else (item,)


def arguments(name: str, convert: Callable[[Fraction], Any]) -> list[Any]:
    """Adapt Rust examples to the unchanged flat-sequence Python signatures."""
    example = ROWS[name]["example"]
    if not example:
        # These array-only rows have no example in the list; reuse their documented inputs.
        source = (ROOT / "python/README.md").read_text()
        section = source.split(f"### `{name}`\n", 1)[1].split("\n### ", 1)[0]
        match = re.search(r"```python\n(.*?)```", section, re.DOTALL)
        assert match is not None
        block = match[1]
        call = next(
            n
            for n in ast.walk(ast.parse(block))
            if isinstance(n, ast.Call) and isinstance(n.func, ast.Attribute) and n.func.attr == name
        )
        return [ast.literal_eval(arg) for arg in call.args]
    args: list[Any] = [value(part, convert) for part in split(example)]
    if name in ("cw_propagate", "cw_two_impulse"):
        args = [args[0] + args[1], *args[2:]]
    for i, _parameter in enumerate(FORMS[name]["params"]):
        if i not in FORMS[name]["reals"] and i not in FORMS[name]["arrays"]:
            args[i] = int(args[i])
    return args


def bits(item: object) -> object:
    """Compare all scalar, record and tuple results by their floating-point bits."""
    if is_dataclass(item) and not isinstance(item, type):
        item = astuple(item)
    if isinstance(item, tuple):
        return tuple(bits(x) for x in item)
    return struct.pack(">d", item)


@pytest.mark.parametrize("name", FORMS)
def test_coverage(name: str) -> None:
    """Given an indexed form, when checked, then it exists or the page gives a reason."""
    row = FORMS[name]
    page = (ROOT / "python/README.md").read_text().split("## Number types\n")[1].split("\n## ")[0]
    assert hasattr(orbit, name)
    for suffix, column in (("_f32", "f32"), ("_ratio", "ratio"), ("_i64", "integer")):
        available = row["f32"] != "-" if suffix == "_f32" else row["ratio"] != "-"
        assert hasattr(orbit, name + suffix) == available
        assert available or f"`{name}{suffix}`" in page or ROWS[name][column] == "-"
    assert row["example"] == ROWS[name]["example"]
    if row["ratio"] != "-":
        assert name + "_ratio" in DECLARATIONS
        assert name + "_i64" in DECLARATIONS


def test_inventory_contains_every_existing_binding() -> None:
    """Given the shared list, when coverage runs, then no bound real function is omitted."""
    assert set(FORMS) == {n for n, r in ROWS.items() if r["f64"] != "-" and hasattr(orbit, n)}
    page = (ROOT / "python/README.md").read_text().split("## Number types\n")[1].split("\n## ")[0]
    for name, row in ROWS.items():
        if row["f64"] != "-" and name not in FORMS:
            assert f"`{name}`" in page, f"{name} has no binding or documented reason"


@pytest.mark.parametrize("name", [n for n, r in FORMS.items() if r["f32"] != "-"])
def test_f32_indexed_example(name: str) -> None:
    """Given the indexed example, when all inputs are singles, then native f32 bits match."""
    numpy = pytest.importorskip("numpy")
    args = arguments(name, float)
    row = FORMS[name]
    singles = [
        numpy.float32(x)
        if i in row["reals"]
        else tuple(map(numpy.float32, x))
        if i in row["arrays"]
        else x
        for i, x in enumerate(args)
    ]
    try:
        expected = getattr(orbit, name + "_f32")(*args)
    except orbit.OrbitError as error:
        with pytest.raises(type(error)):
            getattr(orbit, name)(*singles)
    else:
        assert bits(getattr(orbit, name)(*singles)) == bits(expected)


@pytest.mark.parametrize("name", [n for n, r in FORMS.items() if r["ratio"] != "-"])
def test_ratio_indexed_example(name: str) -> None:
    """Given exact indexed inputs, when dispatched, then the ratio or plain answer matches."""
    args = arguments(name, Fraction)
    if FORMS[name]["ratio"] == "exact":
        variables = dict(zip(FORMS[name]["params"], args, strict=True))
        # The inventory supplies arithmetic expressions, never executable Python statements.
        tree = ast.parse(ROWS[name]["formula"], mode="eval")

        def evaluate(node: ast.expr) -> Fraction:
            """Evaluate the small exact arithmetic grammar independently of the binding."""
            if isinstance(node, ast.Name):
                return variables[node.id]
            if isinstance(node, ast.Constant):
                assert isinstance(node.value, int | float | str)
                return Fraction(node.value)
            assert isinstance(node, ast.BinOp)
            left, right = evaluate(node.left), evaluate(node.right)
            if isinstance(node.op, ast.Add):
                return left + right
            if isinstance(node.op, ast.Sub):
                return left - right
            return left * right if isinstance(node.op, ast.Mult) else left / right

        expected = evaluate(tree.body)
        assert getattr(orbit, name)(*args) == expected
        assert getattr(orbit, name + "_ratio")(*args) == expected
        assert type(getattr(orbit, name)(*args)) is Fraction
    else:
        try:
            expected = getattr(orbit, name)(*arguments(name, float))
        except orbit.OrbitError as error:
            for suffix in ("", "_ratio"):
                with pytest.raises(type(error)):
                    getattr(orbit, name + suffix)(*args)
        else:
            assert bits(getattr(orbit, name)(*args)) == bits(expected)
            assert bits(getattr(orbit, name + "_ratio")(*args)) == bits(expected)


@pytest.mark.parametrize("name", [n for n, r in FORMS.items() if r["ratio"] != "-"])
def test_integer_indexed_example(name: str) -> None:
    """Given integral indexed numerators, when bound, then integer and ratio forms agree."""
    args = arguments(name, Fraction)
    args = [round(x) if i in FORMS[name]["reals"] else x for i, x in enumerate(args)]
    try:
        expected = getattr(orbit, name + "_ratio")(*args)
    except orbit.OrbitError as error:
        with pytest.raises(type(error)):
            getattr(orbit, name + "_i64")(*args)
    else:
        assert getattr(orbit, name + "_i64")(*args) == expected


def test_batch_forms_keep_buffer_signatures() -> None:
    """Given f64-only batches, inventory dispatch preserves each opaque buffer argument."""
    from inspect import signature

    batches = {name for name in ROWS if name.endswith("_batch")}
    assert len(batches) == 4
    for name in batches:
        row = FORMS[name]
        assert row["reals"] == row["arrays"] == ()
        assert row["f32"] == row["ratio"] == "-"
        assert tuple(signature(getattr(orbit, name)).parameters) == row["params"]
