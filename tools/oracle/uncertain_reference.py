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

from mpmath import (
    acos,
    atan,
    atanh,
    cos,
    diff,
    findroot,
    mp,
    mpf,
    nstr,
    pi,
    re,
    sin,
    sinh,
    sqrt,
    tan,
    tanh,
)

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


# ---- maneuver and stumpff (part 2): closed forms of the orbit mechanics ----------------------


def _hoh_burns(r1: Num, r2: Num, mu: Num) -> tuple[Num, Num]:
    """Burns of a Hohmann transfer: vis-viva speeds on the transfer ellipse."""
    a = (r1 + r2) / 2
    dv1 = sqrt(mu * (2 / r1 - 1 / a)) - sqrt(mu / r1)
    dv2 = sqrt(mu / r2) - sqrt(mu * (2 / r2 - 1 / a))
    return dv1, dv2


def _tof(a: Num, mu: Num) -> Num:
    return pi * sqrt(a**3 / mu)


def _bi_burns(r1: Num, rb: Num, r2: Num, mu: Num) -> tuple[Num, Num, Num, Num]:
    a1, a2 = (r1 + rb) / 2, (r2 + rb) / 2
    dv1 = sqrt(mu * (2 / r1 - 1 / a1)) - sqrt(mu / r1)
    dv2 = sqrt(mu * (2 / rb - 1 / a2)) - sqrt(mu * (2 / rb - 1 / a1))
    dv3 = sqrt(mu * (2 / r2 - 1 / a2)) - sqrt(mu / r2)
    return dv1, dv2, -dv3, _tof(a1, mu) + _tof(a2, mu)


def _phasing(r: Num, phase: Num, mu: Num) -> tuple[Num, Num]:
    revs = 2
    fraction = -phase / (2 * pi * revs)
    gap = (1 + fraction) ** (-mpf(2) / 3) - 1
    vc = sqrt(mu / r)
    dv = vc * abs(gap) / (sqrt(1 - gap) + 1)
    return dv, (2 * pi * revs - phase) * r / vc


def _c2(psi: Num) -> Num:
    return re((1 - mp.cos(sqrt(mp.mpc(psi)))) / psi)


def _c3(psi: Num) -> Num:
    s = sqrt(mp.mpc(psi))
    return re((s - mp.sin(s)) / (psi * s))


def _departure(r: Num, vinf: Num, mu: Num) -> Num:
    vc = sqrt(mu / r)
    return sqrt(vinf**2 + 2 * vc**2) - vc


HOH = [["1.0", "2.0", "1.0"], ["7.0", "3.0", "2.0"]]
BI = [["1.0", "5.0", "3.0", "1.0"], ["2.0", "9.0", "4.0", "1.5"]]
PH = [["1.0", "0.5", "1.0"], ["2.0", "-1.2", "1.5"]]
PSI = [["0.5"], ["-0.7"], ["2.5"], ["-3.0"], ["30.0"]]

MANEUVER_CASES: list[tuple[str, Formula, list[list[str]]]] = [
    ("hohmann:dv1", lambda a, b, m: _hoh_burns(a, b, m)[0], HOH),
    ("hohmann:dv2", lambda a, b, m: _hoh_burns(a, b, m)[1], HOH),
    ("hohmann:tof", lambda a, b, m: _tof((a + b) / 2, m), HOH),
    ("bielliptic:dv1", lambda *v: _bi_burns(*v)[0], BI),
    ("bielliptic:dv2", lambda *v: _bi_burns(*v)[1], BI),
    ("bielliptic:dv3", lambda *v: _bi_burns(*v)[2], BI),
    ("bielliptic:tof", lambda *v: _bi_burns(*v)[3], BI),
    ("plane_change", lambda v, a: 2 * v * sin(a / 2), [["7.0", "0.5"], ["3.0", "2.5"]]),
    (
        "combined_plane_change",
        lambda a, b, t: sqrt(a**2 + b**2 - 2 * a * b * cos(t)),
        [["7.0", "5.0", "0.5"], ["3.0", "4.0", "2.0"]],
    ),
    ("departure_delta_v", _departure, [["1.0", "0.5", "1.0"], ["3.0", "2.0", "1.5"]]),
    ("phasing:dv", lambda r, p, m: _phasing(r, p, m)[0], PH),
    ("phasing:tof", lambda r, p, m: _phasing(r, p, m)[1], PH),
    (
        "rendezvous_phase_angle",
        lambda a, b, _m: pi * (1 - ((a + b) / (2 * b)) ** (mpf(3) / 2)),
        [["1.0", "2.0", "1.0"], ["5.0", "3.0", "1.0"]],
    ),
    ("stumpff_c2", _c2, PSI),
    ("stumpff_c3", _c3, PSI),
]
CASES += MANEUVER_CASES


# ---- classical, equinoctial and propagate (part 3) --------------------------------------------


def _fpa(e: Num, nu: Num) -> Num:
    return mp.atan2(e * sin(nu), 1 + e * cos(nu))


def _speed(p: Num, e: Num, nu: Num, mu: Num) -> Num:
    return sqrt(mu / p) * sqrt((1 + e * cos(nu)) ** 2 + (e * sin(nu)) ** 2)


def _mean_long(f: Num, g: Num, lt: Num) -> Num:
    """Mean longitude from the true longitude: varpi + M(E(nu)), nu = lt - varpi."""
    e, w = sqrt(f * f + g * g), mp.atan2(g, f)
    return w + mean_from_eccentric(eccentric_from_true(lt - w, e), e)


def _ecc_long(f: Num, g: Num, lm: Num) -> Num:
    """Eccentric longitude F: F - f sin F + g cos F = lm."""
    return findroot(lambda x: x - f * sin(x) + g * cos(x) - lm, lm)


def _true_long(f: Num, g: Num, lm: Num) -> Num:
    e, w = sqrt(f * f + g * g), mp.atan2(g, f)
    return w + true_from_eccentric(_ecc_long(f, g, lm) - w, e)


def _universal(r0: Num, rv0: Num, alpha: Num, dt: Num, mu: Num) -> Num:
    """Universal anomaly: the root of the universal Kepler equation."""

    def kepler(x: Num) -> Num:
        psi = alpha * x * x
        return (
            rv0 / sqrt(mu) * x * x * _c2(psi)
            + (1 - alpha * r0) * x**3 * _c3(psi)
            + r0 * x
            - sqrt(mu) * dt
        )

    return findroot(kepler, sqrt(mu) * dt / r0)


def _delaunay(p: Num, e: Num, i: Num, nu: Num, mu: Num) -> tuple[Num, Num, Num, Num]:
    big_g = sqrt(mu * p)
    return (
        big_g / sqrt(1 - e * e),
        big_g,
        big_g * cos(i),
        mean_from_eccentric(eccentric_from_true(nu, e), e),
    )


def _dela_inv(ll: Num, g: Num, h: Num, m: Num, mu: Num) -> tuple[Num, Num, Num, Num]:
    e = sqrt(1 - (g / ll) ** 2)
    return (
        (g / sqrt(mu)) ** 2,
        e,
        acos(h / g),
        true_from_eccentric(eccentric_from_mean(m, e), e),
    )


def _dela(k: int) -> Formula:
    return lambda p, e, i, _r, _w, nu, mu: _delaunay(p, e, i, nu, mu)[k]


def _inv(k: int) -> Formula:
    return lambda ll, g, h, m, _a, _b, mu: _dela_inv(ll, g, h, m, mu)[k]


DEL = [["1.3", "0.2", "0.7", "0.5", "0.9", "1.1", "1.0"]]
INV = [["1.4", "1.2", "0.5", "0.8", "0.3", "0.6", "1.0"]]
LON = [["0.1", "0.2", "1.0"], ["0.3", "-0.2", "2.5"]]
UNI = [["1.0", "0.3", "1.0", "0.7", "1.0"], ["1.0", "0.3", "-0.4", "0.7", "1.0"]]
PART3_CASES: list[tuple[str, Formula, list[list[str]]]] = [
    ("flight_path_angle", _fpa, [["0.3", "0.4"], ["0.8", "2.0"]]),
    ("radius_at_true", lambda p, e, nu: p / (1 + e * cos(nu)), [["1.2", "0.3", "0.4"]]),
    ("speed_at_true", _speed, [["1.2", "0.3", "0.4", "2.0"]]),
    ("true_at_radius", lambda p, e, r: acos((p / r - 1) / e), [["1.0", "0.5", "1.2"]]),
    ("mean_longitude_from_true", _mean_long, LON),
    ("eccentric_longitude_from_mean", _ecc_long, LON),
    ("true_longitude_from_mean", _true_long, LON),
    ("universal_anomaly", _universal, UNI),
    ("delaunay:big_l", _dela(0), DEL),
    ("delaunay:big_g", _dela(1), DEL),
    ("delaunay:big_h", _dela(2), DEL),
    ("delaunay:l", _dela(3), DEL),
    ("delaunay_inverse:p", _inv(0), INV),
    ("delaunay_inverse:e", _inv(1), INV),
    ("delaunay_inverse:i", _inv(2), INV),
    ("delaunay_inverse:nu", _inv(3), INV),
]
CASES += PART3_CASES


# ---- classical <-> equinoctial element conversions ---------------------------------------------


def _turn(x: Num) -> Num:
    """Angle in [0, 2 pi)."""
    a = mp.atan2(sin(x), cos(x))
    return a + 2 * pi if a < 0 else a


def _c2e(k: int) -> Formula:
    def f(p: Num, e: Num, i: Num, raan: Num, argp: Num, nu: Num) -> Num:
        t = tan(i / 2)
        out = (p, e * cos(argp + raan), e * sin(argp + raan), t * cos(raan), t * sin(raan))
        return (*out, raan + argp + nu)[k]

    return f


def _e2c(k: int) -> Formula:
    def f(p: Num, f_: Num, g: Num, h: Num, k_: Num, lon: Num) -> Num:
        raan = _turn(mp.atan2(k_, h))
        lp = mp.atan2(g, f_)
        nu = mp.atan2(sin(lon - lp), cos(lon - lp))
        out = (p, sqrt(f_ * f_ + g * g), 2 * atan(sqrt(h * h + k_ * k_)), raan)
        return (*out, _turn(lp - raan), nu)[k]

    return f


C2E = [["1.2", "0.3", "0.9", "0.5", "1.1", "0.7"], ["2.0", "0.05", "2.4", "5.0", "0.3", "-0.6"]]
E2C = [["1.2", "0.1", "0.2", "0.3", "0.4", "1.0"], ["2.0", "-0.2", "0.1", "-0.5", "0.2", "2.0"]]
ELEMENT_CASES: list[tuple[str, Formula, list[list[str]]]] = [
    (f"classical_to_equinoctial:{n}", _c2e(k), C2E) for k, n in enumerate("pfghkl")
] + [
    (f"equinoctial_to_classical:{n}", _e2c(k), E2C)
    for k, n in enumerate(["p", "e", "i", "raan", "argp", "nu"])
]
CASES += ELEMENT_CASES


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
