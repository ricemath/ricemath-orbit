"""Generate independent Delaunay reference rows; no crate code is called."""

import argparse
import pathlib
import platform

import mpmath as mp
import numpy as np
import scipy
from scipy.optimize import brentq

ROOT = pathlib.Path(__file__).resolve().parents[2]
FIELDS = (("big_l", "big_g", "big_h", "l", "g", "h"), ("p", "e", "i", "raan", "argp", "nu"))


def forward(a, math=mp):
    """Evaluate the elliptic action definitions and Kepler mean anomaly."""
    p, e, inc, node, peri, nu, mu = a
    big_g = math.sqrt(mu * p)
    beta = e / (1 + math.sqrt(1 - e * e))
    eccentric = nu - 2 * math.atan2(beta * math.sin(nu), 1 + beta * math.cos(nu))
    return (big_g / math.sqrt(1 - e * e), big_g, big_g * math.cos(inc),
            eccentric - e * math.sin(eccentric), peri, node)


def inverse(a):
    """Solve the defining elliptic equation by high precision bisection."""
    big_l, big_g, big_h, mean, peri, node, mu = a
    e = mp.sqrt(1 - (big_g / big_l) ** 2)
    lo, hi = mean - e, mean + e
    for _ in range(210):
        mid = (lo + hi) / 2
        if mid - e * mp.sin(mid) < mean:
            lo = mid
        else:
            hi = mid
    eccentric = (lo + hi) / 2
    beta = e / (1 + mp.sqrt(1 - e * e))
    nu = eccentric + 2 * mp.atan2(beta * mp.sin(eccentric), 1 - beta * mp.cos(eccentric))
    return (big_g**2 / mu, e, mp.acos(big_h / big_g), node, peri, nu)


def numpy_inverse(a):
    """Evaluate float64 textbook forms with an independent scalar root solver."""
    big_l, big_g, big_h, mean, peri, node, mu = a
    e = np.sqrt(1 - (big_g / big_l) ** 2)
    eccentric = mean if e == 0 else brentq(lambda x: x - e * np.sin(x) - mean, mean-e, mean+e)
    beta = e / (1 + np.sqrt(1 - e * e))
    nu = eccentric + 2 * np.arctan2(beta * np.sin(eccentric), 1 - beta * np.cos(eccentric))
    return (big_g**2 / mu, e, np.arccos(big_h / big_g), node, peri, nu)


def valid(a, direction):
    """Identify the real domain for finite differences at circular and plane limits."""
    if direction == 0:
        return a[0] > 0 and 0 <= a[1] < 1 and 0 <= a[2] <= mp.pi and a[6] > 0
    return a[0] >= a[1] > 0 and abs(a[2]) <= a[1] and a[6] > 0


def condition(a, direction, oracle):
    """Compute C13 scales with central differences, one-sided at domain boundaries."""
    function = forward if direction == 0 else inverse
    scales = [abs(y) for y in oracle]
    for index, arg in enumerate(a):
        step = mp.mpf("1e-20") * max(1, abs(arg))
        lower, upper = list(a), list(a)
        lower[index] -= step
        upper[index] += step
        left = function(lower) if valid(lower, direction) else oracle
        right = function(upper) if valid(upper, direction) else oracle
        width = step * (int(valid(lower, direction)) + int(valid(upper, direction)))
        if width:
            scales = [s + abs(arg * (r - l) / width) for s, l, r in zip(scales, left, right, strict=True)]
    return [max(s, mp.mpf("1e-60")) for s in scales]


def rows(a, direction):
    """Return six oracle rows, including condition scales and float64 checks."""
    function = forward if direction == 0 else inverse
    oracle = function(a)
    scales = condition(a, direction, oracle)
    floats = [float(v) for v in a]
    # numpy uses arctan2 rather than the mpmath spelling.
    check = numpy_forward(floats) if direction == 0 else numpy_inverse(floats)
    name = ("classical_to_delaunay", "delaunay_to_classical")[direction]
    result = []
    for field, o, scale, x in zip(FIELDS[direction], oracle, scales, check, strict=True):
        check_text = mp.nstr(float(x), 18) if abs(mp.mpf(float(x)) - o) <= mp.mpf("1e-6") * scale else "-"
        result.append("\t".join([name, field, *map(str, a), "-", mp.nstr(o, 65),
                                  mp.nstr(scale, 65), "64", check_text]))
    return result


def numpy_forward(a):
    """Evaluate float64 closed forms without the high precision implementation."""
    p, e, inc, node, peri, nu, mu = a
    eccentric = np.arctan2(np.sqrt(1 - e*e) * np.sin(nu), e + np.cos(nu))
    eccentric += 2 * np.pi * np.rint((nu - eccentric) / (2 * np.pi))
    big_l = np.sqrt(mu * p / (1 - e*e))
    big_g = np.sqrt(mu * p)
    return big_l, big_g, big_g * np.cos(inc), eccentric - e * np.sin(eccentric), peri, node


def cases():
    """Yield forty ellipses covering circular, eccentric, prograde and retrograde cases."""
    for index in range(40):
        yield [mp.mpf(v) for v in (str(1 + index * 157), str(index * 0.99 / 39),
                                  str(index * 3 / 39), "0.7", "1.2",
                                  str(-5.9 + index * 11.8 / 39),
                                  "1" if index % 2 == 0 else "398600.4418")]


def error_rows():
    """Generate named errors for nonelliptic or inconsistent actions."""
    for e in ("1", "1.2"):
        yield "\t".join(["classical_to_delaunay", "-", "1", e, "0", "0", "0", "0", "1", "e", "-", "-", "-", "-"])
    for values, name in ((("1", "2", "0"), "big_g"), (("1", "1", "2"), "big_h"),
                         (("1", "1", "-2"), "big_h")):
        yield "\t".join(["delaunay_to_classical", "-", *values, "0", "0", "0", "1", name, "-", "-", "-", "-"])


def generate(date, single):
    """Write references at rounded inputs and verify route S before writing."""
    header = ["# gen_delaunay.py version 1; date " + date,
              f"# Python {platform.python_version()}; mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}",
              "# O/S: 60 digits; S: high precision round trip; X: numpy float64 and scipy brentq",
              "# bound: abs(y-o) <= 64 eps scale; C13 condition by differences at 1e-20",
              "# differences are one-sided at real-domain boundaries; x absent when farther than 1e-6 scale",
              "# eps = 2^-23 for f32, 2^-52 for f64; inputs rounded before oracle evaluation",
              "function variant a1 a2 a3 a4 a5 a6 a7 error o scale k x".replace(" ", "\t")]
    output = list(header)
    for a in cases():
        actions = forward(a)
        back = inverse([*actions, a[6]])
        if any(abs(x-y) > mp.mpf("1e-28") * max(1, abs(x)) for x, y in zip(a[:6], back, strict=True)):
            msg = "route S round trip failed"
            raise ArithmeticError(msg)
        for direction, inputs in enumerate((a, [*actions, a[6]])):
            rounded = [mp.mpf(float(np.float32(float(v))) if single else float(v)) for v in inputs]
            output.extend(rows(rounded, direction))
    output.extend(error_rows())
    path = ROOT / "tests" / "data" / ("delaunay_f32.tsv" if single else "delaunay.tsv")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(output) + "\n", encoding="utf-8")


def main():
    """Generate the f64 and f32 files for an explicit reproducible date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    mp.mp.dps = 60
    generate(args.date, single=False)
    generate(args.date, single=True)


if __name__ == "__main__":
    main()
