"""Writes the fixtures of ricemath-orbit and their MANIFEST.

Run from the repository root (about 1 to 3 minutes):

    nice -n 10 <python with mpmath, numpy, scipy> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Writes tests/fixtures/values.tsv, tests/fixtures/values_f32.tsv and tests/fixtures/MANIFEST.
Stops (exit 1) when routes O and S differ, or when a row cannot be computed.

Each row holds one scalar result: `variant` is `<field>` (or `<option>/<field>`), `a1` .. `a8`
the arguments in the order of the signature (a struct argument is spread into its fields, a
3-vector into its parts), `error` the expected error (`-`, `NoValue` or `InvalidInput:<name>`),
`o` the route O value, `scale` the condition scale `|o| + sum_i |a_i d o / d a_i|` (the
change of `o` under a relative rounding of each argument), `k` the tolerance factor, and `x`
the route X value (`-` when there is none). A result `y` passes route O when
`|y - o| <= k eps scale` (`eps` of the type of the file).
"""

from __future__ import annotations

import argparse
import hashlib
import importlib
import math
import pathlib
import platform
import sys
from dataclasses import dataclass, field
from typing import TYPE_CHECKING, Any

import mpmath as mp
import numpy as np
import scipy

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
fm = importlib.import_module("formulas")

if TYPE_CHECKING:
    from collections.abc import Callable

VERSION = "1.0"
DPS = 60
FLOAT64_MAX = mp.mpf(np.finfo(np.float64).max)
ROOT = HERE.parent.parent
FIX = ROOT / "tests" / "fixtures"
COLUMNS = [
    "function",
    "variant",
    "a1",
    "a2",
    "a3",
    "a4",
    "a5",
    "a6",
    "a7",
    "a8",
    "error",
    "o",
    "scale",
    "k",
    "x",
]
DELTA = mp.mpf(10) ** -25
WRAPPED = {
    "state_to_classical": ["raan", "argp", "nu"],
    "equinoctial_to_classical": ["raan", "argp", "nu"],
    "state_to_equinoctial": ["l"],
}
PI = math.pi
MU_KM = 398600.4418
MU_M = 3.986004418e14
J2 = 1.08262668e-3
RE_KM = 6378.137

BAD = {
    "finite": [float("nan"), float("inf"), float("-inf")],
    "gt0": [0.0, -1.0, float("nan"), float("inf")],
    "ge0": [-1.0, float("nan"), float("inf")],
    "e_ell": [1.0, -0.5, float("nan"), float("inf")],
    "e_hyp": [1.0, 0.5, float("nan"), float("inf")],
    "incl": [-0.1, 3.2, float("nan")],
    "angle": [-0.1, 3.2, float("nan")],
}


def rule_ok(rule: str, v: float) -> bool:
    """Whether v passes the input rule."""
    if not math.isfinite(v):
        return False
    return {
        "finite": True,
        "gt0": v > 0,
        "ge0": v >= 0,
        "e_ell": 0 <= v < 1,
        "e_hyp": v > 1,
        "incl": 0 <= v <= PI,
        "angle": 0 <= v <= PI,
    }[rule]


@dataclass
class Fn:
    """One public function: its arguments, routes and cases."""

    name: str
    args: list[tuple[str, str, str]]  # (column name, error name, rule)
    fields: list[str]
    o: Callable[..., object]
    s: Callable[..., object] | None
    x: Callable[..., object] | None
    k: int
    cases: list[tuple[str, list[float]]]
    s_tol: float = 1e-30
    vectors: list[str] = field(default_factory=list)  # error names checked as vectors (norm > 0)
    extra_errors: list[tuple[str, list[float], str]] = field(default_factory=list)
    relation: Callable[[list[float]], str | None] | None = None


class Typ:
    """A float type of a fixture file."""

    def __init__(self, dtype: type) -> None:
        """Set the limits of the type."""
        self.dtype = dtype
        self.max = float(np.finfo(dtype).max)
        self.f32 = dtype is np.float32

    def r(self, v: float) -> float:
        """Return the input rounded to the type, as an exact float64."""
        with np.errstate(over="ignore"):
            return float(self.dtype(v))


def as_dict(fields: list[str], out: object) -> dict:
    """Return a scalar result as {field: value}."""
    return out if isinstance(out, dict) else {fields[0]: out}


def text(v: float | None) -> str:
    """Shortest round-trip text of a float64, or `-`."""
    return "-" if v is None else repr(float(v))


class Gen:
    """Rows of one fixture file."""

    def __init__(self, typ: Typ) -> None:
        """Start an empty file."""
        self.typ = typ
        self.rows: list[list[str]] = []
        self.s_rows = 0
        self.s_worst = mp.mpf(0)
        self.x_dropped = 0
        self.left_out = 0
        self.counts: dict[str, list[int]] = {}

    def row(
        self,
        fn: Fn,
        variant: str,
        a: list[float],
        error: str,
        *vals: Any,  # noqa: ANN401
    ) -> None:
        """Add one row; vals are the optional (o, scale, k, x), missing ones are None."""
        o, scale, k, x = (*vals, None, None, None, None)[:4]
        cols = [text(v) for v in a] + ["-"] * (8 - len(a))
        self.rows.append(
            [
                fn.name,
                variant,
                *cols,
                error,
                "-" if o is None else text(o),
                "-" if scale is None else text(scale),
                "-" if k is None else str(k),
                text(x),
            ]
        )
        c = self.counts.setdefault(fn.name, [0, 0])
        c[0] += 1
        c[1] += error != "-"

    def first_bad(self, fn: Fn, a: list[float]) -> str | None:
        """Return the error name of the first argument that fails its rule (or a zero vector)."""
        seen: dict[str, list[float]] = {}
        for (_, ename, rule), v in zip(fn.args, a, strict=True):
            if not rule_ok(rule, v):
                return ename
            seen.setdefault(ename, []).append(v)
            if ename in fn.vectors and len(seen[ename]) == 3 and all(c == 0 for c in seen[ename]):
                return ename
        if fn.relation is not None:
            return fn.relation(a)
        return None

    def case(self, fn: Fn, option: str, raw: list[float]) -> None:
        """All rows of one case: the input error, NoValue, or one row per field."""
        a = [self.typ.r(v) for v in raw]
        pre = f"{option}/" if option else ""
        first = pre + fn.fields[0]
        bad = self.first_bad(fn, a)
        if bad is not None:
            self.row(fn, first, a, f"InvalidInput:{bad}")
            return
        mpa = [mp.mpf(v) for v in a]
        try:
            o = as_dict(fn.fields, fn.o(*mpa))
        except fm.NoValueError:
            self.row(fn, first, a, "NoValue")
            return
        if any(abs(v) > self.typ.max for v in o.values()):
            self.row(fn, first, a, "NoValue")
            return
        for f in WRAPPED.get(fn.name, []):
            v = o[f]
            edges = [mp.mpf(0), 2 * mp.pi] if f != "nu" else [-mp.pi, mp.pi]
            if v != 0 and any(abs(v - edge) < mp.mpf(10) ** -6 for edge in edges):
                self.left_out += 1
                return
        scale = self.scales(fn, mpa, o)
        if any(s > FLOAT64_MAX for s in scale.values()):
            self.left_out += 1
            return
        if not self.typ.f32:
            self.s_check(fn, mpa, o, scale)
        x = self.x_values(fn, a)
        for f in fn.fields:
            xv = x.get(f) if x else None
            if xv is not None and not (abs(mp.mpf(xv) - o[f]) <= 1e-6 * scale[f]):
                self.x_dropped += 1
                xv = None
            self.row(fn, pre + f, a, "-", o[f], scale[f], fn.k, xv)

    def scales(self, fn: Fn, mpa: list, o: dict) -> dict:
        """|o| + sum_i |a_i d o / d a_i| by central differences of route O."""
        s = {f: abs(v) for f, v in o.items()}
        for i, ai in enumerate(mpa):
            if ai == 0:
                continue
            outs = []
            for sign in (1, -1):
                b = list(mpa)
                b[i] = ai * (1 + sign * DELTA)
                try:
                    outs.append(as_dict(fn.fields, fn.o(*b)))
                except (fm.NoValueError, ValueError, ZeroDivisionError):
                    outs.append(None)
            lo, hi = outs[1], outs[0]
            width = 2 * DELTA
            if lo is None or hi is None:
                lo, hi, width = (o, hi, DELTA) if lo is None else (lo, o, DELTA)
            if lo is None or hi is None:
                continue
            for f in o:
                s[f] += abs(hi[f] - lo[f]) / width
        return s

    def s_check(self, fn: Fn, mpa: list, o: dict, scale: dict) -> None:
        """Route S must agree with route O."""
        if fn.s is None:
            return
        with mp.workdps(DPS + 10):
            try:
                s = fn.s(*mpa)
            except fm.NoValueError:
                return
        if s is None:
            return
        s = as_dict(fn.fields, s)
        for f in fn.fields:
            d = abs(o[f] - s[f]) / max(scale[f], mp.mpf(10) ** -30)
            if d > fn.s_tol:
                msg = (
                    f"{fn.name} {f} {[float(v) for v in mpa]}: routes O and S differ: {o[f]} {s[f]}"
                )
                raise SystemExit(msg)
            self.s_worst = max(self.s_worst, d)
        self.s_rows += 1

    def x_values(self, fn: Fn, a: list[float]) -> dict | None:
        """Route X values (float64), or None."""
        if fn.x is None:
            return None
        try:
            x = fn.x(*a)
        except (ValueError, ZeroDivisionError, OverflowError, RuntimeError):
            return None
        if x is None:
            return None
        out = as_dict(fn.fields, x)
        return {f: v for f, v in out.items() if v is not None and math.isfinite(v)}

    def errors(self, fn: Fn, defaults: list[float]) -> None:
        """Add the input error rows: each bad value of each argument, others at the defaults."""
        for i, (_, _, rule) in enumerate(fn.args):
            for bad in BAD[rule]:
                a = list(defaults)
                a[i] = bad
                self.case(fn, fn.cases[0][0], a)
        for option, a, _why in fn.extra_errors:
            self.case(fn, option, a)


# ---------------------------------------------------------------- functions and cases

E_ANOM = [
    0.0,
    1e-9,
    1e-5,
    0.01,
    0.3,
    0.999,
    1.0,
    1.0 + 2.0**-20,
    2.0,
    3.0,
    PI - 1e-7,
    PI,
    4.0,
    6.5,
    10.0,
    100.0,
    1e4,
    -1e-6,
    -0.5,
    -2.5,
    -50.0,
]
E_ELL = [0.0, 1e-6, 0.1, 0.5, 0.9, 0.99, 0.999999, 1 - 2.0**-20, 1 - 2.0**-30, 1 - 2.0**-52]
H_ANOM = [
    0.0,
    1e-9,
    1e-5,
    0.01,
    0.5,
    0.999,
    1.0,
    1.0 + 2.0**-20,
    2.0,
    5.0,
    20.0,
    100.0,
    700.0,
    750.0,
    -1e-4,
    -3.0,
]
E_HYP = [1 + 2.0**-52, 1 + 2.0**-30, 1 + 2.0**-20, 1 + 1e-6, 1.1, 1.5, 2.0, 5.0, 100.0, 1e6]
NU_FRAC = [0.0, 1e-8, 0.01, 0.3, 0.7, 0.99, 0.999999, -0.5, 1.001]
PSI = [
    0.0,
    1e-12,
    -1e-12,
    1e-6,
    -1e-6,
    0.1,
    -0.1,
    0.5,
    -0.5,
    1.0,
    -1.0,
    1 + 2.0**-20,
    -(1 + 2.0**-20),
    2.0,
    -2.0,
    10.0,
    -10.0,
    PI * PI,
    4 * PI * PI,
    4 * PI * PI * (1 + 1e-9),
    39.0,
    100.0,
    -100.0,
    1e3,
    -1e3,
    1e4,
    -1e4,
    1e6,
    1e12,
    -9e3,
    -1e4,
    -1.1e4,
    -1e5,
    -3e5,
    -5.2e5,
    -5.3e5,
    -5.4e5,
    -1e7,
]
M_ELL = [
    0.0,
    1e-12,
    1e-6,
    1e-3,
    0.1,
    0.5,
    1.0,
    2.0,
    3.0,
    PI - 1e-9,
    PI,
    3.5,
    6.0,
    -1e-8,
    -1.0,
    -3.0,
    10.0,
    100.0,
    1e5,
]
M_HYP = [0.0, 1e-12, 1e-6, 1e-3, 0.1, 1.0, 10.0, 100.0, 1e4, 1e8, 1e100, 1e300, -0.5, -1e3]
E_HYP2 = [1 + 2.0**-30, 1 + 1e-6, 1.01, 1.5, 2.0, 10.0, 1e3]
M_PAR = [0.0, 1e-12, 1e-4, 0.1, 0.5, 1.0, 2.0, 10.0, 1e3, 1e6, 1e12, 1e100, -1.0, -1e-6, -1e4]
NU_PAR = [0.0, 1e-9, 1e-3, 0.5, 1.0, 2.0, 3.0, PI - 1e-3, PI - 1e-6, PI, 3.2, -1.0, -3.0, -3.2]

ORBITS = [  # (p, e, i, raan, argp, nu, mu)
    (7000.0, 0.0, 0.0, 0.0, 0.0, 0.0, MU_KM),
    (7000.0, 0.001, 0.9, 0.3, 1.0, 2.0, MU_KM),
    (1.0, 0.5, 1.2, 4.0, 2.0, -1.0, 1.0),
    (1.0, 0.9, PI / 2, 6.0, 5.0, 3.0, 1.0),
    (1.0, 0.5, PI, 1.0, 2.0, 0.5, 1.0),
    (1.0, 1.0, 0.4, 0.3, 0.2, 2.5, 1.0),
    (2.0, 2.5, 0.5, 0.2, 0.4, -1.9, 1.0),
    (2.0, 2.5, 0.5, 0.2, 0.4, 2.0, 1.0),
    (1.0, 0.3, 1e-9, 0.7, 0.4, 0.1, 1.0),
    (1.0, 0.3, 0.5, 100.0, -50.0, 1e3, 1.0),
    (4.2e7, 1e-4, 1e-3, 1.0, 1.0, 1.0, MU_M),
    (1.0, 1e-12, 2.0, 3.0, 4.0, 5.0, 1.0),
    (1.0, 0.0, 0.0, 0.0, 0.0, -2.0, 1.0),
    (1.5, 0.3, 2.9, 5.5, 0.1, 2.0, 1.0),
]
STATES = [  # (r, v, mu)
    ((1.0, 0.0, 0.0), (0.0, 1.0, 0.0), 1.0),
    ((1.0, 0.0, 0.0), (0.0, 1.2, 0.0), 1.0),
    ((1.0, 0.0, 0.0), (0.0, -1.2, 0.0), 1.0),
    ((1.0, 0.0, 0.0), (1.0, 1e-8, 0.0), 1.0),
    ((1.0, 0.0, 0.0), (2.0, 0.0, 0.0), 1.0),
    ((7000.0, -1200.0, 300.0), (1.1, 7.3, 1.9), MU_KM),
    ((-3.2e6, 5.1e6, 2.4e6), (-5800.0, -2500.0, 3100.0), MU_M),
    ((0.3, 1.1, -0.4), (-0.9, 0.2, 0.5), 1.0),
    ((2.0, 0.5, 0.1), (0.1, 1.0, 0.9), 1.0),
    ((1.0, 2.0, 3.0), (-0.3, 0.5, 0.1), 2.0),
]


def orbit_states() -> list[tuple[list[float], float]]:
    """States of the element cases that have one (rounded to float64), and the fixed states."""
    out = []
    with mp.workdps(DPS):
        for el in ORBITS:
            try:
                st = fm.o_classical_to_state(
                    dict(zip(fm.CLASSICAL, map(mp.mpf, el[:6]), strict=True)), mp.mpf(el[6])
                )
            except fm.NoValueError:
                continue
            out.append(([float(st[k]) for k in fm.STATE], el[6]))
    out += [([*r, *v], mu) for r, v, mu in STATES]
    return out


def period(st: list[float], mu: float) -> float:
    """Orbit period of an elliptic state (or 1)."""
    r = math.sqrt(sum(c * c for c in st[:3]))
    alpha = 2 / r - sum(c * c for c in st[3:]) / mu
    return 2 * PI / math.sqrt(mu * alpha**3) if alpha > 0 else 1.0


def propagate_cases() -> list[list[float]]:
    """(state, dt, mu) cases of propagate: dt in periods (True) or as given (False)."""
    st = orbit_states()
    picks = [
        (1, 600.0, False),
        (2, 0.3, True),
        (2, 100.37, True),
        (2, -0.8, True),
        (2, 0.0, False),
        (3, 1e-9, True),
        (5, 5.0, False),
        (6, 5.0, False),
        (6, 1e4, False),
        (9, 0.7, True),
        (4, 4.0, False),
        (13, 2.0, False),
        (18, 3000.0, False),
        (19, 2000.0, False),
        (10, 0.25, True),
    ]
    out = []
    for j, f, periods in picks:
        s, mu = st[j]
        out.append([*s, f * period(s, mu) if periods else f, mu])
    with mp.workdps(DPS):
        for e, nu, dt in [(1 - 1e-10, -2.0, 10.0), (1 + 1e-10, -2.0, 3.0)]:
            s = fm.o_classical_to_state(
                {
                    "p": mp.mpf(1),
                    "e": mp.mpf(e),
                    "i": mp.mpf(0.3),
                    "raan": mp.mpf(0.2),
                    "argp": mp.mpf(0.1),
                    "nu": mp.mpf(nu),
                },
                mp.mpf(1),
            )
            out.append([*[float(s[k]) for k in fm.STATE], dt, 1.0])
    # Short arcs for route S by numerical integration (ellipse, hyperbola, backward, 3-d).
    out += [
        [1.0, 0.0, 0.0, 0.0, 1.2, 0.0, 1.0, 1.0],
        [1.0, 0.0, 0.0, 0.3, 1.5, 0.2, -1.5, 1.0],
        [1.0, 0.0, 0.0, 0.0, 1.1, 0.1, 0.7, 1.0],
        [0.3, 1.1, -0.4, -0.9, 0.2, 0.5, 1.2, 1.0],
    ]
    return out


def universal_cases() -> list[list[float]]:
    """(r0, rv0, alpha, dt, mu) cases from the propagate cases."""
    out = []
    for c in propagate_cases():
        r, v, dt, mu = c[:3], c[3:6], c[6], c[7]
        with mp.workdps(DPS):
            rm, vm = [mp.mpf(x) for x in r], [mp.mpf(x) for x in v]
            r0 = fm.norm(rm)
            out.append(
                [float(r0), float(fm.dot(rm, vm)), float(2 / r0 - fm.dot(vm, vm) / mu), dt, mu]
            )
    return out


def lambert_cases() -> list[list[float]]:
    """(r1, r2, tof, mu) cases."""
    c = math.cos(0.01)
    s = math.sin(0.01)
    return [
        [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 1.0],
        [1.0, 0.0, 0.0, 0.0, 1.5, 0.0, PI, 1.0],
        [1.0, 0.0, 0.0, -1.0, 1e-6, 0.0, 3.0, 1.0],
        [1.0, 0.0, 0.0, c, s, 0.0, 0.01, 1.0],
        [1.0, 0.0, 0.0, c, s, 0.0, 1e-4, 1.0],
        [7000.0, 0.0, 0.0, -5000.0, 8000.0, 3000.0, 3600.0, MU_KM],
        [1.0, 0.2, 0.3, -0.5, 1.2, 0.8, 2.0, 1.0],
        [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 30.0, 1.0],
        [7e6, 0.0, 0.0, 0.0, 8e6, 1e6, 3000.0, MU_M],
        [1.0, 0.0, 0.0, 0.0, -1.0, 0.0, 2.0, 1.0],
        [1.0, 0.0, 0.0, 2.0, 0.0, 0.0, 1.0, 1.0],
        [1.0, 0.0, 0.0, -2.0, 0.0, 0.0, 1.0, 1.0],
        [1.0, 0.0, 0.0, 0.0, 2.0, 0.0, 1.2, 1.0],
    ]


def ell(el: tuple) -> list[float]:
    """Element case as a flat list (classical, mu)."""
    return list(el)


def near_retrograde(c: list[float]) -> bool:
    """Tell if the state (r, v, mu) has an inclination within 1e-6 of pi (h, k blow up)."""
    h = np.cross(c[0:3], c[3:6])
    return bool(np.pi - np.arctan2(np.hypot(h[0], h[1]), h[2]) < 1e-6)


def equinoctial_cases() -> list[list[float]]:
    """(p, f, g, h, k, l, mu) cases."""
    out = [
        [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0],
        [1.0, 0.1, -0.2, 0.3, 0.1, 2.0, 1.0],
        [7000.0, 1e-4, 2e-4, 0.4, -0.3, 10.0, MU_KM],
        [1.0, 0.6, 0.6, 1e3, 1e3, 1.0, 1.0],
        [2.0, 2.0, 1.0, 0.2, 0.1, 0.3, 1.0],
        [2.0, 2.0, 1.0, 0.2, 0.1, PI, 1.0],
        [1.0, 0.5, 0.0, 0.0, 0.0, 3.0, 1.0],
        [1.0, -0.3, 0.4, -1e-9, 2e-9, -7.0, 1.0],
        [4.2e7, 1e-5, -1e-5, 1e-4, 1e-4, 3.0, MU_M],
    ]
    with mp.workdps(DPS):
        for el in ORBITS[1:5]:
            q = fm.o_classical_to_equinoctial(
                dict(zip(fm.CLASSICAL, map(mp.mpf, el[:6]), strict=True))
            )
            out.append([float(q[k]) for k in fm.EQUINOCTIAL] + [el[6]])
    return out


ST_ARGS = [(f"{c}", "r", "finite") for c in ("r_x", "r_y", "r_z")] + [
    (f"{c}", "v", "finite") for c in ("v_x", "v_y", "v_z")
]
EL_ARGS = [
    ("p", "p", "gt0"),
    ("e", "e", "ge0"),
    ("i", "i", "incl"),
    ("raan", "raan", "finite"),
    ("argp", "argp", "finite"),
    ("nu", "nu", "finite"),
]
EQ_ARGS = [("p", "p", "gt0")] + [(c, c, "finite") for c in ("f", "g", "h", "k", "l")]
MU_ARG = [("mu", "mu", "gt0")]


def add_scalar(
    fns: list[Fn],
    name: str,
    args: list,
    o: Callable,
    *spec: Any,  # noqa: ANN401
    **opt: Any,  # noqa: ANN401
) -> Fn:
    """Add a scalar function to fns; spec is (s, k, cases); opt may hold x and s_tol."""
    s, k, cases = spec
    s_tol = opt.get("s_tol", 1e-30)
    x = opt.get("x") or (lambda *a: fm.x_scalar(name, a))
    f = Fn(name, args, ["-"], o, s, x, k, [("", c) for c in cases], s_tol)
    fns.append(f)
    return f


def build() -> list[Fn]:
    """Every public function with its arguments, routes and cases."""
    st_args, el_args, eq_args, mu_arg = ST_ARGS, EL_ARGS, EQ_ARGS, MU_ARG
    fns: list[Fn] = []

    def scalar(*a: Any, **kw: Any) -> Fn:  # noqa: ANN401
        return add_scalar(fns, *a, **kw)

    an = [("anomaly", "eccentric_anomaly", "finite"), ("e", "e", "e_ell")]
    grid = [[E, e] for e in E_ELL for E in E_ANOM]
    scalar("true_from_eccentric", an, fm.o_true_from_eccentric, fm.s_true_from_eccentric, 32, grid)
    scalar(
        "eccentric_from_true",
        [("anomaly", "true_anomaly", "finite"), an[1]],
        fm.o_eccentric_from_true,
        fm.s_eccentric_from_true,
        32,
        grid,
    )
    scalar(
        "mean_from_eccentric",
        an,
        fm.o_mean_from_eccentric,
        fm.s_mean_from_eccentric,
        32,
        grid,
        s_tol=1e-30,
    )
    ha = [("anomaly", "hyperbolic_anomaly", "finite"), ("e", "e", "e_hyp")]
    hgrid = [[H, e] for e in E_HYP for H in H_ANOM]
    scalar(
        "true_from_hyperbolic", ha, fm.o_true_from_hyperbolic, fm.s_true_from_hyperbolic, 32, hgrid
    )
    nugrid = [[f * float(mp.acos(-1 / mp.mpf(e))), e] for e in E_HYP for f in NU_FRAC]
    nugrid += [[3.2, 2.0], [-PI, 2.0]]
    scalar(
        "hyperbolic_from_true",
        [("anomaly", "true_anomaly", "finite"), ha[1]],
        fm.o_hyperbolic_from_true,
        fm.s_hyperbolic_from_true,
        32,
        nugrid,
    )
    scalar(
        "mean_from_hyperbolic",
        ha,
        fm.o_mean_from_hyperbolic,
        fm.s_mean_from_hyperbolic,
        32,
        hgrid,
        s_tol=1e-30,
    )
    for w in (2, 3):
        scalar(
            f"stumpff_c{w}",
            [("psi", "psi", "finite")],
            lambda p, w=w: fm.o_stumpff(p, w),
            lambda p, w=w: fm.s_stumpff(p, w),
            32,
            [[p] for p in PSI],
            s_tol=1e-30,
        )

    ma = [("anomaly", "mean_anomaly", "finite")]
    scalar(
        "eccentric_from_mean",
        [*ma, ("e", "e", "e_ell")],
        fm.o_eccentric_from_mean,
        lambda M, e: inverse_check(
            fm.o_eccentric_from_mean(M, e),
            fm.o_mean_from_eccentric(fm.o_eccentric_from_mean(M, e), e),
            M,
        ),
        64,
        [[M, e] for e in E_ELL for M in M_ELL],
        x=lambda *a: fm.x_solve("eccentric_from_mean", a),
    )
    scalar(
        "hyperbolic_from_mean",
        [*ma, ("e", "e", "e_hyp")],
        fm.o_hyperbolic_from_mean,
        lambda M, e: inverse_check(
            fm.o_hyperbolic_from_mean(M, e),
            fm.o_mean_from_hyperbolic(fm.o_hyperbolic_from_mean(M, e), e),
            M,
        ),
        64,
        [[M, e] for e in E_HYP2 for M in M_HYP],
        x=lambda *a: fm.x_solve("hyperbolic_from_mean", a),
    )
    scalar(
        "true_from_parabolic_mean",
        ma,
        fm.o_true_from_parabolic_mean,
        fm.s_true_from_parabolic_mean,
        32,
        [[M] for M in M_PAR],
    )
    scalar(
        "parabolic_mean_from_true",
        [("anomaly", "true_anomaly", "finite")],
        fm.o_parabolic_mean_from_true,
        fm.s_parabolic_mean_from_true,
        32,
        [[n] for n in NU_PAR],
        s_tol=1e-30,
    )
    scalar(
        "true_from_mean",
        [*ma, ("e", "e", "ge0")],
        fm.o_true_from_mean,
        fm.s_true_from_mean,
        64,
        [
            [M, e]
            for e in [0.0, 0.5, 0.99, 1.0, 1.5, 10.0]
            for M in [0.0, 1e-6, 0.5, 2.0, 3.0, -1.0, 10.0]
        ],
        x=lambda *_: None,
    )

    uc = universal_cases()
    scalar(
        "universal_anomaly",
        [
            ("r0", "r0", "gt0"),
            ("rv0", "rv0", "finite"),
            ("alpha", "alpha", "finite"),
            ("dt", "dt", "finite"),
            *mu_arg,
        ],
        fm.o_universal_anomaly,
        fm.s_universal_anomaly,
        64,
        uc,
        x=lambda *a: fm.x_solve("universal_anomaly", a),
        s_tol=1e-30,
    )
    fns.append(
        Fn(
            "propagate",
            [*st_args, ("dt", "dt", "finite"), *mu_arg],
            fm.STATE,
            lambda *a: fm.o_propagate(a[0:3], a[3:6], a[6], a[7]),
            lambda *a: fm.s_propagate(a[0:3], a[3:6], a[6], a[7]),
            lambda *a: x_prop(a),
            128,
            [("", c) for c in propagate_cases()],
            1e-25,
            vectors=["r"],
        )
    )
    fns.append(
        Fn(
            "classical_to_state",
            [*el_args, *mu_arg],
            fm.STATE,
            lambda *a: fm.o_classical_to_state(dict(zip(fm.CLASSICAL, a[:6], strict=True)), a[6]),
            lambda *a: fm.s_classical_to_state(dict(zip(fm.CLASSICAL, a[:6], strict=True)), a[6]),
            lambda *a: fm.np_classical_to_state(a[:6], a[6]),
            128,
            [("", ell(el)) for el in ORBITS],
        )
    )
    sts = [[*s, mu] for s, mu in orbit_states()[1:]]
    fns.append(
        Fn(
            "state_to_classical",
            [*st_args, *mu_arg],
            fm.CLASSICAL,
            lambda *a: fm.o_state_to_classical(a[0:3], a[3:6], a[6]),
            lambda *a: fm.s_state_to_classical(a[0:3], a[3:6], a[6]),
            lambda *a: fm.np_state_to_classical(a[0:3], a[3:6], a[6]),
            128,
            [("", c) for c in sts],
            vectors=["r"],
        )
    )
    eqc = equinoctial_cases()
    fns.append(
        Fn(
            "equinoctial_to_state",
            [*eq_args, *mu_arg],
            fm.STATE,
            lambda *a: fm.o_equinoctial_to_state(
                dict(zip(fm.EQUINOCTIAL, a[:6], strict=True)), a[6]
            ),
            lambda *a: fm.s_equinoctial_to_state(
                dict(zip(fm.EQUINOCTIAL, a[:6], strict=True)), a[6]
            ),
            None,
            128,
            [("", c) for c in eqc],
        )
    )
    fns.append(
        Fn(
            "state_to_equinoctial",
            [*st_args, *mu_arg],
            fm.EQUINOCTIAL,
            lambda *a: fm.o_state_to_equinoctial(a[0:3], a[3:6], a[6]),
            lambda *a: fm.s_state_to_equinoctial(a[0:3], a[3:6], a[6]),
            lambda *a: x_s2e(a),
            128,
            [("", c) for c in sts if not near_retrograde(c)],
            vectors=["r"],
        )
    )
    fns.append(
        Fn(
            "classical_to_equinoctial",
            el_args,
            fm.EQUINOCTIAL,
            lambda *a: fm.o_classical_to_equinoctial(dict(zip(fm.CLASSICAL, a, strict=True))),
            lambda *a: fm.s_classical_to_equinoctial(dict(zip(fm.CLASSICAL, a, strict=True))),
            lambda *a: fm.np_classical_to_equinoctial(a),
            64,
            [("", ell(el)[:6]) for el in ORBITS],
        )
    )
    fns.append(
        Fn(
            "equinoctial_to_classical",
            eq_args,
            fm.CLASSICAL,
            lambda *a: fm.o_equinoctial_to_classical(dict(zip(fm.EQUINOCTIAL, a, strict=True))),
            lambda *a: fm.s_equinoctial_to_classical(dict(zip(fm.EQUINOCTIAL, a, strict=True))),
            lambda *a: fm.np_equinoctial_to_classical(a),
            64,
            [("", c[:6]) for c in eqc],
        )
    )
    lam_args = (
        [(c, "r1", "finite") for c in ("r1_x", "r1_y", "r1_z")]
        + [(c, "r2", "finite") for c in ("r2_x", "r2_y", "r2_z")]
        + [("tof", "tof", "gt0"), *mu_arg]
    )
    lcases = [(d, c) for c in lambert_cases() for d in ("prograde", "retrograde")]
    fns.append(
        Fn(
            "lambert",
            lam_args,
            fm.LAMBERT,
            fm.o_lambert,
            None,
            None,
            128,
            lcases,
            1e-35,
            vectors=["r1", "r2"],
        )
    )
    fns.append(
        Fn(
            "hohmann",
            [("r1", "r1", "gt0"), ("r2", "r2", "gt0"), *mu_arg],
            ["dv1", "dv2", "tof"],
            fm.o_hohmann,
            fm.s_hohmann,
            fm.np_hohmann,
            32,
            [
                ("", c)
                for c in [
                    [7000.0, 42164.0, MU_KM],
                    [1.0, 1.0, 1.0],
                    [1.0, 1 + 2.0**-30, 1.0],
                    [1.0, 1 + 1e-6, 1.0],
                    [1.0, 0.5, 1.0],
                    [1.0, 1000.0, 1.0],
                    [1.0, 1e6, 1.0],
                    [6.678e6, 4.2164e7, MU_M],
                    [1e-3, 1.0, 1.0],
                ]
            ],
            1e-30,
        )
    )
    bi = Fn(
        "bielliptic",
        [("r1", "r1", "gt0"), ("rb", "rb", "gt0"), ("r2", "r2", "gt0"), *mu_arg],
        ["dv1", "dv2", "dv3", "tof"],
        fm.o_bielliptic,
        fm.s_bielliptic,
        fm.np_bielliptic,
        32,
        [
            ("", c)
            for c in [
                [1.0, 20.0, 15.0, 1.0],
                [1.0, 15.0, 15.0, 1.0],
                [7000.0, 200000.0, 105000.0, MU_KM],
                [1.0, 1 + 2.0**-30, 1.0, 1.0],
                [2.0, 10.0, 1.0, 1.0],
                [1.0, 1e4, 100.0, 1.0],
                [1.0, 1.0, 1.0, 1.0],
            ]
        ],
        1e-30,
        extra_errors=[("", [1.0, 5.0, 15.0, 1.0], "rb"), ("", [8.0, 5.0, 1.0, 1.0], "rb")],
        relation=lambda a: "rb" if a[1] < max(a[0], a[2]) else None,
    )
    fns.append(bi)
    scalar(
        "plane_change",
        [("v", "v", "ge0"), ("angle", "angle", "angle")],
        fm.o_plane_change,
        fm.s_plane_change,
        32,
        [[7.5, 0.5], [1.0, 0.0], [1.0, 1e-8], [1.0, PI], [3e4, 0.1], [1.0, 2.0], [0.0, 1.0]],
        s_tol=1e-30,
    )
    scalar(
        "combined_plane_change",
        [("v1", "v1", "ge0"), ("v2", "v2", "ge0"), ("angle", "angle", "angle")],
        fm.o_combined_plane_change,
        fm.s_combined_plane_change,
        32,
        [
            [7.5, 7.0, 0.5],
            [1.0, 1.0, 0.0],
            [1.0, 1 + 2.0**-30, 0.0],
            [1.0, 1.0, 1e-9],
            [3.0, 1.0, PI],
            [1.0, 2.0, 1e-6],
            [7.7, 3.1, 0.49],
            [0.0, 2.0, 1.0],
        ],
    )
    j2c = [
        [7000.0, 0.001, 0.9],
        [7000.0, 0.0, 1.7],
        [26560.0, 0.7, 1.1069],
        [26560.0, 0.7, math.acos(1 / math.sqrt(5))],
        [42164.0, 0.0, 0.0],
        [7000.0, 0.1, PI],
        [7000.0, 0.9, 2.5],
        [8000.0, 0.2, 0.3],
    ]
    j2cases = [[a, e, i, MU_KM, J2, RE_KM] for a, e, i in j2c]
    j2cases += [
        [1.0, 0.5, 0.5, 1.0, 0.1, 0.5],
        [6.9e6, 0.002, 1.2, MU_M, J2, 6378137.0],
        [7000.0, 0.01, 0.9, MU_KM, 0.0, RE_KM],
        [7000.0, 0.01, 0.9, MU_KM, -2e-3, RE_KM],
    ]
    fns.append(
        Fn(
            "j2_rates",
            [
                ("a", "a", "gt0"),
                ("e", "e", "e_ell"),
                ("i", "i", "incl"),
                *mu_arg,
                ("j2", "j2", "finite"),
                ("r_eq", "r_eq", "gt0"),
            ],
            ["raan_dot", "argp_dot", "mean_anomaly_dot"],
            fm.o_j2_rates,
            fm.s_j2_rates,
            fm.np_j2_rates,
            32,
            [("", c) for c in j2cases],
            1e-20,
        )
    )
    rate = 2 * PI / (365.2422 * 86400)
    ss = [
        [a, e, rate, MU_KM, J2, RE_KM]
        for a in (6878.0, 7000.0, 7500.0, 8000.0, 12500.0)
        for e in (0.0, 0.01)
    ]
    ss += [
        [7000.0, 0.0, -rate, MU_KM, J2, RE_KM],
        [7000.0, 0.0, 0.0, MU_KM, J2, RE_KM],
        [7000.0, 0.0, rate, MU_KM, 0.0, RE_KM],
        [7.0e6, 0.001, rate, MU_M, J2, 6378137.0],
    ]
    scalar(
        "sun_synchronous_inclination",
        [
            ("a", "a", "gt0"),
            ("e", "e", "e_ell"),
            ("raan_dot", "raan_dot", "finite"),
            *mu_arg,
            ("j2", "j2", "finite"),
            ("r_eq", "r_eq", "gt0"),
        ],
        fm.o_sun_synchronous_inclination,
        fm.s_sun_synchronous_inclination,
        32,
        ss,
        x=fm.np_sun_synchronous_inclination,
        s_tol=1e-30,
    )
    return fns


def inverse_check(root: mp.mpf, back: mp.mpf, target: mp.mpf) -> mp.mpf:
    """Route S of a Kepler solver: the forward map of the root must give the target."""
    if abs(back - target) > mp.mpf(10) ** -50 * max(1, abs(target)):
        return root + 1
    return root


def x_prop(a: tuple) -> dict | None:
    """Route X of propagate (scipy DOP853), only for arcs of at most 3 periods."""
    st, dt, mu = list(a[:6]), a[6], a[7]
    if abs(dt) > 3 * period(st, mu):
        return None
    return fm.x_propagate(st[:3], st[3:], dt, mu)


def x_s2e(a: tuple) -> dict | None:
    """Route X of state_to_equinoctial: numpy classical elements, then the textbook relations."""
    el = fm.np_state_to_classical(a[0:3], a[3:6], a[6])
    q = fm.np_classical_to_equinoctial([el[k] for k in fm.CLASSICAL])
    q["l"] %= 2 * PI
    return q


def lambert_fn(fn: Fn, option: str) -> Fn:
    """Return the Lambert function with its direction bound."""
    pro = option == "prograde"
    return Fn(
        fn.name,
        fn.args,
        fn.fields,
        lambda *a: fm.o_lambert(a[0:3], a[3:6], a[6], a[7], prograde=pro),
        lambda *a: fm.s_lambert(a[0:3], a[3:6], a[6], a[7], prograde=pro),
        lambda *a: fm.np_lambert(a[0:3], a[3:6], a[6], a[7], prograde=pro),
        fn.k,
        fn.cases,
        fn.s_tol,
        fn.vectors,
    )


DEFAULTS = {
    "true_from_eccentric": [1.0, 0.5],
    "eccentric_from_true": [1.0, 0.5],
    "mean_from_eccentric": [1.0, 0.5],
    "true_from_hyperbolic": [1.0, 2.0],
    "hyperbolic_from_true": [1.0, 2.0],
    "mean_from_hyperbolic": [1.0, 2.0],
    "stumpff_c2": [1.0],
    "stumpff_c3": [1.0],
    "eccentric_from_mean": [1.0, 0.5],
    "hyperbolic_from_mean": [1.0, 2.0],
    "true_from_parabolic_mean": [1.0],
    "parabolic_mean_from_true": [1.0],
    "true_from_mean": [1.0, 0.5],
    "universal_anomaly": [1.0, 0.1, 0.8, 2.0, 1.0],
    "propagate": [1.0, 0.0, 0.0, 0.0, 1.1, 0.1, 2.0, 1.0],
    "classical_to_state": [1.0, 0.3, 0.5, 0.2, 0.4, 1.0, 1.0],
    "state_to_classical": [1.0, 0.0, 0.0, 0.0, 1.1, 0.1, 1.0],
    "equinoctial_to_state": [1.0, 0.1, 0.2, 0.3, 0.1, 1.0, 1.0],
    "state_to_equinoctial": [1.0, 0.0, 0.0, 0.0, 1.1, 0.1, 1.0],
    "classical_to_equinoctial": [1.0, 0.3, 0.5, 0.2, 0.4, 1.0],
    "equinoctial_to_classical": [1.0, 0.1, 0.2, 0.3, 0.1, 1.0],
    "lambert": [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 1.0],
    "hohmann": [1.0, 2.0, 1.0],
    "bielliptic": [1.0, 20.0, 15.0, 1.0],
    "plane_change": [1.0, 0.5],
    "combined_plane_change": [1.0, 2.0, 0.5],
    "j2_rates": [7000.0, 0.01, 0.9, MU_KM, J2, RE_KM],
    "sun_synchronous_inclination": [7000.0, 0.0, 1.99e-7, MU_KM, J2, RE_KM],
}


def generate(typ: Typ, fns: list[Fn]) -> Gen:
    """All rows of one type."""
    g = Gen(typ)
    for fn in fns:
        if fn.name == "lambert":
            for option, case in fn.cases:
                g.case(lambert_fn(fn, option), option, case)
            g.errors(lambert_fn(fn, "prograde"), DEFAULTS[fn.name])
            for vec in (
                [0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 1.0],
                [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0],
            ):
                g.case(lambert_fn(fn, "prograde"), "prograde", vec)
            continue
        for option, case in fn.cases:
            g.case(fn, option, case)
        g.errors(fn, DEFAULTS[fn.name])
        if fn.vectors:
            zero = list(DEFAULTS[fn.name])
            zero[0:3] = [0.0, 0.0, 0.0]
            g.case(fn, fn.cases[0][0], zero)
    return g


def header(typ: Typ, g: Gen, date: str) -> list[str]:
    """Return the header lines of a fixture file."""
    eps = "2^-23" if typ.f32 else "2^-52"
    return [
        (
            f"# generator: tools/oracle/gen_fixtures.py {VERSION}; "
            f"python {platform.python_version()}, mpmath {mp.__version__}, "
            f"numpy {np.__version__}, scipy {scipy.__version__}; date {date}"
        ),
        (
            f"# type: {'f32' if typ.f32 else 'f64'}; eps = {eps}; route O at {DPS} digits; "
            "inputs rounded to the type (shortest round-trip text)"
        ),
        (
            "# route O: |y - o| <= k * eps * scale; scale = |o| + sum_i |a_i do/da_i| "
            "(central differences of route O, relative step 1e-25); a row with scale 0 "
            "must give o exactly"
        ),
        (
            "# route X: |y - x| <= k * eps * scale + |x - o| where x is given (x farther "
            f"than 1e-6 scale from o is dropped: {g.x_dropped} values dropped)"
        ),
        (
            f"# route S (f64 inputs only): {g.s_rows} cases, largest |o - s| / scale = "
            f"{mp.nstr(g.s_worst, 3)}"
        ),
        (
            "# cases left out (an angle result within 1e-6 of a wrap edge, or a scale above the "
            "largest float64): "
            f"{g.left_out}"
        ),
        "# error: InvalidInput:<name> (the first argument that fails its rule) or NoValue",
    ]


def main() -> None:
    """Write both fixture files and the MANIFEST."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    date = ap.parse_args().date
    mp.mp.dps = DPS
    fns = build()
    FIX.mkdir(parents=True, exist_ok=True)
    manifest = ["# sha256 rows path (written by tools/oracle/gen_fixtures.py)"]
    summary = []
    for typ, name in ((Typ(np.float64), "values.tsv"), (Typ(np.float32), "values_f32.tsv")):
        g = generate(typ, fns)
        lines = [*header(typ, g, date), "\t".join(COLUMNS)] + ["\t".join(r) for r in g.rows]
        data = ("\n".join(lines) + "\n").encode()
        (FIX / name).write_bytes(data)
        manifest.append(f"{hashlib.sha256(data).hexdigest()} {len(g.rows)} tests/fixtures/{name}")
        summary.append((name, g))
    for rel in ("tools/oracle/formulas.py", "tools/oracle/gen_fixtures.py"):
        data = (ROOT / rel).read_bytes()
        manifest.append(f"{hashlib.sha256(data).hexdigest()} 0 {rel}")
    (FIX / "MANIFEST").write_text("\n".join(manifest) + "\n", encoding="utf-8")
    for name, g in summary:
        print(f"{name}: {len(g.rows)} rows; S cases {g.s_rows}, worst {mp.nstr(g.s_worst, 3)}")
        for fn, (n, e) in g.counts.items():
            print(f"  {fn} {n} {e}")


if __name__ == "__main__":
    main()
