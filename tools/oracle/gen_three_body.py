"""Generate references for the three-body and covariance functions; never call the Rust crate.

Route O: mpmath at 60 digits. The Lagrange points are roots of the x-axis acceleration found
by a bracketed secant search in x (not in the distance from the near body). The state
transition matrix is the central difference (step 1e-20, 60 digits) of an independent
universal-variable propagation written here; its error is about 1e-40.
"""

from __future__ import annotations

import math
import pathlib
import platform
import sys
from typing import Any

import mpmath as mp

ROOT = pathlib.Path(__file__).resolve().parents[2]
Num = Any  # mpmath numbers have no static type
M_EARTH_MOON = "0.01215058560962404"


def r12(r: list[Num], m: Num) -> tuple[Num, Num]:
    """Distances to body 1 and body 2."""
    r1 = mp.sqrt((r[0] + m) ** 2 + r[1] ** 2 + r[2] ** 2)
    r2 = mp.sqrt((r[0] - 1 + m) ** 2 + r[1] ** 2 + r[2] ** 2)
    return r1, r2


def acceleration(r: list[Num], v: list[Num], m: Num) -> list[Num]:
    """CR3BP acceleration."""
    r1, r2 = r12(r, m)
    k1, k2 = (1 - m) / r1**3, m / r2**3
    return [
        2 * v[1] + r[0] - k1 * (r[0] + m) - k2 * (r[0] - 1 + m),
        -2 * v[0] + r[1] * (1 - k1 - k2),
        -r[2] * (k1 + k2),
    ]


def jacobi(r: list[Num], v: list[Num], m: Num) -> Num:
    """Jacobi constant without the m(1-m) term."""
    r1, r2 = r12(r, m)
    return r[0] ** 2 + r[1] ** 2 + 2 * (1 - m) / r1 + 2 * m / r2 - sum(c * c for c in v)


def collinear(m: Num, which: int) -> Num:
    """Return x of L1, L2 or L3 by a bracketed search on ax = 0 (x axis)."""

    def f(x: Num) -> Num:
        return acceleration([x, 0, 0], [0, 0, 0], m)[0]

    d = mp.cbrt(m / 3)
    if which == 1:
        lo, hi = 1 - m - 2 * d, 1 - m - d / 2
        lo, hi = max(lo, -m + mp.mpf("1e-30")), min(hi, 1 - m - mp.mpf("1e-30"))
    elif which == 2:
        lo, hi = 1 - m + d / 2, 1 - m + 2 * d
    else:
        lo, hi = -m - mp.mpf(1), -m - mp.mpf("0.5")
    return mp.findroot(
        f, (lo, hi), solver="illinois", tol=mp.mpf("1e-55"), maxsteps=500
    )


def lagrange(m: Num) -> list[list[Num]]:
    """Return the five points."""
    h = mp.sqrt(3) / 2
    return [
        [collinear(m, 1), 0, 0],
        [collinear(m, 2), 0, 0],
        [collinear(m, 3), 0, 0],
        [mp.mpf(1) / 2 - m, h, 0],
        [mp.mpf(1) / 2 - m, -h, 0],
    ]


def stumpff(z: Num) -> tuple[Num, Num]:
    """c2 and c3 (closed forms, no series)."""
    if z == 0:
        return mp.mpf(1) / 2, mp.mpf(1) / 6
    if z > 0:
        s = mp.sqrt(z)
        return (1 - mp.cos(s)) / z, (s - mp.sin(s)) / (s * z)
    s = mp.sqrt(-z)
    return (mp.cosh(s) - 1) / -z, (mp.sinh(s) - s) / (s * -z)


def propagate(state: list[Num], dt: Num, mu: Num) -> list[Num]:
    """Two-body propagation by the universal variable with a bracketed root search."""
    r, v = state[:3], state[3:]
    r0 = mp.sqrt(sum(c * c for c in r))
    rv = sum(a * b for a, b in zip(r, v, strict=True))
    alpha = 2 / r0 - sum(c * c for c in v) / mu
    sq = mp.sqrt(mu)

    def big_f(chi: Num) -> Num:
        c2, c3 = stumpff(alpha * chi * chi)
        return (
            rv / sq * chi**2 * c2 + (1 - alpha * r0) * chi**3 * c3 + r0 * chi - sq * dt
        )

    if dt == 0:
        return state.copy()
    lo, hi = mp.mpf(0), sq * dt / r0
    while (big_f(hi) > 0) != (dt > 0):
        hi = hi * 2
    chi = mp.findroot(
        big_f, (lo, hi), solver="illinois", tol=mp.mpf("1e-100"), maxsteps=2000
    )
    psi = alpha * chi * chi
    c2, c3 = stumpff(psi)
    f = 1 - chi**2 * c2 / r0
    g = chi * (r0 * (1 - psi * c3) + rv / sq * chi * c2) / sq
    r1 = [f * a + g * b for a, b in zip(r, v, strict=True)]
    n = mp.sqrt(sum(c * c for c in r1))
    fd = sq * chi * (psi * c3 - 1) / (r0 * n)
    gd = 1 - chi**2 * c2 / n
    return r1 + [fd * a + gd * b for a, b in zip(r, v, strict=True)]


def stm(state: list[Num], dt: Num, mu: Num) -> Num:
    """6 by 6 matrix by central differences of the propagation."""
    h = mp.mpf("1e-20")
    out = mp.zeros(6, 6)
    for j in range(6):
        up, dn = state.copy(), state.copy()
        up[j] += h
        dn[j] -= h
        a, b = propagate(up, dt, mu), propagate(dn, dt, mu)
        for i in range(6):
            out[i, j] = (a[i] - b[i]) / (2 * h)
    return out


# (state, dt, mu): circular, eccentric ellipse, hyperbola, back in time, no time
STATES = [
    ([1, 0, 0, 0, 1, 0], 1.3, 1.0),
    ([1, 0, 0, 0, 1, 0], math.tau, 1.0),
    ([1.2, 0.1, -0.3, -0.2, 0.7, 0.3], 4.1, 1.0),
    ([1, 0, 0, 0, 1.5, 0.2], 2.5, 1.0),
    ([1.1, 0.2, 0.1, 0.1, 0.6, -0.1], -3.0, 1.0),
    ([7000.0, 100.0, -200.0, 0.1, 7.5, 1.0], 3000.0, 398600.4418),
    ([1, 0, 0, 0, 1, 0], 0.0, 1.0),
]
BODY_STATES = [
    ([0.2, 0.3, 0.1], [0.1, -0.2, 0.05], M_EARTH_MOON),
    ([0.8, 0.1, 0.0], [0.0, 0.3, 0.1], "3e-6"),
    ([-1.2, 0.5, 0.2], [0.4, 0.1, -0.2], "0.3"),
]
COV = [[0.0] * 6 for _ in range(6)]
for _i, _d in enumerate((1e-6, 2e-6, 1.5e-6, 1e-12, 3e-12, 2e-12)):
    COV[_i][_i] = _d
COV[0][3] = COV[3][0] = 3e-10
COV[1][4] = COV[4][1] = -5e-10


def num(x: float | str) -> str:
    """Format an input for the data file."""
    return repr(x) if isinstance(x, float) else str(x)


def pad(a: list) -> list[str]:
    """Fill the argument columns."""
    return [num(x) for x in a] + ["-"] * (8 - len(a))


def fmt(x: Num) -> str:
    """Format an mpmath number with 62 digits."""
    return str(mp.nstr(x, 62))


def row(
    function: str, variant: str, args: list, value: Num, scale: str = "64"
) -> list[str]:
    """One data row."""
    return [function, variant, *pad(args), fmt(value), scale]


def matrix_rows(function: str, mat: Num, args: list) -> list[list[str]]:
    """Return the 36 rows of a 6 by 6 matrix, scaled by its largest entry."""
    scale = str(max(abs(mat[i, j]) for i in range(6) for j in range(6)))
    return [
        row(function, f"{i}{j}", args, mat[i, j], scale)
        for i in range(6)
        for j in range(6)
    ]


def lagrange_rows() -> list[list[str]]:
    """Lagrange points and their Jacobi constants."""
    out: list[list[str]] = []
    for ms in (M_EARTH_MOON, "3e-6", "0.5", "0.1"):
        m = mp.mpf(ms)
        for index, p in enumerate(lagrange(m)):
            out.extend(
                (
                    row("lagrange_points", f"x{index + 1}", [ms], p[0]),
                    row("jacobi_constant", f"L{index + 1}", [ms], jacobi(p, [0, 0, 0], m)),
                )
            )
    return out


def body_rows() -> list[list[str]]:
    """Jacobi constant and acceleration at general states."""
    out: list[list[str]] = []
    for r, v, ms in BODY_STATES:
        m = mp.mpf(ms)
        rr, vv = [mp.mpf(x) for x in r], [mp.mpf(x) for x in v]
        args = [*r, *v, ms]
        out.append(row("jacobi_constant", "-", args, jacobi(rr, vv, m)))
        out += [
            row("cr3bp_acceleration", str(i), args, a)
            for i, a in enumerate(acceleration(rr, vv, m))
        ]
    return out


def covariance_rows() -> list[list[str]]:
    """State transition matrix and covariance rows."""
    out: list[list[str]] = []
    pm = mp.matrix(COV)
    for state, dt, mu in STATES:
        mat = stm([mp.mpf(x) for x in state], mp.mpf(dt), mp.mpf(mu))
        args = [*state, dt, mu]
        cov = mat * pm * mat.T
        out += matrix_rows("state_transition_matrix", mat, args)
        out += matrix_rows("propagate_covariance", cov, args)
        noisy = matrix_rows("propagate_covariance_with_noise", cov + pm, args)
        cscale = max(abs(cov[i, j]) for i in range(6) for j in range(6))
        out += [[*r[:-1], str(cscale)] for r in noisy]
    return out


def rows() -> list[list[str]]:
    """All data rows: function, variant, inputs a1..a8, oracle, k."""
    return lagrange_rows() + body_rows() + covariance_rows() + small_rows()


def small_rows() -> list[list[str]]:
    """Rows for the mass ratio, the angular rate and the unit changes."""
    out: list[list[str]] = []
    out.extend(
        row("cr3bp_mass_ratio", "-", [m1, m2], mp.mpf(m2) / (mp.mpf(m1) + mp.mpf(m2)))
        for m1, m2 in ((81.0, 1.0), (1.0, 1.0), (332946.0, 1.0))
    )
    out.extend(
        row(
            "cr3bp_angular_rate",
            "-",
            [mu_total, a],
            mp.sqrt(mp.mpf(mu_total) / mp.mpf(a) ** 3),
        )
        for mu_total, a in ((4.035e14, 3.844e8), (1.3271244e20, 1.495978707e11))
    )
    a, n = 3.844e8, 2.6653e-6
    state = [0.2, -0.3, 0.1, 0.4, 0.5, -0.6]
    args = [*state, a, n]
    for i, x in enumerate(state):
        factor = mp.mpf(a) if i < 3 else mp.mpf(a) * mp.mpf(n)
        out.extend(
            (
                row("cr3bp_to_si", str(i), args, mp.mpf(x) * factor),
                row("cr3bp_from_si", str(i), args, mp.mpf(x) / factor),
            )
        )
    out.extend(
        (
            row("cr3bp_time_to_si", "-", [2.0, n], 2 / mp.mpf(n)),
            row("cr3bp_time_from_si", "-", [2.0, n], 2 * mp.mpf(n)),
        )
    )
    return out


def generate(path: pathlib.Path) -> None:
    """Write the data file."""
    lines = [
        "# generator: tools/oracle/gen_three_body.py 1 route O mpmath 60 digits",
        f"# python {platform.python_version()} mpmath {mp.__version__}",
        "# last column: scale (stm, covariance: largest entry of the row's matrix) or k (others)",
        "function\tvariant\ta1\ta2\ta3\ta4\ta5\ta6\ta7\ta8\toracle\tscale",
    ]
    with mp.workdps(60):
        lines += ["\t".join(r) for r in rows()]
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    generate(
        pathlib.Path(
            sys.argv[1]
            if len(sys.argv) > 1
            else ROOT / "tests" / "data" / "three_body.tsv"
        )
    )
