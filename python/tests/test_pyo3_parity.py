"""Given the ctypes layer and the pyo3 module, their public functions agree.

The gate builds `python/pyo3` and sets RICEMATH_ORBIT_PYO3=1, so a missing module fails there.
Without that variable (the plain ctypes pytest step) the tests skip.
"""

import array
import ast
import importlib
import inspect
import math
import os
from pathlib import Path

import pyrmorbit
import pytest

if os.environ.get("RICEMATH_ORBIT_PYO3") == "1":
    native = importlib.import_module("pyrmorbit._native_pyo3")
else:
    native = pytest.importorskip("pyrmorbit._native_pyo3")

ROOT = Path(__file__).resolve().parents[1]
# Functions of the ctypes layer that a continuation row adds to the pyo3 module.
PENDING_BASE = {
    "classical_to_state",
    "state_to_classical",
    "classical_to_delaunay",
    "delaunay_to_classical",
    "equinoctial_to_state",
    "state_to_equinoctial",
    "classical_to_equinoctial",
    "equinoctial_to_classical",
    "lambert",
    "lambert_multi",
    "lambert_min_energy",
    "lambert_parabolic_time",
    "propagate",
    "propagate_j2_secular",
}
PENDING = PENDING_BASE | {name + "_f32" for name in PENDING_BASE}
FIELDS = (
    "status",
    "kind",
    "kind_name",
    "name",
    "reason",
    "position",
    "expected",
    "found",
    "index",
    "expected_value",
    "found_value",
)
FUNCTIONS = [
    name
    for name in pyrmorbit.__all__
    if inspect.isfunction(getattr(pyrmorbit, name)) and name not in PENDING
]


def shape(params: inspect.Signature) -> list:
    """Return name, kind and default of each parameter."""
    return [(p.name, p.kind, p.default) for p in params.parameters.values()]


def outcome(function: object, *args: object) -> tuple:
    """Return ("ok", result) or ("error", class name, message, error fields)."""
    try:
        value = function(*args)
    except Exception as error:  # noqa: BLE001 - the test compares any raised class
        fields = tuple(getattr(error, f, None) for f in FIELDS)
        return ("error", type(error).__name__, str(error), fields)
    if hasattr(value, "__dataclass_fields__"):
        return ("ok", type(value).__name__, tuple(vars(value).values()))
    return ("ok", value)


def same(name: str, *args: object) -> None:
    """Assert that the ctypes layer and the pyo3 module give the same outcome."""
    assert outcome(getattr(native, name), *args) == outcome(getattr(pyrmorbit, name), *args)


def test_public_names() -> None:
    """Given both layers, then each public name of the ctypes layer exists in pyo3."""
    missing = {name for name in pyrmorbit.__all__ if not hasattr(native, name)}
    assert missing - {"Direction", "LibraryNotFoundError"} == PENDING


@pytest.mark.parametrize("name", FUNCTIONS)
def test_signature(name: str) -> None:
    """Given a public function, then parameter names, kinds and defaults are equal."""
    ctypes_signature = inspect.signature(getattr(pyrmorbit, name))
    assert shape(inspect.signature(getattr(native, name))) == shape(ctypes_signature)


ERROR_CASES = [
    ("eccentric_from_true", (1.0, 1.0)),
    ("eccentric_from_true", (math.nan, 0.5)),
    ("hyperbolic_from_true", (3.0, 2.0)),
    ("true_from_mean", (math.nan, 1.0)),
    ("stumpff_c2", (math.nan,)),
    ("hohmann", (-1.0, 2.0, 1.0)),
    ("hohmann", (1.0, 2.0, math.nan)),
    ("bielliptic", (1.0, 3.0, 2.0, -1.0)),
    ("j2_rates", (7000.0, 0.1, 0.5, 398600.0, 1e-3, math.nan)),
    ("phasing", (7000.0, 0.1, -1, 398600.0)),
    ("phasing", (7000.0, 0.1, 1.5, 398600.0)),
    ("phasing", (7000.0, 0.1, 2**32, 398600.0)),
    ("phasing", (math.nan, 0.1, 1, 398600.0)),
    ("universal_anomaly", (1.0, 0.0, 1.0, 1.0, -1.0)),
    ("true_at_radius", (1.0, 0.5, 100.0)),
]


@pytest.mark.parametrize(("name", "args"), ERROR_CASES)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_errors(name: str, args: tuple, suffix: str) -> None:
    """Given a failing input, then both layers raise the same class with equal fields."""
    expected = outcome(getattr(pyrmorbit, name + suffix), *args)
    assert outcome(getattr(native, name + suffix), *args) == expected


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_results(suffix: str) -> None:
    """Given valid inputs, then both layers return equal values."""
    same("hohmann" + suffix, 7000.0, 42000.0, 398600.0)
    same("bielliptic" + suffix, 7000.0, 80000.0, 42000.0, 398600.0)
    same("j2_rates" + suffix, 7000.0, 0.01, 0.9, 398600.0, 1.08e-3, 6378.0)
    same("phasing" + suffix, 7000.0, 0.3, 2, 398600.0)
    same("true_from_mean" + suffix, 1.2, 0.3)
    same("speed_at_true" + suffix, 7000.0, 0.1, 0.4, 398600.0)


def buffers(values: list[float]) -> list:
    """Return the same numbers as a list, f64 and f32 arrays, memoryviews and bytes."""
    doubles, singles = array.array("d", values), array.array("f", values)
    wide = array.array("d", [x for v in values for x in (v, 99.0)])
    return [
        values,
        tuple(values),
        doubles,
        singles,
        memoryview(doubles),
        memoryview(singles),
        memoryview(wide)[::2],
        bytes(doubles),
        bytearray(singles),
        memoryview(bytes(doubles)),
    ]


VECTOR_CASES = [
    ("add", 2),
    ("sub", 2),
    ("dot", 2),
    ("cross", 2),
    ("norm", 1),
]


@pytest.mark.parametrize(("name", "count"), VECTOR_CASES)
@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("values", [[1.5, -2.0, 3.25], [], [4.0], [1.0, 2.0, 3.0, 4.0]])
def test_slice_inputs(name: str, count: int, suffix: str, values: list[float]) -> None:
    """Given slice inputs as buffers, then results or raised errors are equal."""
    other = [0.5, 0.25, -1.0]
    for item in buffers(values):
        same(name + suffix, *([item, other] if count == 2 else [item]))
        if count == 2:
            same(name + suffix, other, item)
    for item in buffers(values):
        same("scale" + suffix, 2.0, item)


def test_slice_not_iterable() -> None:
    """Given a number in place of a slice, then both layers raise the same class."""
    same("norm", 3.0)
    same("add", [1.0, 2.0, 3.0], None)


def stub_functions() -> dict[str, ast.FunctionDef]:
    """Return the function stubs of the pyo3 module."""
    tree = ast.parse((ROOT / "pyrmorbit/_native_pyo3.pyi").read_text())
    return {node.name: node for node in tree.body if isinstance(node, ast.FunctionDef)}


def test_stubs() -> None:
    """Given the .pyi stubs, then each public function and class has an equal entry."""
    stubs = stub_functions()
    tree = ast.parse((ROOT / "pyrmorbit/_native_pyo3.pyi").read_text())
    classes = {node.name for node in tree.body if isinstance(node, ast.ClassDef)}
    public = [n for n in dir(native) if not n.startswith("_")]
    for name in public:
        value = getattr(native, name)
        if isinstance(value, type):
            assert name in classes, name
        elif callable(value):
            node = stubs[name]
            stub = [a.arg for a in node.args.args]
            defaults = [ast.literal_eval(d) for d in node.args.defaults]
            parameters = list(inspect.signature(value).parameters.values())
            assert [p.name for p in parameters] == stub, name
            assert [p.default for p in parameters if p.default is not p.empty] == defaults
    assert set(stubs) <= set(public)


def test_no_unsafe_and_no_numpy() -> None:
    """Given python/pyo3 source, then it has no `unsafe` and no numpy crate."""
    for path in (ROOT / "pyo3/src").rglob("*.rs"):
        assert "unsafe" not in path.read_text(), path
    assert "numpy" not in (ROOT / "pyo3/Cargo.toml").read_text()
