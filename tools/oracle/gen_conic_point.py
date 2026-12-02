"""Generate conic-point O/S/X references without calling the crate."""
from __future__ import annotations

import importlib.metadata
import importlib.util
import pathlib
import platform

import numpy as np

ROOT = pathlib.Path(__file__).resolve().parents[2]
MODULES = {}
for name in ("formulas", "gen_delaunay"):
    spec = importlib.util.spec_from_file_location(
        name, pathlib.Path(__file__).with_name(f"{name}.py"))
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    MODULES[name] = module
FORMULAS = MODULES["formulas"]
mp = FORMULAS.mp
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


def generate(date: str, *, single: bool) -> None:
    """Round inputs to the target type before evaluating the independent routes."""
    output = [f"# gen_conic_point.py version 1; date {date}",
              (f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
              f"numpy {np.__version__}; scipy {importlib.metadata.version('scipy')}"),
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
                e = mp.mpf(e_text)
                p, nu, mu = mp.mpf(1 + 1700 * index), limit * mp.mpf(factor), mp.mpf("398600.4418")
                a = ([e, nu, mp.mpf(0), mp.mpf(0)] if kind == 0 else
                     [p, e, p / (1 + e * mp.cos(nu)) if kind == 3 else nu, mu])
                rounded = [mp.mpf(float(np.float32(float(v))) if single else float(v)) for v in a]
                a = rounded
                o = oracle(kind, a)
                p, e, nu, mu = ([mp.mpf(3), *a[:2], mp.mpf(7)] if kind == 0 else a)
                if kind == 3:
                    nu = o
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
                assert abs(check - o) <= mp.mpf("1e-40") * max(1, abs(o))
                scale = abs(o)
                for index, arg in enumerate(a[:2] if kind == 0 else a[:3] if kind != 2 else a):
                    step = mp.mpf("1e-20") * max(1, abs(arg))
                    lo, hi = a.copy(), a.copy()
                    lo[index] -= step
                    hi[index] += step
                    scale += abs(arg * (oracle(kind, hi) - oracle(kind, lo)) / (2 * step))
                p, e, nu, mu = map(float, a)
                if kind == 0:
                    x = float(np.arctan2(p * np.sin(e), 1 + p * np.cos(e)))
                elif kind == 3:
                    x = float(np.arccos((p / nu - 1) / e))
                else:
                    d = 1 + e * np.cos(nu)
                    x = float(p / d if kind == 1 else np.sqrt(mu / p) * np.hypot(d, e * np.sin(nu)))
                xtext = str(x) if np.isfinite(x) and abs(mp.mpf(x) - o) <= mp.mpf("1e-6") * scale else "-"
                output.append("\t".join([NAMES[kind], "-", *map(str, a), "-", mp.nstr(o, 65),
                                         mp.nstr(scale, 65), "32", xtext]))
    error_cases = (
        (("-1 0 0 0", "e"), ("0 nan 0 0", "nu"), ("2 3 0 0", "NoValue")),
        (("0 0 0 0", "p"), ("1 -1 0 0", "e"), ("1 0 nan 0", "nu"),
         ("1 2 3 0", "NoValue")),
        (("0 0 0 1", "p"), ("1 -1 0 1", "e"), ("1 0 nan 1", "nu"),
         ("1 0 0 0", "mu"), ("1 2 3 1", "NoValue")),
        (("0 1 1 0", "p"), ("1 -1 1 0", "e"), ("1 1 0 0", "r"),
         ("1 0 1 0", "NoValue"), ("1 0.5 0.1 0", "NoValue")),
    )
    for name, cases in zip(NAMES, error_cases, strict=True):
        for args, error in cases:
            output.append("\t".join([name, "-", *args.split(), error, "-", "-", "-", "-"]))
    path = ROOT / "tests/data" / ("conic_point_f32.tsv" if single else "conic_point.tsv")
    path.write_text("\n".join(output) + "\n", encoding="utf-8")


if __name__ == "__main__":
    # Reuse the established date argument and dual-precision generator driver.
    driver = MODULES["gen_delaunay"]
    driver.__doc__ = __doc__
    driver.generate = generate
    driver.main()
