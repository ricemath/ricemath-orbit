"""Generate references for relative motion and low thrust; never call the Rust crate.

Route O: mpmath at 60 digits from the equations of the task text (Clohessy-Wiltshire
solution, Edelbaum, Oberth, ground track). The Clohessy-Wiltshire reference is also checked
against a series solution of the differential equations (a fixed-step Runge-Kutta in
mpmath), which shares no code with the closed form.
"""

from __future__ import annotations

import argparse
import pathlib
import platform
from typing import Any

import mpmath as mp

ROOT = pathlib.Path(__file__).resolve().parents[2]
Num = Any  # mpmath numbers have no static type
Mat = Any
MU = 398600.4418
OMEGA = 7.2921159e-5
mp.mp.dps = 60


def phi(n: Num, t: Num) -> Mat:
    """Return the cached transition matrix (keys are the exact mpf values)."""
    key = (str(n), str(t), mp.mp.dps)
    if key not in _CACHE:
        _CACHE[key] = _phi(n, t)
    return _CACHE[key]


_CACHE: dict = {}


def _phi(n: Num, t: Num) -> Mat:
    """Return the 6 by 6 state transition matrix from the closed-form solution."""
    c, s, nt = mp.cos(n * t), mp.sin(n * t), n * t
    m = mp.zeros(6, 6)
    m[0, :] = mp.matrix([[4 - 3 * c, 0, 0, s / n, 2 * (1 - c) / n, 0]])
    m[1, :] = mp.matrix(
        [[6 * (s - nt), 1, 0, -2 * (1 - c) / n, (4 * s - 3 * nt) / n, 0]]
    )
    m[2, :] = mp.matrix([[0, 0, c, 0, 0, s / n]])
    m[3, :] = mp.matrix([[3 * n * s, 0, 0, c, 2 * s, 0]])
    m[4, :] = mp.matrix([[6 * n * (c - 1), 0, 0, -2 * s, 4 * c - 3, 0]])
    m[5, :] = mp.matrix([[0, 0, -n * s, 0, 0, c]])
    return m


def ode_check(n: Num, t: Num, state: list[Num]) -> list[Num]:
    """Integrate x'' = 3 n^2 x + 2 n y', y'' = -2 n x', z'' = -n^2 z with fixed-step RK4."""

    def rhs(y: list[Num]) -> list[Num]:
        x, _, z, vx, vy, vz = y
        return [vx, vy, vz, 3 * n * n * x + 2 * n * vy, -2 * n * vx, -n * n * z]

    steps = 4000
    h = t / steps
    y = state.copy()
    for _ in range(steps):
        k1 = rhs(y)
        k2 = rhs([a + h / 2 * b for a, b in zip(y, k1, strict=True)])
        k3 = rhs([a + h / 2 * b for a, b in zip(y, k2, strict=True)])
        k4 = rhs([a + h * b for a, b in zip(y, k3, strict=True)])
        y = [
            a + h / 6 * (b + 2 * c + 2 * d + e)
            for a, b, c, d, e in zip(y, k1, k2, k3, k4, strict=True)
        ]
    return y


def edelbaum_arg(di: Num) -> Num:
    """Return the argument of the Edelbaum cosine, pi di / 2."""
    return mp.pi * di / 2


def _ev_phi(variant: str, a: list[Num]) -> Num:
    return phi(a[0], a[1])[int(variant[0]), int(variant[1])]


def _ev_prop(variant: str, a: list[Num]) -> Num:
    out = phi(a[0], a[1]) * mp.matrix(a[2:8])
    return out[int(variant)]


def _ev_two(variant: str, a: list[Num]) -> Num:
    m = phi(a[0], a[1])
    r0, v0 = mp.matrix(a[2:5]), mp.matrix(a[5:8])
    v_plus = mp.lu_solve(m[0:3, 3:6], -(m[0:3, 0:3] * r0))
    v_minus = m[3:6, 0:3] * r0 + m[3:6, 3:6] * v_plus
    k = int(variant[3])
    return (v_plus - v0)[k] if variant[:3] == "dv1" else -v_minus[k]


def _ev_edelbaum(_variant: str, a: list[Num]) -> Num:
    v0, vf, di = a[:3]
    return mp.sqrt(v0**2 - 2 * v0 * vf * mp.cos(edelbaum_arg(di)) + vf**2)


def _ev_yaw(_variant: str, a: list[Num]) -> Num:
    v0, vf, di = a[:3]
    return mp.atan2(mp.sin(edelbaum_arg(di)), v0 / vf - mp.cos(edelbaum_arg(di)))


def _ev_oberth(_variant: str, a: list[Num]) -> Num:
    v_inf, dv, rp, mu = a[:4]
    escape2 = 2 * mu / rp
    radicand = (mp.sqrt(v_inf**2 + escape2) + dv) ** 2 - escape2
    return mp.mpf(0) if abs(radicand) < mp.mpf("1e-45") else mp.sqrt(radicand)


def _ev_repeat(_variant: str, a: list[Num]) -> Num:
    revs, days, omega, mu = a[:4]
    period = 2 * mp.pi * days / (omega * revs)
    return (mu * (period / (2 * mp.pi)) ** 2) ** (mp.mpf(1) / 3)


EVALUATORS: dict[str, Any] = {
    "cw_state_transition": _ev_phi,
    "cw_propagate": _ev_prop,
    "cw_two_impulse": _ev_two,
    "hill_drift_per_orbit": lambda _v, a: -3 * mp.pi * a[0],
    "hill_drift_rate": lambda _v, a: -mp.mpf(3) / 2 * a[0] * a[1],
    "edelbaum_delta_v": _ev_edelbaum,
    "edelbaum_start_yaw": _ev_yaw,
    "constant_acceleration_time": lambda _v, a: a[0] / a[1],
    "oberth_excess_speed": _ev_oberth,
    "ground_track_shift": lambda _v, a: -a[1] * a[0],
    "repeat_ground_track_semi_major_axis": _ev_repeat,
}


def evaluate(function: str, variant: str, a: list[Num]) -> Num:
    """Evaluate one output of one function from its defining equations."""
    if function not in EVALUATORS:
        msg = f"unknown function {function}"
        raise ValueError(msg)
    return EVALUATORS[function](variant, a)


N0 = 0.00113
INF, NAN = float("inf"), float("nan")
STATES = (
    (100.0, -250.0, 40.0, 0.2, -0.1, 0.05),
    (-500.0, 20.0, -10.0, 0.0, 0.3, 0.0),
    (0.0, 1000.0, 0.0, 0.0, 0.0, 0.0),
    (50.0, 50.0, 50.0, -0.5, 0.5, -0.5),
)
Row = tuple[str, str, tuple, str]


def _with(args: tuple | list, index: int, bad: float) -> tuple:
    out = list(args)
    out[index] = bad
    return tuple(out)


def _value_cw() -> list[Row]:
    rows: list[Row] = []
    for n, t in (
        (N0, 1700.0),
        (0.001, 600.0),
        (0.0011, 3000.0),
        (0.0012, 5400.0),
        (1.0, 2.5),
    ):
        rows.extend(
            ("cw_state_transition", f"{i}{j}", (n, t), "-")
            for i in range(6)
            for j in range(6)
        )
    for n, t in (
        (N0, 1700.0),
        (0.001, 4000.0),
        (0.0012, 90.0),
        (N0, -1700.0),
        (N0, 0.0),
    ):
        rows.extend(
            ("cw_propagate", str(k), (n, t, *st), "-")
            for st in STATES
            for k in range(6)
        )
    for n, tof in (
        (N0, 1700.0),
        (0.001, 2000.0),
        (0.0011, 2700.0),
        (0.0012, 4000.0),
        (0.001, 9000.0),
    ):
        rows.extend(
            ("cw_two_impulse", f"{w}{k}", (n, tof, *st), "-")
            for st in STATES
            for w in ("dv1", "dv2")
            for k in range(3)
        )
    return rows


def _value_other() -> list[Row]:
    rows: list[Row] = [
        ("hill_drift_per_orbit", "-", (da,), "-") for da in (-10.0, 0.0, 1.5, 200.0)
    ]
    rows += [
        ("hill_drift_rate", "-", (n, da), "-")
        for n, da in ((N0, 5.0), (0.0011, -20.0), (1e-3, 0.0))
    ]
    edel = (
        (7.726, 3.0747, 0.4974188368183839), (7.726, 3.0747, 0.0), (7.726, 3.0747, 2.0),
        (7.0, 7.0, 0.3), (7.0, 7.0, 1e-9), (3.0, 7.7, 1.0), (5.0, 4.9, 1.9),
    )  # fmt: skip
    for args in edel:
        rows.extend(
            (f, "-", args, "-") for f in ("edelbaum_delta_v", "edelbaum_start_yaw")
        )
    rows += [
        ("constant_acceleration_time", "-", x, "-")
        for x in ((5.95097410826, 1e-4), (0.0, 1e-3), (3.0, 2e-5))
    ]
    obe = (
        (0.0, 1.0, 7000.0),
        (2.0, 0.5, 6678.0),
        (5.0, 3.0, 42164.0),
        (0.0, 0.0, 7000.0),
        (1.0, -0.04, 7000.0),
    )
    rows += [("oberth_excess_speed", "-", (*x, MU), "-") for x in obe]
    rows += [
        ("ground_track_shift", "-", x, "-")
        for x in ((5400.0, OMEGA), (86164.0, OMEGA), (1.0, 0.0), (6000.0, -OMEGA))
    ]
    rows += [
        ("repeat_ground_track_semi_major_axis", "-", (r, d, OMEGA, MU), "-")
        for r, d in ((15, 1), (14, 1), (29, 2), (1, 1), (233, 16))
    ]
    return rows


def _bad_cw() -> list[Row]:
    rows: list[Row] = []
    base = {"cw_state_transition": (N0, 100.0), "cw_propagate": (N0, 100.0, *STATES[0])}
    for function, args in base.items():
        variant = "0" if function == "cw_propagate" else "00"
        for index, name in ((0, "n"), (1, "t")):
            bads = (0.0, -1.0, NAN, INF) if name == "n" else (NAN, INF)
            rows.extend((function, variant, _with(args, index, bad), name) for bad in bads)
        rows.extend(
            (function, variant, _with(args, k, bad), ("r0", "v0")[(k - 2) // 3])
            for k in range(2, len(args))
            for bad in (NAN, INF)
        )
    return rows


def _bad_two() -> list[Row]:
    two = (N0, 1700.0, *STATES[0])
    rows: list[Row] = [
        ("cw_two_impulse", "dv10", _with(two, i, bad), name)
        for i, name in ((0, "n"), (1, "tof"))
        for bad in (0.0, -1.0, NAN, INF)
    ]
    rows += [
        ("cw_two_impulse", "dv10", _with(two, k, NAN), ("r0", "v0")[(k - 2) // 3])
        for k in range(2, 8)
    ]
    # Singular position blocks: n t = pi (z), n t = 2 pi (plane and z), a root of the
    # plane determinant.
    root = mp.findroot(lambda x: 8 * (1 - mp.cos(x)) - 3 * x * mp.sin(x), 8.0)
    for n, tof in ((1.0, mp.pi), (1.0, 2 * mp.pi), (0.5, 4 * mp.pi), (1.0, root)):
        rows.append(("cw_two_impulse", "dv10", (n, float(tof), *STATES[0]), "!"))
    return rows


def _bad_other() -> list[Row]:
    rows: list[Row] = [("hill_drift_per_orbit", "-", (b,), "da") for b in (NAN, INF)]
    rows += [("hill_drift_rate", "-", (b, 1.0), "n") for b in (0.0, -1.0, NAN)]
    rows.append(("hill_drift_rate", "-", (N0, NAN), "da"))
    edel = ("edelbaum_delta_v", "edelbaum_start_yaw")
    for index, name in ((0, "v0"), (1, "vf")):
        for bad in (0.0, -1.0, NAN, INF):
            rows.extend(
                (f, "-", _with((7.726, 3.0747, 0.5), index, bad), name) for f in edel
            )
    for bad in (-0.001, 2.001, NAN, INF):
        rows.extend((f, "-", (7.726, 3.0747, bad), "di") for f in edel)
    rows += [
        ("constant_acceleration_time", "-", (b, 1e-3), "dv") for b in (-1.0, NAN, INF)
    ]
    rows += [
        ("constant_acceleration_time", "-", (1.0, b), "a")
        for b in (0.0, -1.0, NAN, INF)
    ]
    return rows


def _bad_orbit() -> list[Row]:
    rows: list[Row] = []
    for index, name in ((0, "v_inf"), (1, "dv"), (2, "rp"), (3, "mu")):
        rows.extend(
            (
                "oberth_excess_speed",
                "-",
                _with((1.0, 0.5, 7000.0, MU), index, bad),
                name,
            )
            for bad in ((NAN, INF) if index < 2 else (0.0, -1.0, NAN, INF))
        )
    rows.extend(
        (
            ("oberth_excess_speed", "-", (-1.0, 0.5, 7000.0, MU), "v_inf"),
            ("oberth_excess_speed", "-", (0.0, -2.0, 7000.0, MU), "!"),
        )
    )
    rows += [
        ("ground_track_shift", "-", (b, OMEGA), "period") for b in (0.0, -1.0, NAN, INF)
    ]
    rows += [("ground_track_shift", "-", (5400.0, b), "omega") for b in (NAN, INF)]
    for index, name in ((0, "revs"), (1, "days"), (2, "omega"), (3, "mu")):
        for bad in (0, -1.0, NAN, INF) if index >= 2 else (0,):
            rows.append(
                (
                    "repeat_ground_track_semi_major_axis",
                    "-",
                    _with((15, 1, OMEGA, MU), index, bad),
                    name,
                )
            )
    return rows


def cases() -> list[Row]:
    """All (function, variant, args, error) rows; error "-" is a value, "!" a NoValue error."""
    return (
        _value_cw()
        + _value_other()
        + _bad_cw()
        + _bad_two()
        + _bad_other()
        + _bad_orbit()
    )


def number(value: float) -> str:
    return str(value) if isinstance(value, int) else repr(value)


def reference(function: str, variant: str, args: tuple) -> tuple[str, str]:
    """Route O value and its condition scale (the value plus the sum of |a_i da_i|)."""
    numbers = [mp.mpf(a) for a in args]
    oracle = evaluate(function, variant, numbers)
    scale = abs(oracle)
    for index, a in enumerate(numbers):
        if a == 0 or function == "repeat_ground_track_semi_major_axis" and index < 2:
            continue
        step = abs(a) * mp.mpf("1e-20")
        low, high = numbers.copy(), numbers.copy()
        low[index], high[index] = a - step, a + step
        derivative = (
            evaluate(function, variant, high) - evaluate(function, variant, low)
        ) / (2 * step)
        scale += abs(a * derivative)
    return str(mp.nstr(oracle, 65)), str(mp.nstr(scale, 65))


def check_against_integration() -> None:
    """Assert that the closed form matches the integrated equations to 1e-12 relative."""
    n, t = mp.mpf("0.00113"), mp.mpf(1700)
    state = [mp.mpf(v) for v in ("100", "-250", "40", "0.2", "-0.1", "0.05")]
    closed = phi(n, t) * mp.matrix(state)
    integrated = ode_check(n, t, state)
    for k in range(6):
        assert abs(closed[k] - integrated[k]) <= mp.mpf("1e-12") * (
            1 + abs(closed[k])
        ), k


def generate(out: pathlib.Path) -> None:
    check_against_integration()
    import mpmath

    lines = [
        "# generator: tools/oracle/gen_relative.py 1 route O mpmath 60 digits",
        f"# python {platform.python_version()} mpmath {mpmath.__version__}",
        "# k: allowed error in units of eps * scale; error: argument name, ! for NoValue, - for a value",
        "function\tvariant\ta1\ta2\ta3\ta4\ta5\ta6\ta7\ta8\terror\toracle\tscale\tk",
    ]
    for function, variant, args, error in cases():
        fields = [number(a) for a in args] + ["-"] * (8 - len(args))
        if error == "-":
            oracle, scale = reference(function, variant, args)
            k = "64"
        else:
            oracle, scale, k = "-", "-", "-"
        lines.append("\t".join([function, variant, *fields, error, oracle, scale, k]))
    out.write_text("\n".join(lines) + "\n", encoding="utf-8")


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--out", default=str(ROOT / "tests" / "data" / "relative.tsv"))
    generate(pathlib.Path(parser.parse_args().out))


if __name__ == "__main__":
    main()
