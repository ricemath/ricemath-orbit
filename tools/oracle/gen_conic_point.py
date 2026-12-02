"""Generate conic-point O/S/X references without calling the crate."""
from __future__ import annotations

import argparse
import importlib.util
import pathlib
import platform

import mpmath as mp
import numpy as np
import scipy

ROOT = pathlib.Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location(
    "formulas", pathlib.Path(__file__).with_name("formulas.py"))
assert SPEC is not None
assert SPEC.loader is not None
FORMULAS = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(FORMULAS)
NAMES = ("flight_path_angle", "radius_at_true", "speed_at_true", "true_at_radius")


def oracle(kind: int, a: list) -> mp.mpf:
    """Evaluate the four scalar definitions at 60 digits."""
    if kind == 0:
        e, nu = a[:2]
        return mp.atan2(e * mp.sin(nu), 1 + e * mp.cos(nu))
    p, e, nu, mu = a
    if kind == 3:
        return mp.acos((p / nu - 1) / e)
    d = 1 + e * mp.cos(nu)
    return p / d if kind == 1 else mp.sqrt(mu / p) * mp.hypot(d, e * mp.sin(nu))


def state_check(kind: int, a: list, expected: mp.mpf) -> None:
    """Verify the value through a rotated classical Cartesian state, route S."""
    p, e, nu, mu = ([mp.mpf(3), *a[:2], mp.mpf(7)] if kind == 0 else a)
    if kind == 3:
        nu = expected
    el = dict(zip(("p", "e", "i", "raan", "argp", "nu"),
                  (p, e, mp.mpf("0.4"), mp.mpf("0.7"), mp.mpf("0.2"), nu), strict=True))
    state = FORMULAS.o_classical_to_state(el, mu)
    r = [state[k] for k in ("r_x", "r_y", "r_z")]
    v = [state[k] for k in ("v_x", "v_y", "v_z")]
    if kind == 3:
        el["nu"] = mp.mpf(0)
        peri = FORMULAS.o_classical_to_state(el, mu)
        axis = [peri[k] for k in ("r_x", "r_y", "r_z")]
        check = mp.atan2(FORMULAS.norm(FORMULAS.cross(axis, r)), FORMULAS.dot(axis, r))
        assert abs(FORMULAS.norm(r) - a[2]) <= mp.mpf("1e-40") * a[2]
    else:
        check = (mp.atan2(FORMULAS.dot(r, v), FORMULAS.norm(FORMULAS.cross(r, v)))
                 if kind == 0 else FORMULAS.norm(r if kind == 1 else v))
    assert abs(check - expected) <= mp.mpf("1e-40") * max(1, abs(expected))


def crosscheck(kind: int, a: list) -> float:
    """Compute route X independently with numpy float64."""
    p, e, nu, mu = map(float, a)
    if kind == 0:
        return float(np.arctan2(p * np.sin(e), 1 + p * np.cos(e)))
    if kind == 3:
        return float(np.arccos((p / nu - 1) / e))
    d = 1 + e * np.cos(nu)
    return float(p / d if kind == 1 else np.sqrt(mu / p) * np.hypot(d, e * np.sin(nu)))


def row(kind: int, a: list) -> str:
    """Compute a condition scale by central differences, and verify O against S."""
    o = oracle(kind, a)
    state_check(kind, a, o)
    scale = abs(o)
    for index, arg in enumerate(a[:2] if kind == 0 else a[:3] if kind != 2 else a):
        step = mp.mpf("1e-20") * max(1, abs(arg))
        lo, hi = list(a), list(a)
        lo[index] -= step
        hi[index] += step
        scale += abs(arg * (oracle(kind, hi) - oracle(kind, lo)) / (2 * step))
    x = crosscheck(kind, a)
    xtext = str(x) if np.isfinite(x) and abs(mp.mpf(x) - o) <= mp.mpf("1e-6") * scale else "-"
    return "\t".join([NAMES[kind], "-", *map(str, a), "-", mp.nstr(o, 65),
                      mp.nstr(scale, 65), "32", xtext])


def errors() -> list[str]:
    """Generate domain and nonfinite error inputs; these are not oracle values."""
    cases = [
        [("-1 0 0 0", "e"), ("0 nan 0 0", "nu"), ("2 3 0 0", "NoValue")],
        [("0 0 0 0", "p"), ("1 -1 0 0", "e"), ("1 0 nan 0", "nu"),
         ("1 2 3 0", "NoValue")],
        [("0 0 0 1", "p"), ("1 -1 0 1", "e"), ("1 0 nan 1", "nu"),
         ("1 0 0 0", "mu"), ("1 2 3 1", "NoValue")],
        [("0 1 1 0", "p"), ("1 -1 1 0", "e"), ("1 1 0 0", "r"),
         ("1 0 1 0", "NoValue"), ("1 0.5 0.1 0", "NoValue")],
    ]
    return ["\t".join([name, "-", *args.split(), error, "-", "-", "-", "-"])
            for name, cases_for_name in zip(NAMES, cases, strict=True)
            for args, error in cases_for_name]


def generate(date: str, *, single: bool) -> None:
    """Round inputs to the target type before evaluating the independent routes."""
    output = [f"# gen_conic_point.py version 1; date {date}",
              (f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
              f"numpy {np.__version__}; scipy {scipy.__version__}"),
              "# O/S: 60 digits; S: classical Cartesian state norms and dot/cross angles",
              "# X: numpy float64; absent if farther than 1e-6 scale from O",
              "# bound: abs(y-o) <= k eps scale; k=32; eps=2^-52 (f64), 2^-23 (f32)",
              "# C13: scale=abs(o)+sum abs(a_i do/da_i); central differences at 1e-20",
              "# Inputs rounded before O; scale-zero rows require exact output",
              "function variant a1 a2 a3 a4 error o scale k x".replace(" ", "\t")]
    for kind in range(4):
        for e_text in (("1e-10", "0.01", "0.4", "1", "1.2", "5") if kind == 3 else
                       ("0", "1e-10", "0.4", "1", "1.2", "5")):
            e = mp.mpf(e_text)
            limit = mp.pi if e <= 1 else mp.acos(-1 / e)
            factors = ("0.05", "0.3", "0.6", "0.9", "0.999") if kind == 3 else (
                "-0.99", "-0.4", "0", "0.5", "0.999")
            for index, factor in enumerate(factors):
                p, nu, mu = mp.mpf(1 + 1700 * index), limit * mp.mpf(factor), mp.mpf("398600.4418")
                a = ([e, nu, mp.mpf(0), mp.mpf(0)] if kind == 0 else
                     [p, e, p / (1 + e * mp.cos(nu)) if kind == 3 else nu, mu])
                rounded = [mp.mpf(float(np.float32(float(v))) if single else float(v)) for v in a]
                output.append(row(kind, rounded))
    output.extend(errors())
    path = ROOT / "tests/data" / ("conic_point_f32.tsv" if single else "conic_point.tsv")
    path.write_text("\n".join(output) + "\n", encoding="utf-8")


def main() -> None:
    """Generate both fixture files with an explicit reproducible date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    mp.mp.dps = 60
    generate(args.date, single=False)
    generate(args.date, single=True)


if __name__ == "__main__":
    main()
