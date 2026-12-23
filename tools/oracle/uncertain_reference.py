#!/usr/bin/env python3
"""Derivatives at 50 digits for the `_u` functions of the anomaly, j2 and kepler modules.

The formulas come from the specifications in spec/ (not from the Rust derivatives). Each
derivative is a numerical derivative at 50 digits (mpmath.diff) of the formula, with a root
search at 50 digits for a solved equation. Output: tests/data/uncertain_reference.tsv, columns
`function`, `slot`, `inputs` (comma separated), `value`, `derivative`.

Run: python3 -I tools/oracle/uncertain_reference.py > tests/data/uncertain_reference.tsv
"""

import sys

from mpmath import (acos, asin, atan, atanh, cos, cosh, findroot, mp, mpf, sin, sinh, sqrt,
                    tan, tanh, diff, nstr)

mp.dps = 50


def true_from_eccentric(x, e):
    return 2 * atan(sqrt((1 + e) / (1 - e)) * tan(x / 2))


def eccentric_from_true(nu, e):
    return 2 * atan(sqrt((1 - e) / (1 + e)) * tan(nu / 2))


def mean_from_eccentric(x, e):
    return x - e * sin(x)


def true_from_hyperbolic(h, e):
    return 2 * atan(sqrt((e + 1) / (e - 1)) * tanh(h / 2))


def hyperbolic_from_true(nu, e):
    return 2 * atanh(sqrt((e - 1) / (e + 1)) * tan(nu / 2))


def mean_from_hyperbolic(h, e):
    return e * sinh(h) - h


def eccentric_from_mean(m, e):
    return findroot(lambda x: x - e * sin(x) - m, m + e * sin(m) / (1 - e * cos(m)))


def hyperbolic_from_mean(m, e):
    return findroot(lambda x: e * sinh(x) - x - m, m / (e - 1) if abs(m) < 1 else m / e)


def true_from_parabolic_mean(m):
    d = findroot(lambda x: x + x**3 / 3 - m, m)
    return 2 * atan(d)


def parabolic_mean_from_true(nu):
    d = tan(nu / 2)
    return d * (1 + d * d / 3)


def j2_factors(a, e, mu, j2, r):
    n = sqrt(mu / a) / a
    p = a * (1 - e) * (1 + e)
    k = mpf(3) * n * j2 * (r / p) ** 2 / 2
    return n, k, sqrt((1 - e) * (1 + e))


def j2_rates(a, e, i, mu, j2, r):
    n, k, eta = j2_factors(a, e, mu, j2, r)
    c = cos(i)
    return (-k * c, k * (5 * c * c - 1) / 2, n + k * eta * (3 * c * c - 1) / 2)


def raan_dot(*v):
    return j2_rates(*v)[0]


def argp_dot(*v):
    return j2_rates(*v)[1]


def mean_dot(*v):
    return j2_rates(*v)[2]


def nodal_period(*v):
    r = j2_rates(*v)
    return 2 * mp.pi / (r[2] + r[1])


def apsidal_period(*v):
    return 2 * mp.pi / abs(j2_rates(*v)[1])


def sun_synchronous_inclination(a, e, raan, mu, j2, r):
    k = j2_factors(a, e, mu, j2, r)[1]
    return acos(-raan / k)


def sun_synchronous_semi_major_axis(e, i, raan, mu, j2, r):
    base = -mpf(3) * sqrt(mu) * j2 * r * r * cos(i) / 2 / (((1 - e) * (1 + e)) ** 2 * raan)
    return base ** (mpf(2) / 7)


J2V = ["1.3", "0.1", "0.5", "1.0", "0.001", "0.7"]
SS = ["1.3", "0.1", "-0.0001", "1.0", "0.001", "0.7"]
AX = ["0.1", "2.0", "0.001", "1.0", "0.001", "1.0"]

CASES = [
    ("true_from_eccentric", true_from_eccentric, [["0.5", "0.3"], ["2.5", "0.8"]]),
    ("eccentric_from_true", eccentric_from_true, [["0.5", "0.3"], ["2.5", "0.8"]]),
    ("mean_from_eccentric", mean_from_eccentric, [["0.5", "0.3"], ["2.5", "0.8"]]),
    ("true_from_hyperbolic", true_from_hyperbolic, [["0.5", "1.6"], ["1.5", "3.0"]]),
    ("hyperbolic_from_true", hyperbolic_from_true, [["0.5", "1.6"], ["0.9", "3.0"]]),
    ("mean_from_hyperbolic", mean_from_hyperbolic, [["0.5", "1.6"], ["1.5", "3.0"]]),
    ("eccentric_from_mean", eccentric_from_mean, [["1.0", "0.5"], ["-2.5", "0.9"], ["7.0", "0.1"]]),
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


def main():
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
                out.write("%s\t%d\t%s\t%s\t%s\n" % (name, slot, ",".join(pt), nstr(value, 30),
                                                    nstr(d, 30)))


if __name__ == "__main__":
    main()
