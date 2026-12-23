"""Derivatives at 50 digits for the `_u` functions of the anomaly, j2 and kepler modules.

The formulas come from the specifications in spec/ (not from the Rust derivatives). Each
derivative is a numerical derivative at 50 digits (mpmath.diff) of the formula, with a root
search at 50 digits for a solved equation. Output: tests/data/uncertain_reference.tsv, columns
`function`, `slot`, `inputs` (comma separated), `value`, `derivative`.

Run: python3 -I tools/oracle/uncertain_reference.py > tests/data/uncertain_reference.tsv
"""

import sys
from collections.abc import Callable
from typing import Any

from mpmath import acos, atan, atanh, cos, diff, findroot, mp, mpf, nstr, sin, sinh, sqrt, tan, tanh

mp.dps = 50

Num = Any
Formula = Callable[..., Num]


def true_from_eccentric(x: Num, e: Num) -> Num:
    """Return the true anomaly from the eccentric anomaly."""
    return 2 * atan(sqrt((1 + e) / (1 - e)) * tan(x / 2))


def eccentric_from_true(nu: Num, e: Num) -> Num:
    """Eccentric anomaly from the true anomaly."""
    return 2 * atan(sqrt((1 - e) / (1 + e)) * tan(nu / 2))


def mean_from_eccentric(x: Num, e: Num) -> Num:
    """Mean anomaly from the eccentric anomaly (Kepler's equation)."""
    return x - e * sin(x)


def true_from_hyperbolic(h: Num, e: Num) -> Num:
    """Return the true anomaly from the hyperbolic anomaly."""
    return 2 * atan(sqrt((e + 1) / (e - 1)) * tanh(h / 2))


def hyperbolic_from_true(nu: Num, e: Num) -> Num:
    """Hyperbolic anomaly from the true anomaly."""
    return 2 * atanh(sqrt((e - 1) / (e + 1)) * tan(nu / 2))


def mean_from_hyperbolic(h: Num, e: Num) -> Num:
    """Mean anomaly from the hyperbolic anomaly."""
    return e * sinh(h) - h


def eccentric_from_mean(m: Num, e: Num) -> Num:
    """Root of Kepler's equation at 50 digits."""
    return findroot(lambda x: x - e * sin(x) - m, m + e * sin(m) / (1 - e * cos(m)))


def hyperbolic_from_mean(m: Num, e: Num) -> Num:
    """Root of the hyperbolic Kepler equation at 50 digits."""
    return findroot(lambda x: e * sinh(x) - x - m, m / (e - 1) if abs(m) < 1 else m / e)


def true_from_parabolic_mean(m: Num) -> Num:
    """Return the true anomaly from the parabolic mean anomaly."""
    d = findroot(lambda x: x + x**3 / 3 - m, m)
    return 2 * atan(d)


def parabolic_mean_from_true(nu: Num) -> Num:
    """Parabolic mean anomaly from the true anomaly."""
    d = tan(nu / 2)
    return d * (1 + d * d / 3)


def j2_factors(*v: Num) -> tuple[Num, Num, Num]:
    """Mean motion, the J2 factor k and eta, from (a, e, mu, j2, r)."""
    a, e, mu, j2, r = v
    n = sqrt(mu / a) / a
    p = a * (1 - e) * (1 + e)
    k = mpf(3) * n * j2 * (r / p) ** 2 / 2
    return n, k, sqrt((1 - e) * (1 + e))


def j2_rates(*v: Num) -> tuple[Num, Num, Num]:
    """Return the three secular rates from (a, e, i, mu, j2, r)."""
    a, e, i, mu, j2, r = v
    n, k, eta = j2_factors(a, e, mu, j2, r)
    c = cos(i)
    return (-k * c, k * (5 * c * c - 1) / 2, n + k * eta * (3 * c * c - 1) / 2)


def raan_dot(*v: Num) -> Num:
    """Node rate."""
    return j2_rates(*v)[0]


def argp_dot(*v: Num) -> Num:
    """Argument of periapsis rate."""
    return j2_rates(*v)[1]


def mean_dot(*v: Num) -> Num:
    """Mean anomaly rate."""
    return j2_rates(*v)[2]


def nodal_period(*v: Num) -> Num:
    """Nodal period."""
    r = j2_rates(*v)
    return 2 * mp.pi / (r[2] + r[1])


def apsidal_period(*v: Num) -> Num:
    """Apsidal period."""
    return 2 * mp.pi / abs(j2_rates(*v)[1])


def sun_synchronous_inclination(*v: Num) -> Num:
    """Inclination of a sun-synchronous orbit, from (a, e, raan, mu, j2, r)."""
    a, e, raan, mu, j2, r = v
    k = j2_factors(a, e, mu, j2, r)[1]
    return acos(-raan / k)


def sun_synchronous_semi_major_axis(*v: Num) -> Num:
    """Semi-major axis of a sun-synchronous orbit, from (e, i, raan, mu, j2, r)."""
    e, i, raan, mu, j2, r = v
    base = -mpf(3) * sqrt(mu) * j2 * r * r * cos(i) / 2 / (((1 - e) * (1 + e)) ** 2 * raan)
    return base ** (mpf(2) / 7)


J2V = ["1.3", "0.1", "0.5", "1.0", "0.001", "0.7"]
SS = ["1.3", "0.1", "-0.0001", "1.0", "0.001", "0.7"]
AX = ["0.1", "2.0", "0.001", "1.0", "0.001", "1.0"]

CASES: list[tuple[str, Formula, list[list[str]]]] = [
    ("true_from_eccentric", true_from_eccentric, [["0.5", "0.3"], ["2.5", "0.8"]]),
    ("eccentric_from_true", eccentric_from_true, [["0.5", "0.3"], ["2.5", "0.8"]]),
    ("mean_from_eccentric", mean_from_eccentric, [["0.5", "0.3"], ["2.5", "0.8"]]),
    ("true_from_hyperbolic", true_from_hyperbolic, [["0.5", "1.6"], ["1.5", "3.0"]]),
    ("hyperbolic_from_true", hyperbolic_from_true, [["0.5", "1.6"], ["0.9", "3.0"]]),
    ("mean_from_hyperbolic", mean_from_hyperbolic, [["0.5", "1.6"], ["1.5", "3.0"]]),
    (
        "eccentric_from_mean",
        eccentric_from_mean,
        [["1.0", "0.5"], ["-2.5", "0.9"], ["7.0", "0.1"]],
    ),
    ("hyperbolic_from_mean", hyperbolic_from_mean, [["1.0", "2.0"], ["-0.3", "1.5"]]),
    ("true_from_parabolic_mean", true_from_parabolic_mean, [["1.0"], ["-2.0"]]),
    ("parabolic_mean_from_true", parabolic_mean_from_true, [["1.0"], ["-2.5"]]),
    ("j2_rates:raan_dot", raan_dot, [J2V]),
    ("j2_rates:argp_dot", argp_dot, [J2V]),
    ("j2_rates:mean_anomaly_dot", mean_dot, [J2V]),
    ("nodal_period", nodal_period, [J2V]),
    ("apsidal_period", apsidal_period, [J2V]),
    ("sun_synchronous_inclination", sun_synchronous_inclination, [SS]),
    ("sun_synchronous_semi_major_axis", sun_synchronous_semi_major_axis, [AX]),
]


def main() -> None:
    """Write the table to standard output."""
    out = sys.stdout
    out.write("# function\tslot\tinputs\tvalue\tderivative\n")
    for name, f, points in CASES:
        for pt in points:
            v = [mpf(s) for s in pt]
            value = f(*v)
            for slot in range(len(v)):
                order = [0] * len(v)
                order[slot] = 1
                d = diff(f, v, tuple(order))
                row = (name, str(slot), ",".join(pt), str(nstr(value, 30)), str(nstr(d, 30)))
                out.write("\t".join(row) + "\n")


if __name__ == "__main__":
    main()
