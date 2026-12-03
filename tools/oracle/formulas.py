"""Reference definitions of ricemath-orbit: routes O, S and X.

Route O: the defining relation of each function in mpmath (closed forms, or a root of the
defining equation by bisection), at the working precision of the generator.
Route S: a second, independent mpmath calculation (another formula, a quadrature, a numerical
integration of the two-body equations, or the inverse map and its residual).
Route X: numpy or scipy in float64 of the textbook forms: a coarse check only.

No code of the crate is called. The fields of a struct result are returned as a dict.
"""

from __future__ import annotations

import math
from typing import TYPE_CHECKING

import mpmath as mp
import numpy as np
from scipy import integrate, optimize

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence

mpf = mp.mpf
STATE = ["r_x", "r_y", "r_z", "v_x", "v_y", "v_z"]
CLASSICAL = ["p", "e", "i", "raan", "argp", "nu"]
EQUINOCTIAL = ["p", "f", "g", "h", "k", "l"]
LAMBERT = ["v1_x", "v1_y", "v1_z", "v2_x", "v2_y", "v2_z"]


class NoValueError(Exception):
    """The inputs are valid, but the function has no value there."""


# Section: small helpers.


def dot(a: Sequence, b: Sequence) -> mpf:
    """Dot product."""
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def cross(a: Sequence, b: Sequence) -> list:
    """Cross product."""
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]


def norm(a: Sequence) -> mpf:
    """Euclidean norm."""
    return mp.sqrt(dot(a, a))


def wrap_pos(x: mpf) -> mpf:
    """Angle in [0, 2 pi)."""
    y = x - 2 * mp.pi * mp.floor(x / (2 * mp.pi))
    return mpf(0) if y >= 2 * mp.pi else y


def wrap_sym(x: mpf) -> mpf:
    """Angle in (-pi, pi]."""
    y = wrap_pos(x)
    return y - 2 * mp.pi if y > mp.pi else y


def state_dict(r: Sequence, v: Sequence) -> dict:
    """Fields of a State."""
    return dict(zip(STATE, [*r, *v], strict=True))


def bisect_root(f: Callable[[mpf], mpf], lo: mpf, hi: mpf) -> mpf:
    """Root of f in [lo, hi] (f changes sign) by bisection to the working precision."""
    flo = f(lo)
    if flo == 0:
        return lo
    up = flo < 0
    tol = mpf(10) ** (-mp.mp.dps + 3)
    for _ in range(20 * mp.mp.dps):
        mid = (lo + hi) / 2
        fm_ = f(mid)
        if fm_ == 0:
            return mid
        if (fm_ < 0) == up:
            lo = mid
        else:
            hi = mid
        if abs(hi - lo) <= tol * max(abs(lo), abs(hi)):
            break
    return (lo + hi) / 2


# Section: anomaly (seed).


def beta(e: mpf) -> mpf:
    """Beta = e / (1 + sqrt(1 - e^2))."""
    return e / (1 + mp.sqrt(1 - e * e))


def o_true_from_eccentric(E: mpf, e: mpf) -> mpf:
    """Nu = E + 2 atan(beta sin E / (1 - beta cos E))."""
    b = beta(e)
    return E + 2 * mp.atan2(b * mp.sin(E), 1 - b * mp.cos(E))


def s_true_from_eccentric(E: mpf, e: mpf) -> mpf:
    """Half-angle form, unwrapped to the turn of E."""
    nu = 2 * mp.atan2(mp.sqrt(1 + e) * mp.sin(E / 2), mp.sqrt(1 - e) * mp.cos(E / 2))
    return nu + 2 * mp.pi * mp.nint((E - nu) / (2 * mp.pi))


def o_eccentric_from_true(nu: mpf, e: mpf) -> mpf:
    """E = nu - 2 atan(beta sin nu / (1 + beta cos nu))."""
    b = beta(e)
    return nu - 2 * mp.atan2(b * mp.sin(nu), 1 + b * mp.cos(nu))


def s_eccentric_from_true(nu: mpf, e: mpf) -> mpf:
    """Half-angle form, unwrapped to the turn of nu."""
    E = 2 * mp.atan2(mp.sqrt(1 - e) * mp.sin(nu / 2), mp.sqrt(1 + e) * mp.cos(nu / 2))
    return E + 2 * mp.pi * mp.nint((nu - E) / (2 * mp.pi))


def o_mean_from_eccentric(E: mpf, e: mpf) -> mpf:
    """M = E - e sin E."""
    return E - e * mp.sin(E)


def s_mean_from_eccentric(E: mpf, e: mpf) -> mpf:
    """M = integral of 1 - e cos x from 0 to E (quadrature; |E| <= 100)."""
    if abs(E) > 100:
        return None
    return mp.quad(lambda x: 1 - e * mp.cos(x), linspace_cuts(0, E))


def linspace_cuts(a: mpf, b: mpf) -> list:
    """Cut points for quadrature of a periodic integrand (at most pi apart)."""
    n = max(1, int(abs(b - a) / mp.pi) + 1)
    return [a + (b - a) * j / n for j in range(n + 1)]


def o_true_from_hyperbolic(H: mpf, e: mpf) -> mpf:
    """Nu = 2 atan(sqrt((e + 1) / (e - 1)) tanh(H / 2))."""
    return 2 * mp.atan2(mp.sqrt(e + 1) * mp.tanh(H / 2), mp.sqrt(e - 1))


def s_true_from_hyperbolic(H: mpf, e: mpf) -> mpf:
    """Cos nu = (e - cosh H) / (e cosh H - 1), sign of H."""
    c = (e - mp.cosh(H)) / (e * mp.cosh(H) - 1)
    return mp.sign(H) * mp.acos(c)


def o_hyperbolic_from_true(nu: mpf, e: mpf) -> mpf:
    """H = 2 atanh(sqrt((e - 1) / (e + 1)) tan(nu / 2))."""
    if abs(nu) >= mp.pi:
        raise NoValueError
    x = mp.sqrt((e - 1) / (e + 1)) * mp.tan(nu / 2)
    if abs(x) >= 1:
        raise NoValueError
    return 2 * mp.atanh(x)


def s_hyperbolic_from_true(nu: mpf, e: mpf) -> mpf:
    """Cosh H = (e + cos nu) / (1 + e cos nu), sign of nu."""
    c = (e + mp.cos(nu)) / (1 + e * mp.cos(nu))
    return mp.sign(nu) * mp.acosh(c)


def o_mean_from_hyperbolic(H: mpf, e: mpf) -> mpf:
    """M = e sinh H - H."""
    return e * mp.sinh(H) - H


def s_mean_from_hyperbolic(H: mpf, e: mpf) -> mpf:
    """M = integral of e cosh x - 1 from 0 to H (quadrature)."""
    if abs(H) > 60:
        return None
    return mp.quad(lambda x: e * mp.cosh(x) - 1, [0, H])


# Section: Stumpff (seed).


def o_stumpff(psi: mpf, which: int) -> mpf:
    """c2 or c3 from the trigonometric or hyperbolic closed form (series at 0)."""
    if psi == 0:
        return mpf(1) / (2 if which == 2 else 6)
    if psi > 0:
        s = mp.sqrt(psi)
        return 2 * (mp.sin(s / 2) / s) ** 2 if which == 2 else (s - mp.sin(s)) / (psi * s)
    s = mp.sqrt(-psi)
    return 2 * (mp.sinh(s / 2) / s) ** 2 if which == 2 else (mp.sinh(s) - s) / (-psi * s)


def s_stumpff(psi: mpf, which: int) -> mpf:
    """Integral forms: c2 = int (1 - t) cos(s t), c3 = int (1 - t)^2 / 2 cos(s t), t in [0, 1]."""
    if abs(psi) > 1e4:
        return None
    s = mp.sqrt(abs(psi))
    c = mp.cos if psi >= 0 else mp.cosh
    w = (lambda t: 1 - t) if which == 2 else (lambda t: (1 - t) ** 2 / 2)
    n = max(1, int(s / 3) + 1)
    return mp.quad(lambda t: w(t) * c(s * t), [mpf(j) / n for j in range(n + 1)])


# Section: Kepler equations.


def o_eccentric_from_mean(M: mpf, e: mpf) -> mpf:
    """Root of E - e sin E = M (E - M in [-e, e])."""
    if e == 0 or M == 0:
        return M
    return bisect_root(
        lambda E: E - e * mp.sin(E) - M, M - e - mpf(10) ** -30, M + e + mpf(10) ** -30
    )


def o_hyperbolic_from_mean(M: mpf, e: mpf) -> mpf:
    """Root of e sinh H - H = M."""
    if M == 0:
        return mpf(0)
    s = mp.sign(M)
    m = abs(M)
    lo = mp.asinh(m / e)
    hi = min(m / (e - 1), mp.cbrt(6 * m / e)) * (1 + mpf(10) ** -30)
    return s * bisect_root(lambda H: e * mp.sinh(H) - H - m, lo * (1 - mpf(10) ** -30), hi)


def o_true_from_parabolic_mean(M: mpf) -> mpf:
    """D + D^3 / 3 = M with D = tan(nu / 2): D = 2 sinh(asinh(3 M / 2) / 3)."""
    D = 2 * mp.sinh(mp.asinh(3 * M / 2) / 3)
    return 2 * mp.atan(D)


def s_true_from_parabolic_mean(M: mpf) -> mpf:
    """Root of D + D^3 / 3 = M by bisection (bracket [0, max(M, cbrt(3 M))])."""
    if M == 0:
        return mpf(0)
    m = abs(M)
    hi = max(m, mp.cbrt(3 * m)) * (1 + mpf(10) ** -30)
    D = bisect_root(lambda d: d + d**3 / 3 - m, mpf(0), hi)
    return mp.sign(M) * 2 * mp.atan(D)


def o_parabolic_mean_from_true(nu: mpf) -> mpf:
    """M = D + D^3 / 3 with D = tan(nu / 2), |nu| < pi."""
    if abs(nu) >= mp.pi:
        raise NoValueError
    D = mp.tan(nu / 2)
    return D + D**3 / 3


def s_parabolic_mean_from_true(nu: mpf) -> mpf:
    """M = integral of (1 + D^2) dD = integral over nu of (1 + tan^2(x/2))^2 / 2."""
    return mp.quad(lambda x: (1 + mp.tan(x / 2) ** 2) ** 2 / 2, [0, nu])


def o_true_from_mean(M: mpf, e: mpf) -> mpf:
    """Dispatch by e: ellipse, parabola (M = D + D^3/3), hyperbola."""
    if e < 1:
        return o_true_from_eccentric(o_eccentric_from_mean(M, e), e)
    if e == 1:
        return o_true_from_parabolic_mean(M)
    return o_true_from_hyperbolic(o_hyperbolic_from_mean(M, e), e)


def s_true_from_mean(M: mpf, e: mpf) -> mpf:
    """Inverse route: the mean anomaly of the route O result, by the S forms."""
    nu = o_true_from_mean(M, e)
    if e < 1:
        back = s_mean_from_eccentric(s_eccentric_from_true(nu, e), e)
    elif e == 1:
        back = s_parabolic_mean_from_true(nu)
    else:
        back = o_mean_from_hyperbolic(s_hyperbolic_from_true(nu, e), e)
    return nu if abs(back - M) <= mpf(10) ** -45 * max(1, abs(M)) else nu + 1


# Section: universal variables.


def universal_equation(chi: mpf, r0: mpf, rv0: mpf, alpha: mpf, mu: mpf) -> mpf:
    """sqrt(mu) t(chi) of the universal Kepler equation."""
    psi = alpha * chi * chi
    c2, c3 = o_stumpff(psi, 2), o_stumpff(psi, 3)
    return rv0 / mp.sqrt(mu) * chi**2 * c2 + (1 - alpha * r0) * chi**3 * c3 + r0 * chi


def o_universal_anomaly(r0: mpf, rv0: mpf, alpha: mpf, dt: mpf, mu: mpf) -> mpf:
    """Root chi of the universal Kepler equation (bracketed)."""
    target = mp.sqrt(mu) * dt
    if dt == 0:
        return mpf(0)
    s = 1 if dt > 0 else -1
    hi = s * abs(target) / r0
    while (universal_equation(hi, r0, rv0, alpha, mu) - target) * s < 0:
        hi *= 2
    return bisect_root(lambda c: universal_equation(c, r0, rv0, alpha, mu) - target, mpf(0), hi)


def s_universal_anomaly(r0: mpf, rv0: mpf, alpha: mpf, dt: mpf, mu: mpf) -> mpf:
    """Chi from the Kepler equation of the conic: sqrt(a) dE or sqrt(-a) dH (not parabolic)."""
    if alpha == 0:
        return None
    a = 1 / alpha
    if alpha > 0:
        e_cos = 1 - r0 / a
        e_sin = rv0 / mp.sqrt(mu * a)
        E0 = mp.atan2(e_sin, e_cos)
        M0 = E0 - e_sin
        M = M0 + mp.sqrt(mu / a**3) * dt
        e = mp.hypot(e_sin, e_cos)
        E = o_eccentric_from_mean(M, e) if e > 0 else M
        return mp.sqrt(a) * (E - E0)
    a = -a
    e_cosh = 1 + r0 / a
    e_sinh = rv0 / mp.sqrt(mu * a)
    H0 = mp.atanh(e_sinh / e_cosh)
    e = mp.sqrt(e_cosh**2 - e_sinh**2)
    M = e * mp.sinh(H0) - H0 + mp.sqrt(mu / a**3) * dt
    H = o_hyperbolic_from_mean(M, e)
    return mp.sqrt(a) * (H - H0)


def o_propagate(r: Sequence, v: Sequence, dt: mpf, mu: mpf) -> dict:
    """Kepler propagation by the universal variable and f, g, fdot, gdot."""
    r0 = norm(r)
    rv0 = dot(r, v)
    alpha = 2 / r0 - dot(v, v) / mu
    chi = o_universal_anomaly(r0, rv0, alpha, dt, mu)
    psi = alpha * chi * chi
    c2, c3 = o_stumpff(psi, 2), o_stumpff(psi, 3)
    f = 1 - chi**2 * c2 / r0
    g = dt - chi**3 * c3 / mp.sqrt(mu)
    rn = [f * a + g * b for a, b in zip(r, v, strict=True)]
    n = norm(rn)
    fd = mp.sqrt(mu) * chi * (psi * c3 - 1) / (r0 * n)
    gd = 1 - chi**2 * c2 / n
    vn = [fd * a + gd * b for a, b in zip(r, v, strict=True)]
    return state_dict(rn, vn)


def s_propagate(r: Sequence, v: Sequence, dt: mpf, mu: mpf) -> dict:
    """Integrate numerically in mpmath (arc up to ODE_ARC / n, |dt| up to ODE_DT); else elements.

    n = sqrt(mu / r0^3). A negative dt runs the motion backward: integrate with -v over |dt|,
    then negate the velocity (the two-body equations are reversible).
    """
    if dt == 0 or abs(dt) > ODE_DT or abs(dt) * mp.sqrt(mu / norm(r) ** 3) > ODE_ARC:
        return element_propagate(r, v, dt, mu)
    with mp.workdps(35):
        if dt > 0:
            return ode_propagate(r, v, dt, mu)
        back = ode_propagate(r, [-c for c in v], -dt, mu)
        return {k: (-x if k.startswith("v") else x) for k, x in back.items()}


ODE_ARC = 2
ODE_DT = 2


def element_propagate(r: Sequence, v: Sequence, dt: mpf, mu: mpf) -> dict:
    """Element route: classical elements, Kepler's equation of the conic, back to a state."""
    el = o_state_to_classical(r, v, mu)
    p, e = el["p"], el["e"]
    if abs(e - 1) < mpf(10) ** -12:
        return None
    a = p / (1 - e * e)
    n = mp.sqrt(mu / abs(a) ** 3)
    if e < 1:
        M = o_mean_from_eccentric(o_eccentric_from_true(el["nu"], e), e) + n * dt
        nu = o_true_from_mean(M, e)
    else:
        M = o_mean_from_hyperbolic(o_hyperbolic_from_true(el["nu"], e), e) + n * dt
        nu = o_true_from_mean(M, e)
    el = dict(el, nu=nu)
    return o_classical_to_state(el, mu)


def ode_propagate(r: Sequence, v: Sequence, dt: mpf, mu: mpf) -> dict:
    """Numerical integration of the two-body equations (mpmath odefun, Taylor method)."""

    def rhs(_t: mpf, y: list) -> list:
        rr = norm(y[:3]) ** 3
        return [y[3], y[4], y[5], -mu * y[0] / rr, -mu * y[1] / rr, -mu * y[2] / rr]

    y = mp.odefun(rhs, 0, [*r, *v])(dt)
    return state_dict(y[:3], y[3:])


# Section: classical elements.


def rot_frame(raan: mpf, i: mpf, u: mpf) -> tuple[list, list]:
    """Radial and transverse unit vectors for the node, inclination and argument of latitude."""
    cO, sO, ci, si, cu, su = mp.cos(raan), mp.sin(raan), mp.cos(i), mp.sin(i), mp.cos(u), mp.sin(u)
    rhat = [cO * cu - sO * su * ci, sO * cu + cO * su * ci, su * si]
    that = [-cO * su - sO * cu * ci, -sO * su + cO * cu * ci, cu * si]
    return rhat, that


def o_classical_to_state(el: dict, mu: mpf) -> dict:
    """Perifocal radial and transverse form."""
    p, e, i, raan, argp, nu = (el[k] for k in CLASSICAL)
    den = 1 + e * mp.cos(nu)
    if den <= 0 or (e >= 1 and abs(nu) >= mp.pi):
        raise NoValueError
    r = p / den
    rhat, that = rot_frame(raan, i, argp + nu)
    k = mp.sqrt(mu / p)
    vr, vt = k * e * mp.sin(nu), k * den
    return state_dict(
        [r * x for x in rhat], [vr * x + vt * y for x, y in zip(rhat, that, strict=True)]
    )


def s_classical_to_state(el: dict, mu: mpf) -> dict:
    """Through the equinoctial elements and their state relation."""
    return o_equinoctial_to_state(o_classical_to_equinoctial(el), mu)


def o_state_to_classical(r: Sequence, v: Sequence, mu: mpf) -> dict:
    """Run the vector algorithm (angular momentum, node, eccentricity vector)."""
    h = cross(r, v)
    hn = norm(h)
    if hn == 0:
        raise NoValueError
    p = hn * hn / mu
    i = mp.atan2(mp.hypot(h[0], h[1]), h[2])
    nn = mp.hypot(h[0], h[1])
    if nn == 0:
        raan = mpf(0)
        xh = [mpf(1), mpf(0), mpf(0)]
    else:
        raan = wrap_pos(mp.atan2(h[0], -h[1]))
        xh = [-h[1] / nn, h[0] / nn, mpf(0)]
    hh = [c / hn for c in h]
    yh = cross(hh, xh)
    ev = [a / mu - b / norm(r) for a, b in zip(cross(v, h), r, strict=True)]
    e = norm(ev)
    argp = mpf(0) if e == 0 else wrap_pos(mp.atan2(dot(ev, yh), dot(ev, xh)))
    u = mp.atan2(dot(r, yh), dot(r, xh))
    nu = wrap_sym(u - argp)
    return {"p": p, "e": e, "i": i, "raan": raan, "argp": argp, "nu": nu}


def s_state_to_classical(r: Sequence, v: Sequence, mu: mpf) -> dict:
    """Inverse route: the state of the route O elements must be the input state."""
    el = o_state_to_classical(r, v, mu)
    back = o_classical_to_state(el, mu)
    scale = norm(r) + norm(v)
    ok = all(
        abs(back[k] - x) <= mpf(10) ** -45 * scale for k, x in zip(STATE, [*r, *v], strict=True)
    )
    return el if ok else None


# Section: equinoctial elements.


def eq_frame(h: mpf, k: mpf) -> tuple[list, list]:
    """Return the unit vectors f and g of the equinoctial frame."""
    s2 = 1 + h * h + k * k
    fh = [(1 - k * k + h * h) / s2, 2 * h * k / s2, -2 * k / s2]
    gh = [2 * h * k / s2, (1 + k * k - h * h) / s2, 2 * h / s2]
    return fh, gh


def o_equinoctial_to_state(q: dict, mu: mpf) -> dict:
    """Position and velocity in the equinoctial frame."""
    p, f, g, h, k, L = (q[x] for x in EQUINOCTIAL)
    w = 1 + f * mp.cos(L) + g * mp.sin(L)
    if w <= 0:
        raise NoValueError
    r = p / w
    fh, gh = eq_frame(h, k)
    c = mp.sqrt(mu / p)
    rr = [r * (mp.cos(L) * a + mp.sin(L) * b) for a, b in zip(fh, gh, strict=True)]
    vv = [c * (-(g + mp.sin(L)) * a + (f + mp.cos(L)) * b) for a, b in zip(fh, gh, strict=True)]
    return state_dict(rr, vv)


def s_equinoctial_to_state(q: dict, mu: mpf) -> dict:
    """Through the classical elements."""
    return o_classical_to_state(o_equinoctial_to_classical(q), mu)


def o_state_to_equinoctial(r: Sequence, v: Sequence, mu: mpf) -> dict:
    """From the angular momentum and the eccentricity vector."""
    hv = cross(r, v)
    hn = norm(hv)
    if hn == 0 or hv[2] == -hn:
        raise NoValueError
    p = hn * hn / mu
    h = -hv[1] / (hn + hv[2])
    k = hv[0] / (hn + hv[2])
    fh, gh = eq_frame(h, k)
    ev = [a / mu - b / norm(r) for a, b in zip(cross(v, hv), r, strict=True)]
    L = wrap_pos(mp.atan2(dot(r, gh), dot(r, fh)))
    return {"p": p, "f": dot(ev, fh), "g": dot(ev, gh), "h": h, "k": k, "l": L}


def s_state_to_equinoctial(r: Sequence, v: Sequence, mu: mpf) -> dict:
    """Through the classical elements."""
    q = o_classical_to_equinoctial(o_state_to_classical(r, v, mu))
    return dict(q, l=wrap_pos(q["l"]))


def o_classical_to_equinoctial(el: dict) -> dict:
    """F = e cos(argp + raan), ..., l = raan + argp + nu (same turns)."""
    p, e, i, raan, argp, nu = (el[k] for k in CLASSICAL)
    if i >= mp.pi:
        raise NoValueError
    t = mp.tan(i / 2)
    lp = argp + raan
    return {
        "p": p,
        "f": e * mp.cos(lp),
        "g": e * mp.sin(lp),
        "h": t * mp.cos(raan),
        "k": t * mp.sin(raan),
        "l": raan + argp + nu,
    }


def s_classical_to_equinoctial(el: dict) -> dict:
    """Through the state (mu = 1) and the frame of the angular momentum."""
    st = o_classical_to_state(el, mpf(1))
    q = o_state_to_equinoctial([st[k] for k in STATE[:3]], [st[k] for k in STATE[3:]], mpf(1))
    lo = el["raan"] + el["argp"] + el["nu"]
    q["l"] = q["l"] + 2 * mp.pi * mp.nint((lo - q["l"]) / (2 * mp.pi))
    return q


def o_equinoctial_to_classical(q: dict) -> dict:
    """E = hypot(f, g), i = 2 atan(hypot(h, k)), raan = atan2(k, h), ..."""
    p, f, g, h, k, L = (q[x] for x in EQUINOCTIAL)
    e = mp.hypot(f, g)
    t = mp.hypot(h, k)
    raan = mpf(0) if t == 0 else wrap_pos(mp.atan2(k, h))
    lp = mpf(0) if e == 0 else mp.atan2(g, f)
    return {
        "p": p,
        "e": e,
        "i": 2 * mp.atan(t),
        "raan": raan,
        "argp": wrap_pos(lp - raan),
        "nu": wrap_sym(L - lp),
    }


def s_equinoctial_to_classical(q: dict) -> dict:
    """Through the state (mu = 1) and the vector algorithm."""
    st = o_equinoctial_to_state(q, mpf(1))
    return o_state_to_classical([st[k] for k in STATE[:3]], [st[k] for k in STATE[3:]], mpf(1))


# Section: Lambert.


def lambert_parts(r1: Sequence, r2: Sequence, *, prograde: bool) -> tuple[mpf, mpf, mpf]:
    """n1, n2 and A of the universal-variable Lambert method."""
    n1, n2 = norm(r1), norm(r2)
    cr = cross(r1, r2)
    if norm(cr) == 0:
        raise NoValueError
    theta = mp.atan2(norm(cr), dot(r1, r2))
    tm = 1 if (cr[2] >= 0) == prograde else -1
    return n1, n2, tm * mp.sqrt(2 * n1 * n2) * mp.cos(theta / 2)


def lambert_time(psi: mpf, n1: mpf, n2: mpf, A: mpf, mu: mpf) -> mpf | None:
    """Time of flight at psi (None where y < 0)."""
    c2, c3 = o_stumpff(psi, 2), o_stumpff(psi, 3)
    y = n1 + n2 + A * (psi * c3 - 1) / mp.sqrt(c2)
    if y < 0:
        return None
    chi = mp.sqrt(y / c2)
    return (chi**3 * c3 + A * mp.sqrt(y)) / mp.sqrt(mu)


def o_lambert(r1: Sequence, r2: Sequence, tof: mpf, mu: mpf, *, prograde: bool) -> dict:
    """Universal-variable Lambert solution (no full revolution), psi by bisection."""
    n1, n2, A = lambert_parts(r1, r2, prograde=prograde)
    hi = 4 * mp.pi**2 * (1 - mpf(10) ** -40)
    lo = -4 * mp.pi**2

    def g(psi: mpf) -> mpf:
        t = lambert_time(psi, n1, n2, A, mu)
        return mpf(-1) if t is None else t - tof

    while g(lo) > 0:
        lo *= 2
    if g(hi) < 0:
        raise NoValueError
    for _ in range(400):
        mid = (lo + hi) / 2
        if g(mid) > 0:
            hi = mid
        else:
            lo = mid
        if hi - lo < mpf(10) ** (-mp.mp.dps + 5) * max(1, abs(hi)):
            break
    psi = (lo + hi) / 2
    c2 = o_stumpff(psi, 2)
    y = n1 + n2 + A * (psi * o_stumpff(psi, 3) - 1) / mp.sqrt(c2)
    f = 1 - y / n1
    gg = A * mp.sqrt(y / mu)
    gd = 1 - y / n2
    v1 = [(b - f * a) / gg for a, b in zip(r1, r2, strict=True)]
    v2 = [(gd * b - a) / gg for a, b in zip(r1, r2, strict=True)]
    return dict(zip(LAMBERT, [*v1, *v2], strict=True))


def s_lambert(r1: Sequence, r2: Sequence, tof: mpf, mu: mpf, *, prograde: bool) -> dict:
    """Propagate (r1, v1) by tof with the element route: r2 and v2 must follow."""
    sol = o_lambert(r1, r2, tof, mu, prograde=prograde)
    v1 = [sol[k] for k in LAMBERT[:3]]
    end = element_propagate(r1, v1, tof, mu)
    if end is None:
        return None
    scale = norm(r2)
    if any(abs(end[k] - x) > mpf(10) ** -40 * scale for k, x in zip(STATE[:3], r2, strict=True)):
        return {k: sol[k] + 1 for k in LAMBERT}
    return {
        **{k: sol[k] for k in LAMBERT[:3]},
        **dict(zip(LAMBERT[3:], [end[k] for k in STATE[3:]], strict=True)),
    }


# Section: transfers.


def o_hohmann(r1: mpf, r2: mpf, mu: mpf) -> dict:
    """Textbook Hohmann relations."""
    s = r1 + r2
    return {
        "dv1": mp.sqrt(mu / r1) * (mp.sqrt(2 * r2 / s) - 1),
        "dv2": mp.sqrt(mu / r2) * (1 - mp.sqrt(2 * r1 / s)),
        "tof": mp.pi * mp.sqrt((s / 2) ** 3 / mu),
    }


def half_period(rp: mpf, ra: mpf, mu: mpf) -> mpf:
    """Time from periapsis to apoapsis by quadrature of r^2 / h over the true anomaly."""
    a = (rp + ra) / 2
    e = (ra - rp) / (ra + rp)
    p = a * (1 - e * e)
    h = mp.sqrt(mu * p)
    return mp.quad(lambda x: (p / (1 + e * mp.cos(x))) ** 2 / h, [0, mp.pi / 2, mp.pi])


def visviva(r: mpf, a: mpf, mu: mpf) -> mpf:
    """Speed from the vis-viva relation."""
    return mp.sqrt(mu * (2 / r - 1 / a))


def s_hohmann(r1: mpf, r2: mpf, mu: mpf) -> dict:
    """Vis-viva speeds and the quadrature of the half period."""
    a = (r1 + r2) / 2
    return {
        "dv1": visviva(r1, a, mu) - visviva(r1, r1, mu),
        "dv2": visviva(r2, r2, mu) - visviva(r2, a, mu),
        "tof": half_period(min(r1, r2), max(r1, r2), mu),
    }


def o_bielliptic(r1: mpf, rb: mpf, r2: mpf, mu: mpf) -> dict:
    """Textbook bi-elliptic relations."""
    v1 = mp.sqrt(mu / r1)
    v2 = mp.sqrt(mu / r2)
    va1 = mp.sqrt(2 * mu * r1 / (rb * (r1 + rb)))
    va2 = mp.sqrt(2 * mu * r2 / (rb * (r2 + rb)))
    return {
        "dv1": v1 * (mp.sqrt(2 * rb / (r1 + rb)) - 1),
        "dv2": va2 - va1,
        "dv3": v2 * (1 - mp.sqrt(2 * rb / (r2 + rb))),
        "tof": mp.pi * (mp.sqrt(((r1 + rb) / 2) ** 3 / mu) + mp.sqrt(((r2 + rb) / 2) ** 3 / mu)),
    }


def s_bielliptic(r1: mpf, rb: mpf, r2: mpf, mu: mpf) -> dict:
    """Vis-viva speeds and quadrature of the two half periods."""
    a1, a2 = (r1 + rb) / 2, (r2 + rb) / 2
    t = (half_period(r1, rb, mu) if rb > r1 else mp.pi * mp.sqrt(r1**3 / mu)) + (
        half_period(r2, rb, mu) if rb > r2 else mp.pi * mp.sqrt(r2**3 / mu)
    )
    return {
        "dv1": visviva(r1, a1, mu) - visviva(r1, r1, mu),
        "dv2": visviva(rb, a2, mu) - visviva(rb, a1, mu),
        "dv3": visviva(r2, r2, mu) - visviva(r2, a2, mu),
        "tof": t,
    }


def o_plane_change(v: mpf, angle: mpf) -> mpf:
    """2 v sin(angle / 2)."""
    return 2 * v * mp.sin(angle / 2)


def s_plane_change(v: mpf, angle: mpf) -> mpf:
    """Law of cosines."""
    return mp.sqrt(2 * v * v * (1 - mp.cos(angle)))


def o_combined_plane_change(v1: mpf, v2: mpf, angle: mpf) -> mpf:
    """Law of cosines."""
    return mp.sqrt(v1 * v1 + v2 * v2 - 2 * v1 * v2 * mp.cos(angle))


def s_combined_plane_change(v1: mpf, v2: mpf, angle: mpf) -> mpf:
    """Norm of the difference of the two velocity vectors."""
    return norm([v2 * mp.cos(angle) - v1, v2 * mp.sin(angle), mpf(0)])


# Section: J2.


def o_j2_rates(a: mpf, e: mpf, i: mpf, *body: mpf) -> dict:
    """First-order secular rates; body is (mu, j2, r_eq)."""
    mu, j2, r_eq = body
    n = mp.sqrt(mu / a**3)
    p = a * (1 - e * e)
    K = mpf(3) / 2 * n * j2 * (r_eq / p) ** 2
    return {
        "raan_dot": -K * mp.cos(i),
        "argp_dot": K / 2 * (5 * mp.cos(i) ** 2 - 1),
        "mean_anomaly_dot": n + K / 2 * mp.sqrt(1 - e * e) * (3 * mp.cos(i) ** 2 - 1),
    }


def averaged_j2(a: mpf, e: mpf, i: mpf, *body: mpf) -> mpf:
    """Orbit average of the J2 disturbing function by quadrature over the true anomaly.

    body is (mu, j2, r_eq).
    """
    mu, j2, r_eq = body
    p = a * (1 - e * e)
    eta = mp.sqrt(1 - e * e)

    def integrand(x: mpf) -> mpf:
        r = p / (1 + e * mp.cos(x))
        sphi = mp.sin(i) * mp.sin(x)
        return -mu * j2 * r_eq**2 / (2 * r**3) * (3 * sphi**2 - 1) * r**2 / (a**2 * eta)

    return mp.quad(integrand, [0, mp.pi / 2, mp.pi, 3 * mp.pi / 2, 2 * mp.pi]) / (2 * mp.pi)


def s_j2_rates(a: mpf, e: mpf, i: mpf, *body: mpf) -> dict:
    """Lagrange planetary equations with the averaged disturbing function (numerical)."""
    mu, j2, r_eq = body
    if e == 0 or mp.sin(i) == 0 or j2 == 0:
        return None
    n = mp.sqrt(mu / a**3)
    eta = mp.sqrt(1 - e * e)
    dRa = mp.diff(lambda x: averaged_j2(x, e, i, mu, j2, r_eq), a)
    dRe = mp.diff(lambda x: averaged_j2(a, x, i, mu, j2, r_eq), e)
    dRi = mp.diff(lambda x: averaged_j2(a, e, x, mu, j2, r_eq), i)
    raan = dRi / (n * a * a * eta * mp.sin(i))
    argp = eta / (n * a * a * e) * dRe - mp.cos(i) * raan
    mdot = n - 2 / (n * a) * dRa - eta**2 / (n * a * a * e) * dRe
    return {"raan_dot": raan, "argp_dot": argp, "mean_anomaly_dot": mdot}


def o_sun_synchronous_inclination(a: mpf, e: mpf, rate: mpf, *body: mpf) -> mpf:
    """acos(-rate / K); body is (mu, j2, r_eq)."""
    mu, j2, r_eq = body
    n = mp.sqrt(mu / a**3)
    p = a * (1 - e * e)
    K = mpf(3) / 2 * n * j2 * (r_eq / p) ** 2
    if K == 0 or abs(rate / K) > 1:
        raise NoValueError
    return mp.acos(-rate / K)


def s_sun_synchronous_inclination(a: mpf, e: mpf, rate: mpf, *body: mpf) -> mpf:
    """Root of raan_dot(i) = rate by bisection on [0, pi]; body is (mu, j2, r_eq)."""
    mu, j2, r_eq = body

    def f(i: mpf) -> mpf:
        return o_j2_rates(a, e, i, mu, j2, r_eq)["raan_dot"] - rate

    lo, hi = mpf(0), mp.pi
    if f(lo) * f(hi) > 0:
        return None
    return bisect_root(f, lo, hi)


# Section: route X (float64).


def _x_true_from_eccentric(a: list[float]) -> float:
    E, e = a
    nu = 2 * np.arctan2(np.sqrt(1 + e) * np.sin(E / 2), np.sqrt(1 - e) * np.cos(E / 2))
    return float(nu + 2 * np.pi * np.round((E - nu) / (2 * np.pi)))


def _x_eccentric_from_true(a: list[float]) -> float:
    nu, e = a
    E = 2 * np.arctan2(np.sqrt(1 - e) * np.sin(nu / 2), np.sqrt(1 + e) * np.cos(nu / 2))
    return float(E + 2 * np.pi * np.round((nu - E) / (2 * np.pi)))


def _x_true_from_hyperbolic(a: list[float]) -> float:
    H, e = a
    return float(2 * np.arctan(np.sqrt((e + 1) / (e - 1)) * np.tanh(H / 2)))


def _x_hyperbolic_from_true(a: list[float]) -> float:
    nu, e = a
    return float(2 * np.arctanh(np.sqrt((e - 1) / (e + 1)) * np.tan(nu / 2)))


def _x_combined_plane_change(a: list[float]) -> float:
    v1, v2, t = a
    return float(np.sqrt(v1 * v1 + v2 * v2 - 2 * v1 * v2 * np.cos(t)))


def _x_parabolic_mean_from_true(a: list[float]) -> float:
    d = np.tan(a[0] / 2)
    return float(d + d**3 / 3)


def _x_true_from_parabolic_mean(a: list[float]) -> float:
    m = a[0]
    d = optimize.brentq(lambda x: x + x**3 / 3 - m, -abs(m) - 2, abs(m) + 2)
    return float(2 * np.arctan(d))


_X_SCALAR = {
    "true_from_eccentric": _x_true_from_eccentric,
    "eccentric_from_true": _x_eccentric_from_true,
    "mean_from_eccentric": lambda a: float(a[0] - a[1] * np.sin(a[0])),
    "true_from_hyperbolic": _x_true_from_hyperbolic,
    "hyperbolic_from_true": _x_hyperbolic_from_true,
    "mean_from_hyperbolic": lambda a: float(a[1] * np.sinh(a[0]) - a[0]),
    "stumpff_c2": lambda a: x_stumpff(a[0], 2),
    "stumpff_c3": lambda a: x_stumpff(a[0], 3),
    "plane_change": lambda a: float(2 * a[0] * np.sin(a[1] / 2)),
    "combined_plane_change": _x_combined_plane_change,
    "parabolic_mean_from_true": _x_parabolic_mean_from_true,
    "true_from_parabolic_mean": _x_true_from_parabolic_mean,
}


def x_scalar(name: str, args: Sequence[float]) -> float | None:
    """Numpy float64 of the textbook forms of the scalar functions."""
    a = [float(x) for x in args]
    fn = _X_SCALAR.get(name)
    if fn is None:
        return None
    with np.errstate(all="ignore"):
        return fn(a)


def x_stumpff(psi: float, which: int) -> float:
    """Textbook forms of c2 and c3 in float64."""
    if psi > 0:
        s = math.sqrt(psi)
        return (1 - math.cos(s)) / psi if which == 2 else (s - math.sin(s)) / (psi * s)
    if psi < 0:
        s = math.sqrt(-psi)
        with np.errstate(all="ignore"):
            ch, sh = np.cosh(s), np.sinh(s)
        return float((ch - 1) / -psi) if which == 2 else float((sh - s) / (-psi * s))
    return 0.5 if which == 2 else 1 / 6


def _x_eccentric_from_mean(a: list[float]) -> float | None:
    M, e = a
    return optimize.brentq(lambda E: E - e * math.sin(E) - M, M - 1.1, M + 1.1, xtol=1e-300)


def _x_hyperbolic_from_mean(a: list[float]) -> float | None:
    M, e = a
    if abs(M) > 1e300:
        return None
    hi = abs(M) / (e - 1) if e > 1 + 1e-3 else 1e3
    hi = min(hi, 800.0)

    def f(H: float) -> float:
        return e * math.sinh(H) - H - abs(M)

    if f(hi) < 0:
        return None
    return math.copysign(optimize.brentq(f, 0.0, hi, xtol=1e-300), M)


def _x_universal_anomaly(a: list[float]) -> float | None:
    r0, rv0, alpha, dt, mu = a

    def t(chi: float) -> float:
        psi = alpha * chi * chi
        return (
            rv0 / math.sqrt(mu) * chi**2 * x_stumpff(psi, 2)
            + (1 - alpha * r0) * chi**3 * x_stumpff(psi, 3)
            + r0 * chi
            - math.sqrt(mu) * dt
        )

    if dt == 0:
        return 0.0
    hi = math.sqrt(mu) * dt / r0
    for _ in range(200):
        if t(hi) * math.copysign(1, dt) >= 0:
            break
        hi *= 2
    return optimize.brentq(t, 0.0, hi, xtol=1e-300)


_X_SOLVE = {
    "eccentric_from_mean": _x_eccentric_from_mean,
    "hyperbolic_from_mean": _x_hyperbolic_from_mean,
    "universal_anomaly": _x_universal_anomaly,
}


def x_solve(name: str, args: Sequence[float]) -> float | None:
    """scipy.optimize.brentq of the Kepler equations in float64."""
    fn = _X_SOLVE.get(name)
    if fn is None:
        return None
    return fn([float(x) for x in args])


def x_propagate(r: Sequence[float], v: Sequence[float], dt: float, mu: float) -> dict | None:
    """Scipy solve_ivp (DOP853) of the two-body equations in float64."""

    def rhs(_t: float, y: np.ndarray) -> np.ndarray:
        rr = np.linalg.norm(y[:3]) ** 3
        return np.concatenate([y[3:], -mu * y[:3] / rr])

    if dt == 0:
        return state_dict(list(r), list(v))
    sol = integrate.solve_ivp(
        rhs, (0.0, dt), [*r, *v], method="DOP853", rtol=1e-13, atol=1e-14 * float(np.linalg.norm(r))
    )
    if not sol.success:
        return None
    y = sol.y[:, -1]
    return state_dict(list(y[:3]), list(y[3:]))


def np_rot(raan: float, i: float, argp: float) -> np.ndarray:
    """Rotation matrix R3(-raan) R1(-i) R3(-argp) of the perifocal frame."""

    def r3(x: float) -> np.ndarray:
        return np.array([[math.cos(x), -math.sin(x), 0], [math.sin(x), math.cos(x), 0], [0, 0, 1]])

    def r1(x: float) -> np.ndarray:
        return np.array([[1, 0, 0], [0, math.cos(x), -math.sin(x)], [0, math.sin(x), math.cos(x)]])

    return r3(raan) @ r1(i) @ r3(argp)


def np_classical_to_state(el: Sequence[float], mu: float) -> dict:
    """Textbook perifocal vectors and the rotation matrix."""
    p, e, i, raan, argp, nu = el
    r = p / (1 + e * math.cos(nu))
    rp = np.array([r * math.cos(nu), r * math.sin(nu), 0.0])
    vp = math.sqrt(mu / p) * np.array([-math.sin(nu), e + math.cos(nu), 0.0])
    m = np_rot(raan, i, argp)
    return state_dict(list(m @ rp), list(m @ vp))


def np_state_to_classical(r: Sequence[float], v: Sequence[float], mu: float) -> dict:
    """Textbook vector algorithm with acos and quadrant checks."""
    r, v = np.array(r), np.array(v)
    h = np.cross(r, v)
    n = np.array([-h[1], h[0], 0.0])
    rn, hn, nn = np.linalg.norm(r), np.linalg.norm(h), np.linalg.norm(n)
    ev = ((v @ v - mu / rn) * r - (r @ v) * v) / mu
    e = float(np.linalg.norm(ev))
    i = math.acos(max(-1.0, min(1.0, h[2] / hn)))
    raan = 0.0 if nn == 0 else math.atan2(n[1], n[0]) % (2 * math.pi)
    xh = np.array([1.0, 0.0, 0.0]) if nn == 0 else n / nn
    yh = np.cross(h / hn, xh)
    argp = 0.0 if e == 0 else math.atan2(ev @ yh, ev @ xh) % (2 * math.pi)
    u = math.atan2(r @ yh, r @ xh)
    nu = (u - argp + math.pi) % (2 * math.pi) - math.pi
    return {"p": float(hn * hn / mu), "e": e, "i": i, "raan": raan, "argp": argp, "nu": nu}


def np_classical_to_equinoctial(el: Sequence[float]) -> dict:
    """Textbook relations in float64."""
    p, e, i, raan, argp, nu = el
    t = math.tan(i / 2)
    return {
        "p": p,
        "f": e * math.cos(argp + raan),
        "g": e * math.sin(argp + raan),
        "h": t * math.cos(raan),
        "k": t * math.sin(raan),
        "l": raan + argp + nu,
    }


def np_equinoctial_to_classical(q: Sequence[float]) -> dict:
    """Textbook relations in float64."""
    p, f, g, h, k, L = q
    raan = math.atan2(k, h) % (2 * math.pi)
    lp = math.atan2(g, f)
    return {
        "p": p,
        "e": math.hypot(f, g),
        "i": 2 * math.atan(math.hypot(h, k)),
        "raan": raan,
        "argp": (lp - raan) % (2 * math.pi),
        "nu": (L - lp + math.pi) % (2 * math.pi) - math.pi,
    }


def np_lambert(
    r1: Sequence[float], r2: Sequence[float], tof: float, mu: float, *, prograde: bool
) -> dict | None:
    """Universal-variable Lambert method in float64 with scipy brentq."""
    r1, r2 = np.array(r1), np.array(r2)
    n1, n2 = np.linalg.norm(r1), np.linalg.norm(r2)
    cz = np.cross(r1, r2)[2]
    dnu = math.acos(max(-1.0, min(1.0, (r1 @ r2) / (n1 * n2))))
    if (cz < 0) == prograde:
        dnu = 2 * math.pi - dnu
    A = math.sin(dnu) * math.sqrt(n1 * n2 / (1 - math.cos(dnu)))

    def y(psi: float) -> float:
        return n1 + n2 + A * (psi * x_stumpff(psi, 3) - 1) / math.sqrt(x_stumpff(psi, 2))

    def t(psi: float) -> float:
        yy = y(psi)
        if yy < 0:
            return -tof
        chi = math.sqrt(yy / x_stumpff(psi, 2))
        return (chi**3 * x_stumpff(psi, 3) + A * math.sqrt(yy)) / math.sqrt(mu) - tof

    lo, hi = -4 * math.pi**2, 4 * math.pi**2 * (1 - 1e-12)
    while t(lo) > 0:
        lo *= 2
    if t(hi) < 0:
        return None
    psi = optimize.brentq(t, lo, hi, xtol=1e-15, rtol=1e-15)
    yy = y(psi)
    f, g, gd = 1 - yy / n1, A * math.sqrt(yy / mu), 1 - yy / n2
    v1, v2 = (r2 - f * r1) / g, (gd * r2 - r1) / g
    return dict(zip(LAMBERT, [*v1, *v2], strict=True))


def np_hohmann(r1: float, r2: float, mu: float) -> dict:
    """Textbook relations in float64."""
    s = r1 + r2
    return {
        "dv1": math.sqrt(mu / r1) * (math.sqrt(2 * r2 / s) - 1),
        "dv2": math.sqrt(mu / r2) * (1 - math.sqrt(2 * r1 / s)),
        "tof": math.pi * math.sqrt((s / 2) ** 3 / mu),
    }


def np_bielliptic(r1: float, rb: float, r2: float, mu: float) -> dict:
    """Textbook relations in float64 (vis-viva)."""
    a1, a2 = (r1 + rb) / 2, (r2 + rb) / 2

    def vv(r: float, a: float) -> float:
        return math.sqrt(mu * (2 / r - 1 / a))

    return {
        "dv1": vv(r1, a1) - vv(r1, r1),
        "dv2": vv(rb, a2) - vv(rb, a1),
        "dv3": vv(r2, r2) - vv(r2, a2),
        "tof": math.pi * (math.sqrt(a1**3 / mu) + math.sqrt(a2**3 / mu)),
    }


def np_j2_rates(a: float, e: float, i: float, *body: float) -> dict:
    """Textbook relations in float64; body is (mu, j2, r_eq)."""
    mu, j2, r_eq = body
    n = math.sqrt(mu / a**3)
    p = a * (1 - e * e)
    K = 1.5 * n * j2 * (r_eq / p) ** 2
    return {
        "raan_dot": -K * math.cos(i),
        "argp_dot": K / 2 * (5 * math.cos(i) ** 2 - 1),
        "mean_anomaly_dot": n + K / 2 * math.sqrt(1 - e * e) * (3 * math.cos(i) ** 2 - 1),
    }


def np_sun_synchronous_inclination(a: float, e: float, rate: float, *body: float) -> float | None:
    """Textbook relation in float64; body is (mu, j2, r_eq)."""
    mu, j2, r_eq = body
    n = math.sqrt(mu / a**3)
    p = a * (1 - e * e)
    c = -rate / (1.5 * n * j2 * (r_eq / p) ** 2)
    return math.acos(c) if abs(c) <= 1 else None
