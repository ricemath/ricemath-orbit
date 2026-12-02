"""Generate Lambert energy/time bounds from independent 60-digit relations."""

from __future__ import annotations

import argparse
import platform
import sys
from functools import partial
from importlib.metadata import version
from pathlib import Path
from typing import TYPE_CHECKING

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import formulas as fm
from formulas import mp

if TYPE_CHECKING:
    from collections.abc import Callable

ROOT = Path(__file__).resolve().parents[2]
COLUMNS = "function\tvariant\tr1\tr2\ttof\tmu\tdirection\trevs\tbranch\terror\to\tscale\tk\tx"


def defining(args: list[mp.mpf], *, prograde: bool) -> list[mp.mpf]:
    """Route O: Lagrange minimum energy and Euler parabolic time."""
    r1, r2, mu = args[:3], args[3:6], args[6]
    n1, n2 = fm.norm(r1), fm.norm(r2)
    chord = fm.norm([b - a for a, b in zip(r1, r2, strict=True)])
    s = (n1 + n2 + chord) / 2
    cr = fm.cross(r1, r2)
    theta = mp.atan2(fm.norm(cr), fm.dot(r1, r2))
    sign = 1 if (cr[2] >= 0) == prograde else -1
    difference = 2 * n1 * n2 * mp.cos(theta / 2)**2 / (n1 + n2 + chord)
    beta = sign * 2 * mp.asin(mp.sqrt(difference / s))
    return [s / 2, mp.sqrt(s**3 / (8 * mu)) * (mp.pi - beta + mp.sin(beta)),
            mp.sqrt(2 / mu) * (s**mp.mpf("1.5") - sign * difference**mp.mpf("1.5")) / 3]


def universal(args: list[mp.mpf], *, prograde: bool) -> list[mp.mpf]:
    """Route X: stationary a(psi), and time at psi=0, with 60-digit arithmetic."""
    n1, n2, a = fm.lambert_parts(args[:3], args[3:6], prograde=prograde)

    def axis(psi: mp.mpf) -> mp.mpf:
        c2, c3 = fm.o_stumpff(psi, 2), fm.o_stumpff(psi, 3)
        y = n1 + n2 + a * (psi * c3 - 1) / mp.sqrt(c2)
        return y / (c2 * psi)

    minimum = mp.findroot(partial(mp.diff, axis),
                          (mp.mpf("1e-25"), 4 * mp.pi**2 - mp.mpf("1e-25")),
                          solver="bisect", tol=mp.mpf("1e-55"), maxsteps=240)
    return [axis(minimum), fm.lambert_time(minimum, n1, n2, a, args[6]),
            fm.lambert_time(mp.mpf(0), n1, n2, a, args[6])]


def cases(dtype: Callable) -> list[tuple[list[mp.mpf], bool, str]]:
    """Cover radius ratios 0.3..5, near-zero/opposite angles, planes and directions."""
    result = []
    for index, degrees in enumerate(("0.0001", "1", "30", "60", "90", "120", "170", "179.9999")):
        angle = mp.pi * mp.mpf(degrees) / 180
        for ratio in ("0.3", "1", "5"):
            radius = mp.mpf(ratio)
            raw = [1, 0, 0, radius * mp.cos(angle),
                   radius * mp.sin(angle) * mp.mpf("0.8"),
                   radius * mp.sin(angle) * mp.mpf("0.6"), mp.mpf("1.3")]
            # Alternate the sign of z angular momentum, retaining tilted transfer planes.
            if index % 2:
                raw[4] = -raw[4]
            args = [mp.mpf(float(dtype(v))) for v in raw]
            result.extend((args, prograde, "-") for prograde in (True, False))

    # Invalid position/mu inputs and both collinear orientations.
    base = [mp.mpf(v) for v in (1, 0, 0, 0, 1, 0, 1)]
    for index, name in ((0, "r1"), (3, "r2"), (6, "mu")):
        for bad in ("nan", "inf", "-inf"):
            args = base.copy()
            args[index] = mp.mpf(bad)
            result.append((args, True, name))
    for position in (0, 3):
        args = base.copy()
        args[position:position + 3] = [mp.mpf(0)] * 3
        result.append((args, True, "r1" if position == 0 else "r2"))
    for mu in (0, -1):
        args = base.copy()
        args[6] = mp.mpf(mu)
        result.append((args, True, "mu"))
    for r2 in ((1, 0, 0), (-1, 0, 0)):
        args = base.copy()
        args[3:6] = map(mp.mpf, r2)
        result.append((args, True, "NoValue"))
    return result


def generate(dtype: Callable) -> list[str]:
    """Emit O/X references, C13 scales, and domain errors in the shared format."""
    rows = []
    fields = [("lambert_min_energy", "a_m"), ("lambert_min_energy", "t_m"),
              ("lambert_parabolic_time", "-")]
    for args, prograde, error in cases(dtype):
        # Shared geometry columns for successful references and domain errors.
        geometry = [",".join(map(str, args[:3])), ",".join(map(str, args[3:6])),
                    "0", str(args[6]), "prograde" if prograde else "retrograde", "0", "0"]
        if error != "-":
            for function, field in (fields[0], fields[2]):
                rows.append("\t".join([function, field, *geometry, error, "-", "-", "128", "-"]))
            continue
        values = defining(args, prograde=prograde)
        cross = universal(args, prograde=prograde)
        # C13: |o| plus relative-input central differences of route O.
        condition = [abs(v) for v in values]
        delta = mp.mpf("1e-20")
        for index, arg in enumerate(args):
            plus, minus = args.copy(), args.copy()
            plus[index], minus[index] = arg * (1 + delta), arg * (1 - delta)
            upper = defining(plus, prograde=prograde)
            lower = defining(minus, prograde=prograde)
            for j, (a, b) in enumerate(zip(upper, lower, strict=True)):
                condition[j] += abs((a - b) / (2 * delta))
        for (function, field), o, scale, x in zip(fields, values, condition, cross, strict=True):
            assert abs(o - x) <= mp.mpf("1e-40") * scale, (args, o, x)
            rows.append("\t".join([function, field, *geometry, "-", mp.nstr(o, 55),
                                   mp.nstr(scale, 55), "128", mp.nstr(x, 55)]))
    return rows


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    options = parser.parse_args()
    for dtype, suffix in ((float, ""), (np.float32, "_f32")):
        header = ["# gen_lambert_bounds.py version 1; date " + options.date,
                  (f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
                   f"numpy {np.__version__}; scipy {version('scipy')}"),
                  "# O: Lagrange/Euler, 60 digits; X: universal variables, 60 digits",
                  "# bound: |value-o| <= k eps scale; C13 relative-input central differences",
                  "# eps=2^-52 (f64) or 2^-23 (f32); all successful rows have X", COLUMNS]
        with mp.workdps(60):
            data = "\n".join([*header, *generate(dtype)]) + "\n"
        (ROOT / "tests" / "data" / f"lambert_bounds{suffix}.tsv").write_text(data, encoding="utf-8")

