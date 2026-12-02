"""Generate equinoctial longitude references without calling the Rust crate."""

from __future__ import annotations

import argparse
import pathlib
import platform
from typing import TYPE_CHECKING

import mpmath as mp
import numpy as np
import scipy

if TYPE_CHECKING:
    from collections.abc import Callable, Iterator

ROOT = pathlib.Path(__file__).resolve().parents[2]
FUNCTIONS = (
    "mean_longitude_from_true",
    "eccentric_longitude_from_mean",
    "true_longitude_from_mean",
)
K = 64


def wrap(x: mp.mpf) -> mp.mpf:
    """Reduce a longitude into [0, 2 pi)."""
    return x % (2 * mp.pi)


def gap(x: mp.mpf) -> mp.mpf:
    """Signed shortest angular difference."""
    return (x + mp.pi) % (2 * mp.pi) - mp.pi


def root(residual: Callable[[mp.mpf], mp.mpf], low: mp.mpf, high: mp.mpf) -> mp.mpf:
    """Solve a monotone equation with mpmath at 60 digits."""
    return mp.findroot(residual, (low, high), solver="illinois", tol=mp.mpf("1e-57"))


def oracle(function: str, args: list[mp.mpf]) -> mp.mpf:
    """Route O: the equinoctial equation and longitude half-angle identities."""
    f, g, angle = args
    s = mp.sqrt(1 - f * f - g * g)
    e = mp.hypot(f, g)
    angle = wrap(angle)
    if function == FUNCTIONS[0]:
        big_f = angle + 2 * mp.atan2(
            g * mp.cos(angle) - f * mp.sin(angle),
            1 + s + f * mp.cos(angle) + g * mp.sin(angle),
        )
        return wrap(big_f - f * mp.sin(big_f) + g * mp.cos(big_f))
    if not e:
        return angle
    big_f = root(lambda x: x - f * mp.sin(x) + g * mp.cos(x) - angle, angle - e, angle + e)
    if function == FUNCTIONS[1]:
        return wrap(big_f)
    return wrap(big_f + 2 * mp.atan2(
        f * mp.sin(big_f) - g * mp.cos(big_f),
        1 + s - f * mp.cos(big_f) - g * mp.sin(big_f),
    ))


def classical(function: str, args: list[mp.mpf]) -> mp.mpf:
    """Route X: independent classical E, nu and M chain at 60 digits."""
    f, g, angle = args
    e, lp = mp.hypot(f, g), mp.atan2(g, f)
    if function == FUNCTIONS[0]:
        nu = angle - lp
        eccentric = 2 * mp.atan2(mp.sqrt(1 - e) * mp.sin(nu / 2),
                                 mp.sqrt(1 + e) * mp.cos(nu / 2))
        return wrap(eccentric - e * mp.sin(eccentric) + lp)
    mean = gap(angle - lp)
    eccentric = mean if not e else root(lambda x: x - e * mp.sin(x) - mean, mean - e, mean + e)
    if function == FUNCTIONS[1]:
        return wrap(eccentric + lp)
    nu = 2 * mp.atan2(mp.sqrt(1 + e) * mp.sin(eccentric / 2),
                     mp.sqrt(1 - e) * mp.cos(eccentric / 2))
    return wrap(nu + lp)


def cases() -> Iterator[tuple[str, tuple, str]]:
    """All quadrants, circular and small eccentricity limits, turns, and invalid inputs."""
    for function in FUNCTIONS:
        for e in (0, 1e-12, 0.01, 0.3, 0.7, 0.95):
            for lp, angle in ((0.2, 0.4), (2.1, 2.8), (3.8, 4.7), (5.5, 5.9)):
                yield function, (e * float(mp.cos(lp)), e * float(mp.sin(lp)), angle), "-"
        for f, g, angle in ((0, 0, 0), (0.95, 0, 0), (0.95, 0, 1e-12),
                            (0, -0.95, -9.0), (-0.7, 0, 20.0), (0, 0, -0.0),
                            (1e-12, 1e-12, 0), (1e-12, 1e-12, 1e-12)):
            yield function, (f, g, angle), "-"
        angle_name = "true_longitude" if function == FUNCTIONS[0] else "mean_longitude"
        for index, name in enumerate(("f", "g", angle_name)):
            for bad in (float("nan"), float("inf"), -float("inf")):
                args = [0.2, 0.3, 0.4]
                args[index] = bad
                yield function, tuple(args), name
        for f, g in ((1, 0), (0, -1), (0.8, 0.8), (1e30, 1e30)):
            yield function, (f, g, 0.4), "e"


def reference(function: str, args: list[float]) -> list[str]:
    """Condition scale from central differences of route O, independently of Rust."""
    numbers = [mp.mpf(a) for a in args]
    value = oracle(function, numbers)
    scale = abs(value)
    for index, a in enumerate(numbers):
        if not a:
            continue
        step = abs(a) * mp.mpf("1e-22")
        low, high = numbers.copy(), numbers.copy()
        low[index], high[index] = a - step, a + step
        scale += abs(a * gap(oracle(function, high) - oracle(function, low)) / (2 * step))
    cross = classical(function, numbers)
    assert abs(gap(cross - value)) <= mp.mpf("1e-50") * (1 + scale)
    return [mp.nstr(value, 65), mp.nstr(scale, 65), str(K), mp.nstr(cross, 65)]


def generate(date: str, dtype: type, name: str) -> None:
    """Round inputs to the target type before calculating references."""
    lines = [
        "# generator: tools/oracle/gen_equinoctial_longitude.py version 1",
        (f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
         f"numpy {np.__version__}; scipy {scipy.__version__}"),
        f"# date: {date}; precision: 60 digits; route O: equinoctial equation, mpmath findroot",
        "# route X: classical anomaly chain at 60 digits; route P: Rust round trips",
        "# bound: abs(wrapped(y-o)) <= k eps scale; eps = 2^-52 (f64), 2^-23 (f32)",
        "# scale = abs(o) + sum abs(ai * do/dai); k = 64; error = InvalidInput argument name",
        "# function\tf\tg\tangle\terror\to\tscale\tk\tx",
    ]
    for function, raw, error in cases():
        args = [float(dtype(a)) for a in raw]
        tail = reference(function, args) if error == "-" else ["0", "0", str(K), "0"]
        lines.append("\t".join([function, *(repr(a) for a in args), error, *tail]))
    output = ROOT / "tests" / "data" / name
    output.write_text("\n".join(lines) + "\n", encoding="utf-8")


def main() -> None:
    """Write both data files for the specified date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    mp.mp.dps = 60
    generate(args.date, np.float64, "equinoctial_longitude.tsv")
    generate(args.date, np.float32, "equinoctial_longitude_f32.tsv")


if __name__ == "__main__":
    main()
