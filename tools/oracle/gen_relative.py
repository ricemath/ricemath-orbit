"""Generate references for relative motion and low thrust; never call the Rust crate.

Route O: mpmath at 60 digits from the equations of the task text (Clohessy-Wiltshire
solution, Edelbaum, Oberth, ground track). The Clohessy-Wiltshire reference is also checked
against a series solution of the differential equations (a fixed-step Runge-Kutta in mpmath), which shares no code
with the closed form.
"""

from __future__ import annotations

import argparse
import pathlib
import platform

import mpmath as mp

ROOT = pathlib.Path(__file__).resolve().parents[2]
MU = 398600.4418
OMEGA = 7.2921159e-5
mp.mp.dps = 60


def phi(n: mp.mpf, t: mp.mpf) -> mp.matrix:
    """Cached wrapper of the transition matrix (keys are the exact mpf values)."""
    key = (str(n), str(t), mp.mp.dps)
    if key not in _CACHE:
        _CACHE[key] = _phi(n, t)
    return _CACHE[key]


_CACHE: dict = {}


def _phi(n: mp.mpf, t: mp.mpf) -> mp.matrix:
    """The 6 by 6 state transition matrix from the closed-form solution."""
    c, s, nt = mp.cos(n * t), mp.sin(n * t), n * t
    m = mp.zeros(6, 6)
    m[0, :] = mp.matrix([[4 - 3 * c, 0, 0, s / n, 2 * (1 - c) / n, 0]])
    m[1, :] = mp.matrix([[6 * (s - nt), 1, 0, -2 * (1 - c) / n, (4 * s - 3 * nt) / n, 0]])
    m[2, :] = mp.matrix([[0, 0, c, 0, 0, s / n]])
    m[3, :] = mp.matrix([[3 * n * s, 0, 0, c, 2 * s, 0]])
    m[4, :] = mp.matrix([[6 * n * (c - 1), 0, 0, -2 * s, 4 * c - 3, 0]])
    m[5, :] = mp.matrix([[0, 0, -n * s, 0, 0, c]])
    return m


def ode_check(n: mp.mpf, t: mp.mpf, state: list[mp.mpf]) -> list[mp.mpf]:
    """Integrate x'' = 3 n^2 x + 2 n y', y'' = -2 n x', z'' = -n^2 z with fixed-step RK4."""

    def rhs(y: list[mp.mpf]) -> list[mp.mpf]:
        x, _, z, vx, vy, vz = y
        return [vx, vy, vz, 3 * n * n * x + 2 * n * vy, -2 * n * vx, -n * n * z]

    steps = 4000
    h = t / steps
    y = list(state)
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


def edelbaum_arg(di: mp.mpf) -> mp.mpf:
    return mp.pi * di / 2


def evaluate(function: str, variant: str, a: list[mp.mpf]) -> mp.mpf:
    """Evaluate one output of one function from its defining equations."""
    if function == "cw_state_transition":
        i, j = int(variant[0]), int(variant[1])
        return phi(a[0], a[1])[i, j]
    if function == "cw_propagate":
        m = phi(a[0], a[1])
        state = mp.matrix(a[2:8])
        out = m * state
        return out[int(variant)]
    if function == "cw_two_impulse":
        n, tof = a[0], a[1]
        m = phi(n, tof)
        r0, v0 = mp.matrix(a[2:5]), mp.matrix(a[5:8])
        prr, prv = m[0:3, 0:3], m[0:3, 3:6]
        pvr, pvv = m[3:6, 0:3], m[3:6, 3:6]
        v_plus = mp.lu_solve(prv, -(prr * r0))
        v_minus = pvr * r0 + pvv * v_plus
        which, k = variant[:3], int(variant[3])
        return (v_plus - v0)[k] if which == "dv1" else -v_minus[k]
    if function == "hill_drift_per_orbit":
        return -3 * mp.pi * a[0]
    if function == "hill_drift_rate":
        return -mp.mpf(3) / 2 * a[0] * a[1]
    if function == "edelbaum_delta_v":
        v0, vf, di = a[:3]
        return mp.sqrt(v0**2 - 2 * v0 * vf * mp.cos(edelbaum_arg(di)) + vf**2)
    if function == "edelbaum_start_yaw":
        v0, vf, di = a[:3]
        return mp.atan2(mp.sin(edelbaum_arg(di)), v0 / vf - mp.cos(edelbaum_arg(di)))
    if function == "constant_acceleration_time":
        return a[0] / a[1]
    if function == "oberth_excess_speed":
        v_inf, dv, rp, mu = a[:4]
        escape2 = 2 * mu / rp
        radicand = (mp.sqrt(v_inf**2 + escape2) + dv) ** 2 - escape2
        if abs(radicand) < mp.mpf("1e-45"):
            return mp.mpf(0)
        return mp.sqrt(radicand)
    if function == "ground_track_shift":
        return -a[1] * a[0]
    if function == "repeat_ground_track_semi_major_axis":
        revs, days, omega, mu = a[:4]
        period = 2 * mp.pi * days / (omega * revs)
        return (mu * (period / (2 * mp.pi)) ** 2) ** (mp.mpf(1) / 3)
    msg = f"unknown function {function}"
    raise ValueError(msg)


# (function, variant, args, error) rows. error "-" means a value, "!" a NoValue error.
def cases() -> list[tuple]:
    rows: list[tuple] = []
    n0 = 0.00113
    for n, t in ((n0, 1700.0), (0.001, 600.0), (0.0011, 3000.0), (0.0012, 5400.0), (1.0, 2.5)):
        for i in range(6):
            for j in range(6):
                rows.append(("cw_state_transition", f"{i}{j}", (n, t), "-"))
    states = (
        (100.0, -250.0, 40.0, 0.2, -0.1, 0.05),
        (-500.0, 20.0, -10.0, 0.0, 0.3, 0.0),
        (0.0, 1000.0, 0.0, 0.0, 0.0, 0.0),
        (50.0, 50.0, 50.0, -0.5, 0.5, -0.5),
    )
    for n, t in ((n0, 1700.0), (0.001, 4000.0), (0.0012, 90.0), (n0, -1700.0), (n0, 0.0)):
        for state in states:
            for k in range(6):
                rows.append(("cw_propagate", str(k), (n, t, *state), "-"))
    for n, tof in ((n0, 1700.0), (0.001, 2000.0), (0.0011, 2700.0), (0.0012, 4000.0), (0.001, 9000.0)):
        for state in states:
            for which in ("dv1", "dv2"):
                for k in range(3):
                    rows.append(("cw_two_impulse", f"{which}{k}", (n, tof, *state), "-"))
    for da in (-10.0, 0.0, 1.5, 200.0):
        rows.append(("hill_drift_per_orbit", "-", (da,), "-"))
    for n, da in ((n0, 5.0), (0.0011, -20.0), (1e-3, 0.0)):
        rows.append(("hill_drift_rate", "-", (n, da), "-"))
    for v0, vf, di in (
        (7.726, 3.0747, 0.4974188368183839),
        (7.726, 3.0747, 0.0),
        (7.726, 3.0747, 2.0),
        (7.0, 7.0, 0.3),
        (7.0, 7.0, 1e-9),
        (3.0, 7.7, 1.0),
        (5.0, 4.9, 1.9),
    ):
        rows.append(("edelbaum_delta_v", "-", (v0, vf, di), "-"))
        rows.append(("edelbaum_start_yaw", "-", (v0, vf, di), "-"))
    for dv, acc in ((5.95097410826, 1e-4), (0.0, 1e-3), (3.0, 2e-5)):
        rows.append(("constant_acceleration_time", "-", (dv, acc), "-"))
    for v_inf, dv, rp in ((0.0, 1.0, 7000.0), (2.0, 0.5, 6678.0), (5.0, 3.0, 42164.0), (0.0, 0.0, 7000.0), (1.0, -0.04, 7000.0)):
        rows.append(("oberth_excess_speed", "-", (v_inf, dv, rp, MU), "-"))
    for period, omega in ((5400.0, OMEGA), (86164.0, OMEGA), (0.0 + 1.0, 0.0), (6000.0, -OMEGA)):
        rows.append(("ground_track_shift", "-", (period, omega), "-"))
    for revs, days in ((15, 1), (14, 1), (29, 2), (1, 1), (233, 16)):
        rows.append(("repeat_ground_track_semi_major_axis", "-", (revs, days, OMEGA, MU), "-"))
    inf, nan = float("inf"), float("nan")
    base = {
        "cw_state_transition": ("n", "t", (n0, 100.0)),
        "cw_propagate": ("n", "t", (n0, 100.0, *states[0])),
    }
    for function, (nname, tname, args) in base.items():
        for index, name in ((0, nname), (1, tname)):
            for bad in (0.0, -1.0, nan, inf) if name == "n" else (nan, inf):
                bad_args = list(args)
                bad_args[index] = bad
                rows.append((function, "0" if function == "cw_propagate" else "00", tuple(bad_args), name))
        for k in range(2, len(args)):
            for bad in (nan, inf):
                bad_args = list(args)
                bad_args[k] = bad
                rows.append((function, "0" if function == "cw_propagate" else "00", tuple(bad_args), ("r0", "v0")[(k - 2) // 3]))
    two = (n0, 1700.0, *states[0])
    for index, name in ((0, "n"), (1, "tof")):
        for bad in (0.0, -1.0, nan, inf):
            args = list(two)
            args[index] = bad
            rows.append(("cw_two_impulse", "dv10", tuple(args), name))
    for k in range(2, 8):
        args = list(two)
        args[k] = nan
        rows.append(("cw_two_impulse", "dv10", tuple(args), ("r0", "v0")[(k - 2) // 3]))
    # Singular position blocks: n t = pi (z), n t = 2 pi (plane and z).
    rows.append(("cw_two_impulse", "dv10", (1.0, float(mp.pi), *states[0]), "!"))
    rows.append(("cw_two_impulse", "dv10", (1.0, float(2 * mp.pi), *states[0]), "!"))
    rows.append(("cw_two_impulse", "dv10", (0.5, float(4 * mp.pi), *states[0]), "!"))
    # Root of the plane determinant 8 (1 - cos x) - 3 x sin x, other than 0 and 2 k pi.
    root = mp.findroot(lambda x: 8 * (1 - mp.cos(x)) - 3 * x * mp.sin(x), 8.0)
    rows.append(("cw_two_impulse", "dv10", (1.0, float(root), *states[0]), "!"))
    rows.append(("hill_drift_per_orbit", "-", (nan,), "da"))
    rows.append(("hill_drift_per_orbit", "-", (inf,), "da"))
    for index, name in ((0, "n"),):
        for bad in (0.0, -1.0, nan):
            rows.append(("hill_drift_rate", "-", (bad, 1.0), name))
    rows.append(("hill_drift_rate", "-", (n0, nan), "da"))
    for index, name in ((0, "v0"), (1, "vf")):
        for bad in (0.0, -1.0, nan, inf):
            args = [7.726, 3.0747, 0.5]
            args[index] = bad
            for function in ("edelbaum_delta_v", "edelbaum_start_yaw"):
                rows.append((function, "-", tuple(args), name))
    for bad in (-0.001, 2.001, nan, inf):
        for function in ("edelbaum_delta_v", "edelbaum_start_yaw"):
            rows.append((function, "-", (7.726, 3.0747, bad), "di"))
    for bad in (-1.0, nan, inf):
        rows.append(("constant_acceleration_time", "-", (bad, 1e-3), "dv"))
    for bad in (0.0, -1.0, nan, inf):
        rows.append(("constant_acceleration_time", "-", (1.0, bad), "a"))
    for index, name in ((0, "v_inf"), (1, "dv"), (2, "rp"), (3, "mu")):
        for bad in (nan, inf) if index < 2 else (0.0, -1.0, nan, inf):
            args = [1.0, 0.5, 7000.0, MU]
            args[index] = bad
            rows.append(("oberth_excess_speed", "-", tuple(args), name))
    rows.append(("oberth_excess_speed", "-", (-1.0, 0.5, 7000.0, MU), "v_inf"))
    rows.append(("oberth_excess_speed", "-", (0.0, -2.0, 7000.0, MU), "!"))
    for bad in (0.0, -1.0, nan, inf):
        rows.append(("ground_track_shift", "-", (bad, OMEGA), "period"))
    for bad in (nan, inf):
        rows.append(("ground_track_shift", "-", (5400.0, bad), "omega"))
    for index, name in ((0, "revs"), (1, "days"), (2, "omega"), (3, "mu")):
        for bad in (0, -1.0, nan, inf) if index >= 2 else (0,):
            args = [15, 1, OMEGA, MU]
            args[index] = bad
            rows.append(("repeat_ground_track_semi_major_axis", "-", tuple(args), name))
    return rows


def number(value: float | int) -> str:
    return str(value) if isinstance(value, int) else repr(float(value))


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
        derivative = (evaluate(function, variant, high) - evaluate(function, variant, low)) / (2 * step)
        scale += abs(a * derivative)
    return mp.nstr(oracle, 65), mp.nstr(scale, 65)


def check_against_integration() -> None:
    """Assert that the closed form matches the integrated equations to 1e-12 relative."""
    n, t = mp.mpf("0.00113"), mp.mpf(1700)
    state = [mp.mpf(v) for v in ("100", "-250", "40", "0.2", "-0.1", "0.05")]
    closed = phi(n, t) * mp.matrix(state)
    integrated = ode_check(n, t, state)
    for k in range(6):
        assert abs(closed[k] - integrated[k]) <= mp.mpf("1e-12") * (1 + abs(closed[k])), k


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
