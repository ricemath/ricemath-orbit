"""Given the ctypes layer and the pyo3 module, their public functions agree.

The module import and the skip rule (RICEMATH_ORBIT_PYO3) come from test_pyo3_errors.py.
"""

import array
import ast
import inspect
import math
from collections.abc import Callable
from pathlib import Path

import pyrmorbit
import pytest
from test_pyo3_errors import FIELDS, native

ROOT = Path(__file__).resolve().parents[1]
# Functions of the ctypes layer that a continuation row adds to the pyo3 module.
PENDING_BASE = {"lambert", "lambert_multi", "lambert_min_energy", "lambert_parabolic_time"}
PENDING_BASE |= {"propagate", "propagate_j2_secular", "classical_to_state", "state_to_classical"}
PENDING_BASE |= {"classical_to_delaunay", "delaunay_to_classical", "equinoctial_to_state"}
PENDING_BASE |= {"state_to_equinoctial", "classical_to_equinoctial", "equinoctial_to_classical"}
PENDING = PENDING_BASE | {name + "_f32" for name in PENDING_BASE}
FUNCTIONS = [n for n in pyrmorbit.__all__ if inspect.isfunction(getattr(pyrmorbit, n))]
FUNCTIONS = [n for n in FUNCTIONS if n not in PENDING]
SUFFIX = pytest.mark.parametrize("suffix", ["", "_f32"])


def outcome(function: Callable[..., object], *args: object) -> tuple:
    """Return ("ok", result) or ("error", class name, message, error fields)."""
    try:
        value = function(*args)
    except Exception as error:  # noqa: BLE001 - the test compares any raised class
        return ("error", type(error).__name__, str(error), [getattr(error, f, 0) for f in FIELDS])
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
    shapes = [inspect.signature(getattr(m, name)).parameters for m in (native, pyrmorbit)]
    pyo3_shape, ctypes_shape = ([(p.name, p.kind, p.default) for p in s.values()] for s in shapes)
    assert pyo3_shape == ctypes_shape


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
    ("hohmann", (7000.0, 42000.0, 398600.0)),
    ("bielliptic", (7000.0, 80000.0, 42000.0, 398600.0)),
    ("j2_rates", (7000.0, 0.01, 0.9, 398600.0, 1.08e-3, 6378.0)),
    ("phasing", (7000.0, 0.3, 2, 398600.0)),
    ("speed_at_true", (7000.0, 0.1, 0.4, 398600.0)),
    ("norm", (3.0,)),
    ("add", ([1.0, 2.0, 3.0], None)),
]


@pytest.mark.parametrize(("name", "args"), ERROR_CASES)
@SUFFIX
def test_outcomes(name: str, args: tuple, suffix: str) -> None:
    """Given failing and valid inputs, then both layers raise the same class with equal fields
    or return equal values."""
    same(name + suffix, *args)


@pytest.mark.parametrize("name", ["add", "sub", "dot", "cross", "norm", "scale"])
@pytest.mark.parametrize("values", [[1.5, -2.0, 3.25], [], [4.0], [1.0, 2.0, 3.0, 4.0]])
@SUFFIX
def test_slice_inputs(name: str, values: list[float], suffix: str) -> None:
    """Given slice inputs as buffers (also empty, single, strided), then outcomes are equal."""
    doubles, singles = array.array("d", values), array.array("f", values)
    strided = memoryview(array.array("d", [x for v in values for x in (v, 99.0)]))[::2]
    for item in (values, doubles, singles, memoryview(doubles), memoryview(singles), strided,
                 bytes(doubles), bytearray(singles), memoryview(bytes(doubles))):  # fmt: skip
        if name == "norm":
            same(name + suffix, item)
        elif name == "scale":
            same(name + suffix, 2.0, item)
        else:
            same(name + suffix, [0.5, 0.25, -1.0], item)
            same(name + suffix, item, [0.5, 0.25, -1.0])


def test_stubs() -> None:
    """Given the .pyi stubs, then each public function and class has an equal entry."""
    tree = ast.parse((ROOT / "pyrmorbit/_native_pyo3.pyi").read_text())
    stubs = {n.name: n for n in ast.walk(tree) if isinstance(n, ast.FunctionDef | ast.ClassDef)}
    stubs |= {a.asname or a.name: a for n in tree.body if isinstance(n, ast.ImportFrom)
              for a in n.names}  # fmt: skip
    for name in [n for n in dir(native) if not n.startswith("_")]:
        assert name in stubs or not callable(getattr(native, name)), name
        if isinstance(node := stubs.get(name), ast.FunctionDef):
            parameters = inspect.signature(getattr(native, name)).parameters.values()
            assert [p.name for p in parameters] == [a.arg for a in node.args.args], name
            defaults = [ast.literal_eval(d) for d in node.args.defaults]
            assert [p.default for p in parameters if p.default is not p.empty] == defaults


def test_no_unsafe_and_no_numpy() -> None:
    """Given python/pyo3 source, then it has no `unsafe` and no numpy crate."""
    for path in (ROOT / "pyo3/src").rglob("*.rs"):
        assert "unsafe" not in path.read_text(), path
    assert "numpy" not in (ROOT / "pyo3/Cargo.toml").read_text()
