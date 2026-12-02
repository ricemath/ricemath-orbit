"""Generate independent time-of-flight references on any conic; never call the Rust crate."""

from __future__ import annotations

import argparse
import pathlib
import platform
from typing import TYPE_CHECKING

import mpmath as mp
import numpy as np
import scipy
from scipy import optimize

if TYPE_CHECKING:
    from collections.abc import Callable, Iterator

type Scalar = mp.mpf | np.float64 | float

ROOT = pathlib.Path(__file__).resolve().parents[2]
MU = 398600.4418
K = 64
NAMES = {
    "time_of_flight": ("p", "e", "nu1", "nu2", "mu"),
    "true_at_time": ("p", "e", "nu0", "dt", "mu"),
}


class MpBackend:
    """Route O: mpmath at the working precision."""

    pi = staticmethod(lambda: mp.pi)
    sqrt = staticmethod(mp.sqrt)
    sin = staticmethod(mp.sin)
    cos = staticmethod(mp.cos)
    tan = staticmethod(mp.tan)
    atan = staticmethod(mp.atan)
    atan2 = staticmethod(mp.atan2)
    atanh = staticmethod(mp.atanh)
    sinh = staticmethod(mp.sinh)
    tanh = staticmethod(mp.tanh)
    asinh = staticmethod(mp.asinh)
    floor = staticmethod(mp.floor)
    num = staticmethod(mp.mpf)

    @staticmethod
    def root(f: Callable[[Scalar], Scalar], low: Scalar, high: Scalar) -> Scalar:
        """Bracketed root at high precision."""
        return mp.findroot(f, (low, high), solver="illinois", tol=mp.mpf("1e-55"), verify=False)


class NpBackend:
    """Route X: numpy float64 and a scipy bracketed root."""

    pi = staticmethod(lambda: np.pi)
    sqrt = staticmethod(np.sqrt)
    sin = staticmethod(np.sin)
    cos = staticmethod(np.cos)
    tan = staticmethod(np.tan)
    atan = staticmethod(np.arctan)
    atan2 = staticmethod(np.arctan2)
    atanh = staticmethod(np.arctanh)
    sinh = staticmethod(np.sinh)
    tanh = staticmethod(np.tanh)
    asinh = staticmethod(np.arcsinh)
    floor = staticmethod(np.floor)
    num = staticmethod(np.float64)

    @staticmethod
    def root(f: Callable[[Scalar], Scalar], low: Scalar, high: Scalar) -> Scalar:
        """Bracketed root in float64."""
        return optimize.brentq(f, float(low), float(high), xtol=1e-15, rtol=4 * np.finfo(float).eps)


def motion(m: type, p: Scalar, e: Scalar, mu: Scalar) -> Scalar:
    """Mean motion of the conic."""
    if e < 1:
        return m.sqrt(mu * ((1 - e) * (1 + e)) ** 3 / p**3)
    if e == 1:
        return 2 * m.sqrt(mu / p**3)
    return m.sqrt(mu * ((e - 1) * (e + 1)) ** 3 / p**3)


def mean_of_true(m: type, e: Scalar, nu: Scalar) -> Scalar:
    """Mean anomaly from the true anomaly (Barker's for the parabola)."""
    if e < 1:
        big_e = 2 * m.atan2(m.sqrt(1 - e) * m.sin(nu / 2), m.sqrt(1 + e) * m.cos(nu / 2))
        return big_e - e * m.sin(big_e)
    d = m.tan(nu / 2)
    if e == 1:
        return d + d**3 / 3
    h = 2 * m.atanh(m.sqrt((e - 1) / (e + 1)) * d)
    return e * m.sinh(h) - h


def true_of_mean(m: type, e: Scalar, mean: Scalar) -> Scalar:
    """Return true anomaly in [-pi, pi) from the mean anomaly."""
    two_pi = 2 * m.pi()
    if e < 1:
        reduced = mean - two_pi * m.floor(mean / two_pi)
        big_e = m.root(lambda x: x - e * m.sin(x) - reduced, 0, two_pi)
        nu = 2 * m.atan2(m.sqrt(1 + e) * m.sin(big_e / 2), m.sqrt(1 - e) * m.cos(big_e / 2))
    elif e == 1:
        nu = 2 * m.atan(2 * m.sinh(m.asinh(3 * mean / 2) / 3))
    else:
        size = abs(mean)
        high = m.num(1)
        while e * m.sinh(high) - high < size:
            high *= 2
        h = m.root(lambda x: e * m.sinh(x) - x - size, 0, high)
        h = h if mean >= 0 else -h
        nu = 2 * m.atan(m.sqrt((e + 1) / (e - 1)) * m.tanh(h / 2))
    return nu - 2 * m.pi() * m.floor((nu + m.pi()) / (2 * m.pi()))


def evaluate(function: str, args: list, m: type) -> Scalar:
    """Evaluate closed forms of both functions in one backend."""
    p, e, a, b, mu = (m.num(x) for x in args)
    n = motion(m, p, e, mu)
    if function == "true_at_time":
        return true_of_mean(m, e, mean_of_true(m, e, a) + n * b)
    t = (mean_of_true(m, e, b) - mean_of_true(m, e, a)) / n
    if e < 1:
        period = 2 * m.pi() / n
        return t - period * m.floor(t / period)
    return t


def wrapped(function: str, delta: Scalar) -> Scalar:
    """Wrap an angle difference to [-pi, pi]; leave a time unchanged."""
    if function == "true_at_time":
        return delta - 2 * mp.pi * mp.floor((delta + mp.pi) / (2 * mp.pi))
    return delta


def quadrature(args: list) -> mp.mpf:
    """Route S: time as the integral of r^2 / h over the true anomaly."""
    p, e, nu1, nu2, mu = (mp.mpf(x) for x in args)
    h = mp.sqrt(mu * p)

    def rate(nu: mp.mpf) -> mp.mpf:
        return (p / (1 + e * mp.cos(nu))) ** 2 / h

    steps = [nu1 + (nu2 - nu1) * i / 8 for i in range(9)]
    t = mp.quad(rate, steps)
    if e < 1:
        period = 2 * mp.pi / motion(MpBackend, p, e, mu)
        return t - period * mp.floor(t / period)
    return t


def cases() -> Iterator[tuple]:
    """Forty physical rows per function, then error rows."""
    eccentricities = (0, 1e-8, 0.3, 0.7, 0.99, 1, 1.01, 1.5, 2, 3)
    plain = ((-2.5, 1.0), (0.5, 2.9), (3.0, -1.0), (-0.4, 0.2))
    turns = ((-3.0, 3.0), (0.3, 7.5), (2.0, -2.2), (0.0, 1.0))
    for i, e in enumerate(eccentricities):
        p = (7000, 1, 20000)[i % 3]
        if e <= 1:
            pairs = turns if e < 1 and i % 2 else plain
        else:
            limit = float(mp.acos(-1 / mp.mpf(e)))
            pairs = ((-0.8 * limit, 0.5 * limit), (0.1 * limit, 0.9 * limit),
                     (0.6 * limit, -0.3 * limit), (0.0, 0.95 * limit))
        for a, b in pairs:
            yield "time_of_flight", (p, e, a, b, MU), "-"
        n = float(motion(mp, mp.mpf(p), mp.mpf(e), mp.mpf(MU)))
        scale = (2 * np.pi / n) if e < 1 else (1 / n)
        if e < 1:
            times = (0.31, 1.7, -0.45, 3.65)
        elif e == 1:
            times = (-1.2, 0.5, 2.0, 5.0)
        else:
            times = (-1.5, 0.6, 2.5, 4.0)
        for (a, _), f in zip(pairs, times, strict=True):
            yield "true_at_time", (p, e, a, f * scale, MU), "-"
    yield from error_cases()


def error_cases() -> Iterator[tuple]:
    """Invalid arguments, and angles beyond the asymptote."""
    nan, inf = float("nan"), float("inf")
    bad = {"p": (-1, 0, nan, inf), "e": (-1, nan, inf), "mu": (-1, 0, nan, inf)}
    for function, names in NAMES.items():
        base = [7000, 0.5, 0.3, 0.2, MU]
        for index, name in enumerate(names):
            for value in bad.get(name, (nan, inf)):
                args = list(base)
                args[index] = value
                yield function, tuple(args), name
        for e, nu in ((1, 3.5), (2, 2.5), (3, 3.0), (1.5, -2.5)):
            args = (7000, e, nu, 0.2, MU)
            yield "time_of_flight", args, "NoValue"
            yield "time_of_flight", (7000, e, 0.2, nu, MU), "NoValue"
            yield "true_at_time", args, "NoValue"


def reference(function: str, args: list) -> list[str]:
    """Route O, its condition scale, and route X, at 60 digits."""
    numbers = [mp.mpf(float(a)) for a in args]
    oracle = evaluate(function, numbers, MpBackend)
    if function == "time_of_flight":
        check = quadrature(numbers)
        assert abs(check - oracle) <= mp.mpf("1e-25") * (abs(oracle) + 1), args
    scale = abs(oracle)
    for index, a in enumerate(numbers):
        if a == 0:
            continue
        step = abs(a) * mp.mpf("1e-20")
        lower, upper = numbers.copy(), numbers.copy()
        lower[index], upper[index] = a - step, a + step
        delta = wrapped(
            function, evaluate(function, upper, MpBackend) - evaluate(function, lower, MpBackend)
        )
        scale += abs(a * delta / (2 * step))
    cross = evaluate(function, [float(a) for a in args], NpBackend)
    gap = wrapped(function, mp.mpf(float(cross)) - oracle)
    cross_text = repr(float(cross)) if abs(gap) <= mp.mpf("1e-6") * scale else "-"
    return [mp.nstr(oracle, 65), mp.nstr(scale, 65), str(K), cross_text]


def generate(date: str, dtype: type[np.float32 | np.float64], name: str) -> None:
    """Round inputs first, then calculate references for those exact inputs."""
    lines = [
        "# generator: tools/oracle/gen_time_of_flight.py version 1",
        (
            f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
            f"numpy {np.__version__}; scipy {scipy.__version__}"
        ),
        f"# date: {date}; route O: closed forms at 60 digits; route S: mpmath.quad of r^2/h",
        f"# route X: numpy float64; bound: abs(y-o) <= {K} eps scale (an angle: modulo 2 pi)",
        "# scale = abs(o) + sum abs(ai * do/dai); the error column is an argument name or NoValue",
        "# function\tvariant\ta1\ta2\ta3\ta4\ta5\terror\to\tscale\tk\tx",
    ]
    for function, raw, error in cases():
        args = [float(dtype(a)) for a in raw]
        tail = reference(function, args) if error == "-" else ["0", "0", str(K), "0"]
        lines.append("\t".join([function, "-", *(repr(a) for a in args), error, *tail]))
    output = ROOT / "tests" / "data" / name
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text("\n".join(lines) + "\n", encoding="utf-8")


def main() -> None:
    """Write the f64 and f32 files for an explicitly supplied date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    mp.mp.dps = 60
    generate(args.date, np.float64, "time_of_flight.tsv")
    generate(args.date, np.float32, "time_of_flight_f32.tsv")


if __name__ == "__main__":
    main()
