"""Given the ctypes layer and the pyo3 module (import from test_pyo3_errors.py), they agree."""

import array
import ast
import inspect
from math import nan
from pathlib import Path
from types import SimpleNamespace

import pyrmathorbit
import pytest
from pyrmathorbit._functions import EXPORTS
from pyrmathorbit._number_forms_generated import FORMS
from test_pyo3_errors import FIELDS, native

# The ctypes layer itself: `pyrmathorbit` answers through the pyo3 module when it is present.
CTYPES = SimpleNamespace(**EXPORTS)
ROOT = Path(__file__).resolve().parents[1]
# Functions of the ctypes layer that a continuation row adds to the pyo3 module.
BASE = "lambert lambert_multi lambert_min_energy lambert_parabolic_time propagate_j2_secular "
BASE += "classical_to_delaunay delaunay_to_classical cr3bp_mass_ratio cr3bp_acceleration "
BASE += "jacobi_constant lagrange_points cr3bp_angular_rate cr3bp_to_si cr3bp_from_si "
BASE += "cr3bp_time_to_si cr3bp_time_from_si state_transition_matrix propagate_covariance "
BASE += "propagate_covariance_with_noise"
PENDING = {name + suffix for name in BASE.split() for suffix in ("", "_f32")}
# The TLE names are written by hand in pyrmathorbit/_tle.py; the pyo3 module has none of them.
PENDING |= {"parse_tle", "sgp4_init", "tle_checksum", "Tle", "Sgp4"}
<<<<<<< HEAD
# Batch tables use the ctypes buffer boundary for either public backend.
PENDING |= {
    "eccentric_from_mean_batch",
    "true_from_mean_batch",
    "stumpff_c2_batch",
    "cr3bp_angular_rate_batch",
=======
# Exact forms use the checked ctypes ABI retained in the pyo3 module file.
PENDING |= {
    name + suffix
    for name, row in FORMS.items()
    if row["ratio"] != "-"
    for suffix in ("_ratio", "_i64")
>>>>>>> 04e08bfa759fc4b45e710df012b22640d2fe6e78
}
FUNCTIONS = [n for n in pyrmathorbit.__all__ if n not in PENDING and n.islower()]
MU, S, Z = 398600.0, (7000.0, 10.0, 5.0, 0.1, 7.5, 0.2), (0.0, 0.0, 0.0, 0.1, 7.5, 0.2)
CL, EQ = (7000.0, 0.1, 0.5, 1.0, 2.0, 0.3), (7000.0, 0.05, 0.02, 0.1, 0.2, 0.7)
R1, R2 = (7000.0, 0.0, 0.0), (0.0, 8000.0, 0.0)
CASES = {
    "eccentric_from_true": [(1.0, 1.0), (nan, 0.5)],
    "hyperbolic_from_true": [(3.0, 2.0)],
    "true_from_mean": [(nan, 1.0)],
    "stumpff_c2": [(nan,)],
    "hohmann": [(-1.0, 2.0, 1.0), (1.0, 2.0, nan), (7000.0, 42000.0, MU)],
    "bielliptic": [(1.0, 3.0, 2.0, -1.0), (7000.0, 80000.0, 42000.0, MU)],
    "j2_rates": [(7000.0, 0.1, 0.5, MU, 1e-3, nan), (7000.0, 0.01, 0.9, MU, 1.08e-3, 6378.0)],
    "phasing": [(7000.0, 0.1, revs, MU) for revs in (-1, 1.5, 2**32, 2)] + [(nan, 0.1, 1, MU)],
    "universal_anomaly": [(1.0, 0.0, 1.0, 1.0, -1.0)],
    "lambert_izzo": [(R1, R2, 3000.0, MU, 0), (R1, R2, 3000.0, MU, 2), (R1, R1, 3000.0, MU, 0)],
    "lambert_izzo_multi": [
        (R1, R2, 20_000.0, MU, 0, 1, 1),
        (R1, R2, 20_000.0, MU, 0, 1, 2),
        (R1, R2, -1.0, MU, 2, 1, 2),
        (R1, R2, 20_000.0, MU, 0, 65536, 0),
        (R1, R2, 20_000.0, MU, 0, -1, 0),
    ],
    "true_at_radius": [(1.0, 0.5, 100.0)],
    "speed_at_true": [(7000.0, 0.1, 0.4, MU)],
    "norm": [(3.0,)],
    "add": [([1.0, 2.0, 3.0], None)],
    "classical_to_state": [(CL, MU), (CL, -1.0), ((-7000.0, *CL[1:]), MU), (CL[:2], MU)],
    "state_to_classical": [(S, MU), (Z, MU), ((*S[:4], nan, S[5]), MU)],
    "equinoctial_to_state": [(EQ, MU), (EQ, nan)],
    "state_to_equinoctial": [(S, MU), (S, 0.0)],
    "classical_to_equinoctial": [(CL,), ((7000.0, nan, *CL[2:]),)],
    "equinoctial_to_classical": [(EQ,), (EQ[:5],)],
    "propagate": [(array.array("d", S), 600.0, MU), (S, nan, MU), (S, 600.0, -1.0), (Z, 600.0, MU)],
}
SUFFIX = pytest.mark.parametrize("suffix", ["", "_f32"])


def outcome(module: object, name: str, *args: object) -> tuple:
    """Return ("ok", result) or ("error", class name, message, error fields)."""
    try:
        value = getattr(module, name)(*args)
    except (ArithmeticError, TypeError, ValueError) as error:
        return ("error", type(error).__name__, str(error), [getattr(error, f, 0) for f in FIELDS])
    return ("ok", type(value).__name__, getattr(value, "__dict__", value))


def same(name: str, *args: object) -> None:
    """Assert that the ctypes layer and the pyo3 module give the same outcome."""
    assert outcome(native, name, *args) == outcome(CTYPES, name, *args)


def test_public_names() -> None:
    """Given both layers, then each public name of the ctypes layer exists in pyo3."""
    missing = {name for name in pyrmathorbit.__all__ if not hasattr(native, name)}
    python_only = {"Direction", "LibraryNotFoundError", "NearLimitWarning", "MeasuredTuple"}
    assert missing - python_only == PENDING


@pytest.mark.parametrize("name", FUNCTIONS)
def test_signature(name: str) -> None:
    """Given a public function, then parameter names, kinds and defaults are equal."""
    shapes = [inspect.signature(getattr(m, name)).parameters.values() for m in (native, CTYPES)]
    pyo3_shape, ctypes_shape = ([(p.name, p.kind, p.default) for p in s] for s in shapes)
    assert pyo3_shape == ctypes_shape


@pytest.mark.parametrize(("name", "args"), [(n, a) for n, cases in CASES.items() for a in cases])
@SUFFIX
def test_outcomes(name: str, args: tuple, suffix: str) -> None:
    """Given an input, then both layers raise equal errors or return equal values."""
    same(name + suffix, *args)


@pytest.mark.parametrize("name", ["add", "sub", "dot", "cross", "norm", "scale"])
@pytest.mark.parametrize("values", [[1.5, -2.0, 3.25], [], [4.0], [1.0, 2.0, 3.0, 4.0]])
@SUFFIX
def test_slice_inputs(name: str, values: list[float], suffix: str) -> None:
    """Given slice inputs as buffers (also empty, single, strided), then outcomes are equal."""
    doubles, singles = array.array("d", values), array.array("f", values)
    strided = memoryview(array.array("d", [x for v in values for x in (v, 99.0)]))[::2]
    views = [memoryview(doubles), memoryview(singles), strided, memoryview(bytes(doubles))]
    for item in (values, doubles, singles, bytes(doubles), bytearray(singles), *views):
        pair = [([0.5, 0.25, -1.0], item), (item, [0.5, 0.25, -1.0])]
        for args in {"norm": [(item,)], "scale": [(2.0, item)]}.get(name, pair):
            same(name + suffix, *args)


def test_stubs() -> None:
    """Given the .pyi stubs, then each public function and class has an equal entry."""
    tree = ast.parse((ROOT / "pyrmathorbit/_native_pyo3.pyi").read_text())
    stubs = {n.name: n for n in ast.walk(tree) if isinstance(n, ast.FunctionDef | ast.ClassDef)}
    imports = [n for n in tree.body if isinstance(n, ast.ImportFrom)]
    stubs |= {a.asname or a.name: a for n in imports for a in n.names}
    for name in (n for n in dir(native) if not n.startswith("_")):
        assert name in stubs or not callable(getattr(native, name)), name
        if isinstance(node := stubs.get(name), ast.FunctionDef):
            parameters = inspect.signature(getattr(native, name)).parameters.values()
            assert [p.name for p in parameters] == [a.arg for a in node.args.args], name
            defaults = [ast.literal_eval(d) for d in node.args.defaults]
            assert [p.default for p in parameters if p.default is not p.empty] == defaults


def test_no_unsafe_and_no_numpy() -> None:
    """Given python/pyo3 source, then it has no `unsafe` and no numpy crate."""
    assert not [p for p in (ROOT / "pyo3/src").rglob("*.rs") if "unsafe" in p.read_text()]
    assert "numpy" not in (ROOT / "pyo3/Cargo.toml").read_text()
