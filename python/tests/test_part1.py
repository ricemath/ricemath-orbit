"""Given native core results, verify ctypes bits, errors, and the public contract."""

import ast
import ctypes as c
import dataclasses
import inspect
import os
import struct
import subprocess
import sys
from pathlib import Path

import pytest
import ricemath_orbit as orbit
from ricemath_orbit import _native
from ricemath_orbit._errors import check

ROOT = Path(__file__).resolve().parents[2]
NUMBERS = dict(
    zip(
        (
            0,
            1,
            2,
            3,
            4,
            5,
            6,
            7,
            8,
            9,
            10,
            11,
            12,
            20,
            21,
            22,
            23,
            24,
            26,
            37,
            38,
            39,
            40,
            41,
            45,
            46,
            47,
        ),
        (
            "true_from_eccentric eccentric_from_true mean_from_eccentric true_from_hyperbolic "
            "hyperbolic_from_true mean_from_hyperbolic eccentric_from_mean hyperbolic_from_mean "
            "true_from_parabolic_mean parabolic_mean_from_true true_from_mean stumpff_c2 stumpff_c3 "
            "j2_rates hohmann bielliptic plane_change combined_plane_change sun_synchronous_inclination "
            "nodal_period apsidal_period sun_synchronous_semi_major_axis time_of_flight true_at_time "
            "departure_delta_v phasing rendezvous_phase_angle"
        ).split(),
        strict=True,
    )
)
# Hex values come from one native Rust core replay, never from the C library.
ROWS = [
    line.split("\t")
    for line in Path(os.environ["RICEMATH_ORBIT_RESULTS"]).read_text().splitlines()
    if line.startswith("R\t") and int(line.split("\t")[2]) in NUMBERS
]


def decode(text: str) -> list[float]:
    """Decode native replay's f64 bit transport (also used for widened f32)."""
    return [struct.unpack(">d", bytes.fromhex(value))[0] for value in text.split(",")]


@pytest.mark.parametrize("row", ROWS)
def test_core_bits_and_errors(row: list[str]) -> None:
    """Given a Rust row, when called through Python, then bits or C details match."""
    _, precision, number, _, inputs, outputs, status, field = row
    name = NUMBERS[int(number)] + ("_f32" if precision == "f32" else "")
    args = decode(inputs)
    if name.startswith("phasing"):
        args[2] = int(args[2])
    if int(status):
        with pytest.raises(orbit.OrbitError) as caught:
            getattr(orbit, name)(*args)
        error = caught.value
        assert (error.status, error.name, error.position) == (
            int(status),
            "" if field == "-" else field,
            (int(status) >> 8) - 1 if int(status) >= 256 else None,
        )
        native, result = _native.PROTOTYPES["rm_orbit_" + name]
        detail, output = _native.ErrorDetail(), result()
        assert native(*args, c.byref(output), c.byref(detail)) == error.status
        assert error.reason == detail.reason.decode()
        assert error.kind == error.status & 255
        assert isinstance(error, ValueError if error.kind == 1 else ArithmeticError)
    else:
        result = getattr(orbit, name)(*args)
        values = (
            dataclasses.astuple(result)
            if dataclasses.is_dataclass(result) and not isinstance(result, type)
            else (result,)
        )
        fmt = "<f" if precision == "f32" else "<d"
        assert [struct.pack(fmt, v) for v in values] == [
            struct.pack(fmt, v) for v in decode(outputs)
        ]


def test_public_contract() -> None:
    """Given the package, when inspected, then stubs, version and coverage agree."""
    tree = ast.parse((ROOT / "python/ricemath_orbit/__init__.pyi").read_text())
    definitions = {
        node.name: node for node in tree.body if isinstance(node, (ast.FunctionDef, ast.ClassDef))
    }
    for name in orbit.__all__:
        assert name in definitions
        node = definitions[name]
        if isinstance(node, ast.FunctionDef):
            assert list(inspect.signature(getattr(orbit, name)).parameters) == [
                arg.arg for arg in node.args.args
            ]
    assert f'version = "{orbit.__version__}"' in (ROOT / "Cargo.toml").read_text()
    for number in NUMBERS:
        for precision in ("f64", "f32"):
            valid = [
                row[4]
                for row in ROWS
                if int(row[2]) == number and row[1] == precision and row[6] == "0"
            ]
            assert len(set(valid)) >= 2


def test_missing_library(tmp_path: Path) -> None:
    """Given a missing override, when importing, then both search paths are named."""
    missing = tmp_path / "absent.so"
    result = subprocess.run(
        [sys.executable, "-c", "import ricemath_orbit"],
        env=os.environ | {"RICEMATH_ORBIT_LIB": str(missing)},
        capture_output=True,
        text=True,
        check=False,
    )
    assert result.returncode != 0
    assert "LibraryNotFoundError" in result.stderr
    assert str(missing) in result.stderr
    assert str(ROOT / "target/release") in result.stderr


@pytest.mark.parametrize("mask", range(32))
def test_numeric_detail_flags(mask: int) -> None:
    """Given detail flags, when checked, then only marked numbers are exposed."""
    detail = _native.ErrorDetail(
        set=mask, expected=2, found=3, index=4, expected_value=1.5, found_value=2.5
    )
    with pytest.raises(orbit.NoValueError) as caught:
        check(2, detail)
    for bit, field in enumerate(("expected", "found", "index", "expected_value", "found_value")):
        assert getattr(caught.value, field) == (
            getattr(detail, field) if mask & (1 << bit) else None
        )


def test_binding_contract() -> None:
    """Given keyword and invalid calls, then signatures and frozen results hold."""
    result = orbit.hohmann(mu=1.0, r2=2.0, r1=1.0)
    assert result == orbit.hohmann(1.0, 2.0, 1.0)
    with pytest.raises(dataclasses.FrozenInstanceError):
        setattr(result, "dv1", 0.0)
    with pytest.raises(TypeError):
        getattr(orbit, "plane_change")(1.0)
    with pytest.raises(TypeError):
        getattr(orbit, "plane_change")(1.0, 0.5, v=1.0)
    for revs in (-1, 2**32, 1.5):
        with pytest.raises(ValueError, match="uint32_t"):
            getattr(orbit, "phasing")(1.0, 0.1, revs, 1.0)
