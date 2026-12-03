"""Given native Rust results, verify the remaining ctypes functions and details."""

import ctypes as c
import os
import subprocess
from pathlib import Path
from struct import pack

import pytest
import ricemath_orbit as orbit
from ricemath_orbit import _native
from ricemath_orbit._errors import ERRORS
from ricemath_orbit._functions import build
from test_part1 import ROOT, decode

NUMBERS = dict(
    zip(
        (*range(13, 20), 25, 27, *range(28, 37), 42, 43, 44, 48, *range(49, 55)),
        [
            "classical_to_state",
            "state_to_classical",
            "equinoctial_to_state",
            "state_to_equinoctial",
            "classical_to_equinoctial",
            "equinoctial_to_classical",
            "propagate",
            "universal_anomaly",
            "lambert",
            "classical_to_delaunay",
            "delaunay_to_classical",
            "flight_path_angle",
            "radius_at_true",
            "speed_at_true",
            "true_at_radius",
            "mean_longitude_from_true",
            "eccentric_longitude_from_mean",
            "true_longitude_from_mean",
            "lambert_multi",
            "lambert_min_energy",
            "lambert_parabolic_time",
            "propagate_j2_secular",
            "add",
            "sub",
            "scale",
            "dot",
            "cross",
            "norm",
        ],
        strict=True,
    )
)
# Hex bits are from one native Rust core replay, not from the C library.
# The replay widens f32 to f64 for transport; pack("<f", ...) restores f32 bits.
ROWS = [
    line.split("\t")
    for line in Path(os.environ["RICEMATH_ORBIT_RESULTS"]).read_text().splitlines()
    if line.startswith("R\t") and int(line.split("\t")[2]) in NUMBERS
]


def arguments(name: str, values: list[float]) -> list:
    """Group flattened Rust replay inputs according to the C argument types."""
    params, _ = _native.DECLARATIONS[name]
    native, _ = _native.PROTOTYPES["rm_orbit_" + name]
    args, offset = [], 0
    for param, kind in zip(params, native.argtypes, strict=False):
        pointee = getattr(kind, "_type_", None)
        size = 6 if isinstance(pointee, type) and hasattr(pointee, "_fields_") else 1
        if isinstance(pointee, type) and issubclass(pointee, c.c_float | c.c_double):
            size = 3
        value = values[offset : offset + size] if size > 1 else values[offset]
        args.append(int(value) if param in {"direction", "revs", "right_branch"} else value)
        offset += size
    assert offset == len(values)
    return args


@pytest.mark.parametrize("row", ROWS)
def test_core_bits_and_errors(row: list[str]) -> None:
    """Given a Rust row, when Python calls C, then bits or error details match."""
    _, precision, number, _, inputs, outputs, status, field = row
    name = NUMBERS[int(number)] + ("_f32" if precision == "f32" else "")
    args = arguments(name, decode(inputs))
    if int(status):
        native, output_type = _native.PROTOTYPES["rm_orbit_" + name]
        detail, output = _native.ErrorDetail(), output_type()
        values = [
            build(kind, value) if isinstance(getattr(kind, "_type_", None), type) else value
            for value, kind in zip(args, native.argtypes, strict=False)
        ]
        code = native(*values, c.byref(output), c.byref(detail))
        with pytest.raises(ERRORS[code & 255]) as caught:
            getattr(orbit, name)(*args)
        error = caught.value
        assert error.status == code == int(status)
        assert error.name == detail.field.decode() == ("" if field == "-" else field)
        assert error.reason == detail.reason.decode()
        assert error.position == ((code >> 8) - 1 if code >= 256 else None)
    else:
        result = getattr(orbit, name)(*args)
        values = result if isinstance(result, tuple) else (result,)
        fmt = "<f" if precision == "f32" else "<d"
        assert [pack(fmt, value) for value in values] == [
            pack(fmt, value) for value in decode(outputs)
        ]


# Vector helpers have no error domain, so their C-only failure is a null input.
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_vector_null_detail(suffix: str) -> None:
    """Given a null vector, when C fails, then the Python error preserves detail."""
    native, output_type = _native.PROTOTYPES["rm_orbit_norm" + suffix]
    output, detail = output_type(), _native.ErrorDetail()
    code = native(None, c.byref(output), c.byref(detail))
    with pytest.raises(orbit.NullPointerError) as caught:
        orbit._functions.check(code, detail)
    assert caught.value.status == code == 260
    assert caught.value.name == detail.field.decode() == "a"
    assert caught.value.reason == detail.reason.decode()
    assert caught.value.position == 0


def test_coverage() -> None:
    """Given replay rows, when counted, then every part 2 function has both precisions."""
    coverage = {}
    errors = set()
    for row in ROWS:
        if row[6] == "0":
            coverage.setdefault((int(row[2]), row[1]), set()).add(row[4])
        else:
            errors.add(int(row[2]))
    assert len(NUMBERS) == 28
    assert len(coverage) == 56
    assert all(
        len(inputs) >= (1 if number >= 49 else 2) for (number, _), inputs in coverage.items()
    )
    assert errors & {13, 14, 28, 29, 30, 31, 32, 33}
    assert errors & {15, 16, 17, 18, 34, 35, 36}
    assert errors & {27, 42, 43, 44}
    assert errors & {19, 25, 48}


@pytest.fixture(scope="session")
def vector_bits(tmp_path_factory: pytest.TempPathFactory) -> dict:
    """Run Rust vectors on a second input pair to supplement the native replay."""
    directory = tmp_path_factory.mktemp("vector-core")
    source, executable = directory / "vectors.rs", directory / "vectors"
    source.write_text(
        "use ricemath_orbit::vector::*;\nfn main() {\n"
        + "\n".join(
            f"let a = [1.25_{kind}, -2.5, 3.75]; let b = [-4.5_{kind}, 5.25, 6.5];\n"
            + "\n".join(
                f'println!("{name}{suffix} {{}}", {expr}.iter().map(|v| '
                'format!("{:x}", v.to_bits())).collect::<Vec<_>>().join(","));'
                for name, expr in (
                    ("add", "add(a,b)"),
                    ("sub", "sub(a,b)"),
                    ("scale", "scale(2.5,a)"),
                    ("dot", "[dot(a,b)]"),
                    ("cross", "cross(a,b)"),
                    ("norm", "[norm(a)]"),
                )
            )
            for kind, suffix in (("f64", ""), ("f32", "_f32"))
        )
        + "\n}\n"
    )
    subprocess.run(
        [
            "rustc",
            "--edition=2021",
            str(source),
            "-o",
            str(executable),
            "--extern",
            f"ricemath_orbit={next((ROOT / 'target/debug/deps').glob('libricemath_orbit-*.rlib'))}",
            "-L",
            f"dependency={ROOT / 'target/debug/deps'}",
        ],
        check=True,
        capture_output=True,
    )
    return dict(
        line.split() for line in subprocess.check_output([str(executable)], text=True).splitlines()
    )


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("name", ["add", "sub", "scale", "dot", "cross", "norm"])
def test_second_vector_bits(name: str, suffix: str, vector_bits: dict) -> None:
    """Given a second Rust vector probe, when Python runs, then every bit matches."""
    a, b = (1.25, -2.5, 3.75), (-4.5, 5.25, 6.5)
    args = (2.5, a) if name == "scale" else (a,) if name == "norm" else (a, b)
    result = getattr(orbit, name + suffix)(*args)
    values = result if isinstance(result, tuple) else (result,)
    fmt = "<f" if suffix else "<d"
    actual = [int.from_bytes(pack(fmt, value), "little") for value in values]
    assert actual == [int(value, 16) for value in vector_bits[name + suffix].split(",")]
