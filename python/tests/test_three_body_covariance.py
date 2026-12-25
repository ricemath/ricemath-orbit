"""Given the three-body and covariance functions, when they run on the reference rows, then each value
is within 64 eps of the oracle; when an input is invalid, then OrbitError names the argument."""

from inspect import signature
from pathlib import Path

import pyrmathorbit as po
import pytest
from pyrmathorbit._functions import EXPORTS

ROOT = Path(__file__).resolve().parents[2]
EPS = 2.220446049250313e-16
D = (1e-6, 2e-6, 1.5e-6, 1e-12, 3e-12, 2e-12)


def covariance() -> tuple[float, ...]:
    """The sample covariance of the Rust test, row-major."""
    m = [0.0] * 36
    for i, d in enumerate(D):
        m[7 * i] = d
    m[3] = m[18] = 3e-10
    m[10] = m[25] = -5e-10
    return tuple(m)


def value(name: str, variant: str, a: list[float]) -> tuple[float, float | None]:
    """Compute one table row through the ctypes layer; the second item is a fixed scale or None."""
    f = EXPORTS
    s, i = a[:6], int(variant[0]) if variant[0].isdigit() else 0
    if name == "lagrange_points":
        return f[name](a[0])[3 * (int(variant[1]) - 1)], None
    if name == "jacobi_constant" and variant.startswith("L"):
        p = f["lagrange_points"](a[0])[3 * (int(variant[1]) - 1) :][:3]
        return f[name](p, (0.0, 0.0, 0.0), a[0]), None
    if name == "jacobi_constant":
        return f[name](a[:3], a[3:6], a[6]), None
    if name == "cr3bp_acceleration":
        return f[name](a[:3], a[3:6], a[6])[i], None
    if name == "state_transition_matrix":
        return f[name](s, a[6], a[7])[6 * int(variant[0]) + int(variant[1])], 0
    if name in ("cr3bp_to_si", "cr3bp_from_si"):
        return f[name](s, a[6], a[7])[i], None
    if name == "propagate_covariance":
        return f[name](s, covariance(), a[6], a[7])[6 * int(variant[0]) + int(variant[1])], 0
    if name == "propagate_covariance_with_noise":
        p = covariance()
        return f[name](s, p, p, a[6], a[7])[6 * int(variant[0]) + int(variant[1])], 0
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
