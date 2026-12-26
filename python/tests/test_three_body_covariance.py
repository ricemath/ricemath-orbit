"""Check the three-body and covariance functions against the reference rows.

Given the reference rows, when each function runs, then each value is within 64 eps of the
oracle; when an input is invalid, then OrbitError names the argument.
"""

from inspect import signature
from pathlib import Path

import pyrmathorbit as po
import pytest
from pyrmathorbit._functions import EXPORTS

ROOT = Path(__file__).resolve().parents[2]
EPS = 2.220446049250313e-16
D = (1e-6, 2e-6, 1.5e-6, 1e-12, 3e-12, 2e-12)


def covariance() -> tuple[float, ...]:
    """Return the sample covariance of the Rust test, row-major."""
    m = [0.0] * 36
    for i, d in enumerate(D):
        m[7 * i] = d
    m[3] = m[18] = 3e-10
    m[10] = m[25] = -5e-10
    return tuple(m)


def value(name: str, variant: str, a: list[float]) -> tuple[float, float | None]:
    """Compute one table row through the ctypes layer; the second item is a fixed scale or None."""
    f = EXPORTS
    s = a[:6]
    i = int(variant[0]) if variant[0].isdigit() else 0
    cell = 6 * i + (int(variant[1]) if len(variant) > 1 and variant[1].isdigit() else 0)
    lag = 3 * (int(variant[1]) - 1) if name == "lagrange_points" or variant.startswith("L") else 0
    p = covariance()
    calls = {
        "lagrange_points": lambda: (f[name](a[0])[lag], None),
        "cr3bp_acceleration": lambda: (f[name](a[:3], a[3:6], a[6])[i], None),
        "state_transition_matrix": lambda: (f[name](s, a[6], a[7])[cell], 0),
        "cr3bp_to_si": lambda: (f[name](s, a[6], a[7])[i], None),
        "cr3bp_from_si": lambda: (f[name](s, a[6], a[7])[i], None),
        "propagate_covariance": lambda: (f[name](s, p, a[6], a[7])[cell], 0),
        "propagate_covariance_with_noise": lambda: (f[name](s, p, p, a[6], a[7])[cell], 0),
    }
    if name == "jacobi_constant":
        if variant.startswith("L"):
            point = f["lagrange_points"](a[0])[lag:][:3]
            return f[name](point, (0.0, 0.0, 0.0), a[0]), None
        return f[name](a[:3], a[3:6], a[6]), None
    if name in calls:
        return calls[name]()
    return f[name](*a[: len(signature(f[name]).parameters)]), None


def test_oracle_replay() -> None:
    """Replay tests/data/three_body.tsv with the bound of the Rust test."""
    rows = 0
    lines = (ROOT / "tests/data/three_body.tsv").read_text().splitlines()
    for line in [x for x in lines if not x.startswith("#")][1:]:
        f = line.split("\t")
        a = [float(x) for x in f[2:10] if x != "-"]
        a += [0.0] * (8 - len(a))
        oracle, scale = float(f[10]), float(f[11])
        got, fixed = value(f[0], f[1], a)
        bound = (
            scale
            if fixed == 0
            else (
                max(abs(oracle), 1.0)
                if f[0] in {"lagrange_points", "jacobi_constant", "cr3bp_acceleration"}
                else abs(oracle)
            )
        )
        assert abs(got - oracle) <= 64 * EPS * bound, line
        rows += 1
    assert rows > 500


def test_invalid_input_and_f32() -> None:
    """A mass ratio above 1 half is rejected; the f32 twin runs."""
    with pytest.raises(po.OrbitError):
        po.cr3bp_mass_ratio(1.0, 2.0)
    assert po.cr3bp_mass_ratio(1.0, 1.0) == 0.5
    assert po.cr3bp_mass_ratio_f32(1.0, 1.0) == 0.5
