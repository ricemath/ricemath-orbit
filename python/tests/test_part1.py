"""Given native core results, verify ctypes bits, errors, and the public contract."""

import ast
import ctypes as c
import os
import re
import subprocess
import sys
from dataclasses import astuple, is_dataclass
from inspect import signature
from pathlib import Path
from struct import pack, unpack

import pyrmathorbit as orbit
import pytest
from pyrmathorbit import _native
from pyrmathorbit._errors import ERRORS

ROOT = Path(__file__).resolve().parents[2]
# C exports follow the original core dispatch order, then the appended functions.
# The three-body and covariance exports have no native fixture rows; test_three_body_covariance.py
# covers them.
LATER = re.compile(
    r"cr3bp_|jacobi_constant|lagrange_points|state_transition_matrix|propagate_covariance"
)
NUMBERS = dict(
    zip(
        (*range(28), 37, 38, 39, 40, 41, 45, 47, 46),
        [name for name in _native.DECLARATIONS if not LATER.match(name)][::2][:36],
        strict=True,
    )
)
NUMBERS = {
    n: name
    for n, name in NUMBERS.items()
    if name in orbit.__all__ and n not in {*range(13, 20), 25, 27}
}
# Hex values come from one native Rust core replay, never from the C library.
ROWS = [
    line.split("\t")
    for line in Path(os.environ["RICEMATH_ORBIT_RESULTS"]).read_text().splitlines()
    if line.startswith("R\t") and int(line.split("\t")[2]) in NUMBERS
]


def decode(text: str) -> list[float]:
    """Decode native replay's f64 bit transport (also used for widened f32)."""
    return [unpack(">d", bytes.fromhex(value))[0] for value in text.split(",")]


@pytest.mark.parametrize("row", ROWS)
def test_core_bits_and_errors(row: list[str]) -> None:
    """Given a Rust row, when called through Python, then bits or C details match."""
    _, precision, number, _, inputs, outputs, status, field = row
    name = NUMBERS[int(number)] + ("_f32" if precision == "f32" else "")
    args = decode(inputs)
    if name.startswith("phasing"):
        args[2] = int(args[2])
    if int(status):
        native, result = _native.PROTOTYPES["rm_orbit_" + name]
        detail, output = _native.ErrorDetail(), result()
        code = native(*args, c.byref(output), c.byref(detail))
        with pytest.raises(ERRORS[code & 255]) as caught:
            getattr(orbit, name)(*args)
        error = caught.value
        assert error.status == code == int(status)
        assert error.name == ("" if field == "-" else field)
        assert error.reason == detail.reason.decode()
        assert error.position == ((code >> 8) - 1 if code >= 256 else None)
        assert error.kind == code & 255
        assert error.kind_name == _native.LIB.rm_orbit_error_kind_name(code).decode()
    else:
        result = getattr(orbit, name)(*args)
        values = astuple(result) if is_dataclass(result) else (result,)
        fmt = "<f" if precision == "f32" else "<d"
        assert [pack(fmt, v) for v in values] == [pack(fmt, v) for v in decode(outputs)]


def test_public_contract() -> None:
    """Given the package, when inspected, then stubs, version and coverage agree."""
    tree = ast.parse((ROOT / "python/pyrmathorbit/__init__.pyi").read_text())
    names = {getattr(n, "name", getattr(n, "id", "")) for n in ast.walk(tree)}
    assert set(orbit.__all__) <= names
    for node in tree.body:
        if isinstance(node, ast.FunctionDef):
<<<<<<< HEAD
            # TLE helpers and the f64 table contract have no _f32 form.
            tle_names = {"tle_checksum", "parse_tle", "sgp4_init"}
            single_form = node.name in tle_names or node.name.endswith("_batch")
            for suffix in ("",) if single_form else ("", "_f32"):
                params = signature(getattr(orbit, node.name + suffix)).parameters
                assert list(params) == [a.arg for a in node.args.args]
=======
            # Generated signatures name each plain, single, ratio and integer form explicitly.
            params = signature(getattr(orbit, node.name)).parameters
            assert list(params) == [a.arg for a in node.args.args]
>>>>>>> 04e08bfa759fc4b45e710df012b22640d2fe6e78
    assert f'version = "{orbit.__version__}"' in (ROOT / "Cargo.toml").read_text()
    coverage = {}
    for row in ROWS:
        if row[6] == "0":
            coverage.setdefault((row[2], row[1]), set()).add(row[4])
    assert len(coverage) == 2 * len(NUMBERS)
    assert all(len(inputs) >= 2 for inputs in coverage.values())


def test_missing_library(tmp_path: Path) -> None:
    """Given a missing override, when importing, then every search path is named."""
    missing = tmp_path / "absent.so"
    with pytest.raises(subprocess.CalledProcessError) as caught:
        subprocess.check_output(
            [sys.executable, "-c", "import pyrmathorbit"],
            env=os.environ | {"RICEMATH_ORBIT_LIB": str(missing)},
            stderr=subprocess.STDOUT,
        )
    assert all(
        text.encode() in caught.value.output
        for text in (
            "LibraryNotFoundError",
            str(missing),
            "installed wheel=",
            str(ROOT / "target/release"),
        )
    )
