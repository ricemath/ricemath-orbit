"""Generate J2 mean-element references independently of the Rust crate."""

from __future__ import annotations

import argparse
import math
import pathlib
import platform
from typing import TYPE_CHECKING

import mpmath as mp
import numpy as np
import scipy

if TYPE_CHECKING:
    from collections.abc import Iterator

ROOT = pathlib.Path(__file__).resolve().parents[2]
FIELDS = ("p", "e", "i", "raan", "argp", "nu")
NAMES = (*FIELDS, "dt", "mu", "j2", "r_eq")


def signed(angle: mp.mpf) -> mp.mpf:
    """Reduce an angle to (-pi, pi]."""
    return angle - 2 * mp.pi * mp.ceil((angle - mp.pi) / (2 * mp.pi))


def evaluate(args: list[mp.mpf], *, bisect: bool = False) -> tuple:
    """Evaluate the rates and anomaly chain using either of two Kepler solves."""
    p, e, i, node, peri, nu, dt, mu, j2, radius = args
    a = p / (1 - e**2)
    n = mp.sqrt(mu / a**3)
    k = mp.mpf(3) / 2 * n * j2 * (radius / p) ** 2
    c = mp.cos(i)
    node_rate = -k * c
    peri_rate = k * (5 * c**2 - 1) / 2
    mean_rate = n + k * mp.sqrt(1 - e**2) * (3 * c**2 - 1) / 2
    # Keep turns in the initial anomaly conversion, as in its defining relation.
    reduced = signed(nu)
    eccentric = 2 * mp.atan2(
        mp.sqrt(1 - e) * mp.sin(reduced / 2), mp.sqrt(1 + e) * mp.cos(reduced / 2)
    )
    eccentric += nu - reduced
    mean = signed(eccentric - e * mp.sin(eccentric) + mean_rate * dt)
    if e == 0:
        root = mean
    elif bisect:
        lo, hi = -mp.pi, mp.pi
        for _ in range(220):
            middle = (lo + hi) / 2
            if middle - e * mp.sin(middle) < mean:
                lo = middle
            else:
                hi = middle
        root = (lo + hi) / 2
    else:
        root = mp.findroot(lambda x: x - e * mp.sin(x) - mean, (mean - e, mean + e))
    true = signed(
        2
        * mp.atan2(mp.sqrt(1 + e) * mp.sin(root / 2), mp.sqrt(1 - e) * mp.cos(root / 2))
    )
    return (
        p,
        e,
        i,
        (node + node_rate * dt) % (2 * mp.pi),
        (peri + peri_rate * dt) % (2 * mp.pi),
        true,
    )


def cases() -> Iterator[tuple[list[float], str]]:
    """Thirty physical inputs and domain errors for every argument."""
    for index in range(30):
        radius = 6378.137
        axis = (1.05, 1.3, 2.0, 4.0, 6.0)[index % 5] * radius
        e = (0.0, 0.1, 0.4, 0.6, 0.8)[(index // 5 + index) % 5]
        i = (0.0, 0.3, 1.0, math.pi / 2, 2.0, math.pi)[index % 6]
        periods = (-50.0, -8.25, -0.1, 0.0, 0.2, 1.3, 9.75, 50.0)[index % 8]
        period = 2 * math.pi * math.sqrt(axis**3 / 398600.4418)
        yield (
            [
                axis * (1 - e**2),
                e,
                i,
                -7.3,
                8.4,
                -0.7,
                periods * period,
                398600.4418,
                0.0 if index % 3 == 0 else 1.08262668e-3,
                radius,
            ],
            "-",
        )
    base = [2.0, 0.2, 1.0, 1.0, 2.0, 0.5, 1.0, 1.0, 0.001, 1.0]
    for index, name in enumerate(NAMES):
        bad = [float("nan"), float("inf"), -float("inf")]
        if name in ("p", "mu", "r_eq"):
            bad += [0.0, -1.0]
        elif name == "e":
            bad += [-0.1, 1.0, 1.2]
        elif name == "i":
            bad += [-0.1, 3.2]
        for value in bad:
            args = base.copy()
            args[index] = value
            yield args, name


def references(args: list[float]) -> list[list[str]]:
    """Compute O, central-difference condition scales, and independent bisection X."""
    numbers = [mp.mpf(a) for a in args]
    oracle = evaluate(numbers)
    cross = evaluate(numbers, bisect=True)
    scales = [abs(o) for o in oracle]
    for index, number in enumerate(numbers):
        if number == 0:
            continue
        step = abs(number) * mp.mpf("1e-20")
        lower, upper = numbers.copy(), numbers.copy()
        lower[index], upper[index] = number - step, number + step
        left, right = evaluate(lower), evaluate(upper)
        for field in range(6):
            scales[field] += abs(number * (right[field] - left[field]) / (2 * step))
    rows = []
    for o, scale, x in zip(oracle, scales, cross, strict=True):
        if abs(x - o) > mp.mpf("1e-50") * max(scale, mp.mpf(1)):
            message = "independent Kepler solves disagree"
            raise ValueError(message)
        rows.append([mp.nstr(o, 65), mp.nstr(scale, 65), "128", mp.nstr(x, 65)])
    return rows


def generate(date: str, dtype: type, suffix: str) -> None:
    """Round inputs before computing each reference, including f32 inclination pi."""
    lines = [
        "# generator: tools/oracle/gen_j2_propagation.py version 1",
        (
            f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
            f"numpy {np.__version__}; scipy {scipy.__version__}"
        ),
        (
            f"# date: {date}; precision: 60 digits; O: mpmath findroot; "
            "X: mpmath bisection (220 steps)"
        ),
        (
            "# bound: abs(y-o) <= k eps scale; scale = abs(o) + sum abs(ai doi/dai); "
            "k = 128 (PLAN C13)"
        ),
        "# eps: 2^-52 (f64), 2^-23 (f32); scale zero requires exact output",
        "# arguments: p e i raan argp nu dt mu j2 r_eq; variant = output field",
        "# angle rows within 1e-6 of a wrap edge are omitted (PLAN C14)",
        "# function\tvariant\tp\te\ti\traan\targp\tnu\tdt\tmu\tj2\tr_eq\terror\to\tscale\tk\tx",
    ]
    for raw, error in cases():
        args = [float(dtype(a)) for a in raw]
        if error == "-" and args[2] > math.pi:
            args[2] = float(np.nextafter(dtype(args[2]), dtype(0)))
        if error != "-":
            rows = [("nu", ["0", "0", "128", "0"])]
        else:
            rows = list(zip(FIELDS, references(args), strict=True))
        for field, tail in rows:
            if error == "-" and field in ("raan", "argp", "nu"):
                out = mp.mpf(tail[0])
                distance = (
                    min(abs(out), abs(out - 2 * mp.pi))
                    if field != "nu"
                    else abs(abs(out) - mp.pi)
                )
                if distance < mp.mpf("1e-6"):
                    continue
            lines.append(
                "\t".join(
                    [
                        "propagate_j2_secular",
                        field,
                        *(str(a) for a in args),
                        error,
                        *tail,
                    ]
                )
            )
    (ROOT / "tests" / "data" / f"j2_propagation{suffix}.tsv").write_text(
        "\n".join(lines) + "\n", encoding="utf-8"
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    with mp.workdps(60):
        generate(date, np.float64, "")
        generate(date, np.float32, "_f32")
