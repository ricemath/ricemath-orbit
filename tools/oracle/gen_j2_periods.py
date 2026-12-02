"""Generate J2 period and sun-synchronous axis references; never call the Rust crate."""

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
    from types import ModuleType

ROOT = pathlib.Path(__file__).resolve().parents[2]
BODIES = {
    "earth": (398600.4418, 1.08262668e-3, 6378.137),
    "mars": (42828.375816, 1.96045e-3, 3396.19),
    "unit": (1.0, 1.0e-3, 1.0),
}
CRITICAL = math.acos(1 / math.sqrt(5))
NAN = float("nan")
INF = float("inf")


class NumpyBackend:
    """Float64 operations for route X, independent of route O arithmetic."""

    pi = np.pi
    sqrt = staticmethod(np.sqrt)
    cos = staticmethod(np.cos)
    mpf = staticmethod(np.float64)


def rates(args: list, b: ModuleType | type) -> tuple:
    """Return the J2 rates (node, periapsis, mean anomaly) of the closed forms."""
    a, e, i, mu, j2, r_eq = args
    n = b.sqrt(mu / a**3)
    p = a * (1 - e**2)
    k = b.mpf(3) / 2 * n * j2 * (r_eq / p) ** 2
    c2 = b.cos(i) ** 2
    raan = -k * b.cos(i)
    argp = k * (5 * c2 - 1) / 2
    mean = n + k * b.sqrt(1 - e**2) * (3 * c2 - 1) / 2
    return raan, argp, mean


def evaluate(function: str, args: list, b: ModuleType | type) -> object:
    """Evaluate the defining closed form of one function in one backend."""
    if function == "sun_synchronous_semi_major_axis":
        e, i, raan_dot, mu, j2, r_eq = args
        top = -b.mpf(3) / 2 * b.sqrt(mu) * j2 * r_eq**2 * b.cos(i)
        return (top / ((1 - e**2) ** 2 * raan_dot)) ** (b.mpf(2) / 7)
    _, argp, mean = rates(args, b)
    if function == "apsidal_period":
        return 2 * b.pi / abs(argp)
    return 2 * b.pi / (mean + argp)


def clamp_inclination(i: float, dtype: type) -> float:
    """Round i to the type, and step down when the rounding passes pi."""
    x = dtype(i)
    if float(x) > math.pi:
        x = np.nextafter(x, dtype(0))
    return float(x)


def cases() -> Iterator[tuple]:
    """About thirty physical cases per function, then the error cases."""
    axes = (1.02, 1.3, 2.0, 4.0, 8.0)
    eccs = (0.0, 0.1, 0.4, 0.7)
    incs = (
        0.0,
        0.3,
        1.0,
        CRITICAL - 0.01,
        CRITICAL + 0.001,
        math.pi / 2,
        1.7,
        2.0,
        2.6,
        math.pi,
    )
    for name, (mu, j2, r_eq) in BODIES.items():
        for index in range(10):
            a = axes[index % 5] * r_eq
            e = eccs[(index * 3) % 4]
            i = incs[index]
            yield "nodal_period", name, (a, e, i, mu, j2, r_eq), "-"
            yield "apsidal_period", name, (a, e, i, mu, j2, r_eq), "-"
            if i in (0.0, math.pi / 2, math.pi):
                continue
            raan = rates([mp.mpf(x) for x in (a, e, i, mu, j2, r_eq)], mp)[0]
            yield "sun_synchronous_semi_major_axis", name, (e, i, float(raan), mu, j2, r_eq), "-"
    yield from error_cases()


def error_cases() -> Iterator[tuple]:
    """Invalid arguments and arguments with no value."""
    mu, j2, r_eq = BODIES["earth"]
    period = (7000.0, 0.1, 1.0, mu, j2, r_eq)
    axis = (0.1, 1.0, -1e-6, mu, j2, r_eq)
    for function, base, names in (
        ("nodal_period", period, ("a", "e", "i", "mu", "j2", "r_eq")),
        ("apsidal_period", period, ("a", "e", "i", "mu", "j2", "r_eq")),
        (
            "sun_synchronous_semi_major_axis",
            axis,
            ("e", "i", "raan_dot", "mu", "j2", "r_eq"),
        ),
    ):
        bad = {
            "e": (-0.5, 1.0, NAN),
            "i": (-0.1, 3.2, NAN),
            "j2": (NAN, INF),
            "raan_dot": (NAN, INF),
        }
        for index, name in enumerate(names):
            for value in bad.get(name, (-1.0, 0.0, NAN, INF)):
                args = list(base)
                args[index] = value
                yield function, "earth", args, name
    yield "apsidal_period", "earth", (7000.0, 0.1, 1.0, mu, 0.0, r_eq), "NoValue"
    yield "sun_synchronous_semi_major_axis", "earth", (0.1, 1.0, 1e-6, mu, j2, r_eq), "NoValue"
    yield "sun_synchronous_semi_major_axis", "earth", (0.1, 1.0, 0.0, mu, j2, r_eq), "NoValue"
    yield "sun_synchronous_semi_major_axis", "earth", (0.1, 1.0, -1e-6, mu, 0.0, r_eq), "NoValue"


def reference(function: str, args: list[float]) -> list[str]:
    """Route O, its condition scale, and route X, with route S checked in place."""
    numbers = [mp.mpf(a) for a in args]
    oracle = evaluate(function, numbers, mp)
    if function == "sun_synchronous_semi_major_axis":
        e, i, raan_dot, mu, j2, r_eq = numbers
        back = rates([oracle, e, i, mu, j2, r_eq], mp)[0]
        if abs(back - raan_dot) > mp.mpf("1e-50") * abs(raan_dot):
            message = "route S failed"
            raise ValueError(message)
    scale = abs(oracle)
    for index, a in enumerate(numbers):
        if a == 0:
            continue
        step = abs(a) * mp.mpf("1e-20")
        lower, upper = numbers.copy(), numbers.copy()
        lower[index], upper[index] = a - step, a + step
        derivative = (
            evaluate(function, upper, mp) - evaluate(function, lower, mp)
        ) / (2 * step)
        scale += abs(a * derivative)
    cross = evaluate(function, [np.float64(a) for a in args], NumpyBackend)
    cross_text = (
        str(cross)
        if abs(mp.mpf(float(cross)) - oracle) <= mp.mpf("1e-6") * scale
        else "-"
    )
    return [mp.nstr(oracle, 65), mp.nstr(scale, 65), "32", cross_text]


def generate(date: str, dtype: type[np.float32 | np.float64], name: str) -> None:
    """Round inputs first, then calculate references for those exact inputs."""
    lines = [
        "# generator: tools/oracle/gen_j2_periods.py version 1",
        (
            f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
            f"numpy {np.__version__}; scipy {scipy.__version__}"
        ),
        (
            f"# date: {date}; route O: 60 digits; route S: a put back into the rate formula;"
            " route X: numpy float64 closed forms"
        ),
        "# bound: abs(y-o) <= k eps scale; scale = abs(o) + sum abs(ai * doi/dai); k = 32",
        "# X is omitted (-) when the textbook form exceeds 1e-6 scale, per PLAN C13",
        "# arguments: a e i mu j2 r_eq (periods); e i raan_dot mu j2 r_eq (axis)",
        "# error is - or a name",
        "# function\tvariant\ta1\ta2\ta3\ta4\ta5\ta6\terror\to\tscale\tk\tx",
    ]
    for function, variant, raw, error in cases():
        axis = function == "sun_synchronous_semi_major_axis"
        args = [
            clamp_inclination(a, dtype) if index == (1 if axis else 2) else float(dtype(a))
            for index, a in enumerate(raw)
        ]
        tail = reference(function, args) if error == "-" else ["0", "0", "32", "0"]
        lines.append(
            "\t".join([function, variant, *(str(a) for a in args), error, *tail])
        )
    output = ROOT / "tests" / "data" / name
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text("\n".join(lines) + "\n", encoding="utf-8")


def main() -> None:
    """Write the f64 and f32 files for an explicitly supplied date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    mp.mp.dps = 60
    generate(args.date, np.float64, "j2_periods.tsv")
    generate(args.date, np.float32, "j2_periods_f32.tsv")


if __name__ == "__main__":
    main()
