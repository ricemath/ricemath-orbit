//! The modified equinoctial elements: conversions with a state and with the classical elements.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names; variant: the field of the result (`r_x` .. `v_z`, `p f g h k l`, or
//! `p e i raan argp nu`); arguments: the fields of the input struct in declaration order, then
//! `mu` where the signature has it.
//!
//! Inputs, checked first in this order: `Equinoctial`: `p` finite and greater than 0, `f`, `g`,
//! `h`, `k`, `l` finite; `Classical`: as in `crate::classical` (`p`, `e`, `i` in `[0, pi]`,
//! `raan`, `argp`, `nu`); `State`: each part finite, `r` not the zero vector (names `"r"`,
//! `"v"`); `mu` finite and greater than 0. Names: the field names.
//!
//! Method (design point C6 of `PLAN.md`). Frame vectors with `s2 = 1 + h^2 + k^2`:
//! `fhat = [1 - k^2 + h^2, 2 h k, -2 k] / s2`, `ghat = [2 h k, 1 + k^2 - h^2, 2 h] / s2`.
//!
//! 1. `equinoctial_to_state`: `w = 1 + f cos l + g sin l`; `w <= 0` gives `Error::NoValue`;
//!    `r = p / w`; position `r (cos l fhat + sin l ghat)`; velocity
//!    `sqrt(mu / p) (-(g + sin l) fhat + (f + cos l) ghat)`.
//! 2. `state_to_equinoctial`: `hv = r x v`, `hn = |hv|`; `hn == 0` gives `Error::NoValue`.
//!    `c = hn + hz` when `hz >= 0`, else `c = (hx^2 + hy^2) / (hn - hz)` (the same value without
//!    cancellation); `c == 0` (`i = pi`) gives `Error::NoValue`. `h = -hy / c`, `k = hx / c`,
//!    `p = hn^2 / mu`; `ev = (v x hv) / mu - r / |r|`; `f = ev . fhat`, `g = ev . ghat`;
//!    `l = atan2(r . ghat, r . fhat)` in `[0, 2 pi)` (rule of `crate::classical`).
//! 3. `classical_to_equinoctial`: `i == pi` gives `Error::NoValue`; `t = tan(i / 2)`,
//!    `lp = argp + raan`; `f = e cos lp`, `g = e sin lp`, `h = t cos raan`, `k = t sin raan`,
//!    `l = raan + argp + nu` (no reduction).
//! 4. `equinoctial_to_classical`: `e = hypot(f, g)`, `t = hypot(h, k)`, `i = 2 atan(t)`;
//!    `raan = atan2(k, h)` (0 when `t == 0`); `lp = atan2(g, f)` (0 when `e == 0`);
//!    `argp = lp - raan` and `raan` in `[0, 2 pi)`, `nu = l - lp` in `(-pi, pi]`.
//!
//! The tolerance of the rows is `k = 128` (state functions) and `k = 64` (element functions)
//! times `eps` times the condition scale of the row.

use crate::Error;
use crate::error::{check_finite, invalid, no_value, value};
use crate::float::Float;
use crate::types::{Classical, Equinoctial, State};
use crate::vector::{add, cross, dot, norm, scale, sub};

fn positive<T: Float>(name: &'static str, x: T) -> Result<(), Error> {
    if x.is_finite() && x > T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and greater than 0"))
    }
}

fn check_elements<T: Float>(q: Equinoctial<T>) -> Result<(), Error> {
    positive("p", q.p)?;
    for (name, x) in [("f", q.f), ("g", q.g), ("h", q.h), ("k", q.k), ("l", q.l)] {
        check_finite(name, x)?;
    }
    Ok(())
}

fn checked_elements<T: Float>(q: Equinoctial<T>) -> Result<Equinoctial<T>, Error> {
    for x in [q.p, q.f, q.g, q.h, q.k, q.l] {
        value(x)?;
    }
    Ok(q)
}

fn frame<T: Float>(h: T, k: T) -> ([T; 3], [T; 3]) {
    let s2 = T::ONE + h * h + k * k;
    (
        scale(
            T::ONE / s2,
            [T::ONE - k * k + h * h, T::TWO * h * k, -T::TWO * k],
        ),
        scale(
            T::ONE / s2,
            [T::TWO * h * k, T::ONE + k * k - h * h, T::TWO * h],
        ),
    )
}

fn wrap_positive<T: Float>(x: T) -> T {
    // atan2 reduces arbitrary finite angles without a quotient that can overflow.
    let a = x.sin().atan2(x.cos());
    let b = if a < T::ZERO { a + T::TAU } else { a };
    if b >= T::TAU || b == T::ZERO {
        T::ZERO
    } else {
        b
    }
}

fn wrap_signed<T: Float>(x: T) -> T {
    let a = x.sin().atan2(x.cos());
    if a <= -T::PI { T::PI } else { a }
}

/// Converts elements with `r = p / w`, `w = 1 + f cos(l) + g sin(l)` and the
/// equinoctial frame velocity `sqrt(mu/p) (-(g + sin(l)) fhat + (f + cos(l)) ghat)`.
/// Inputs require finite fields, `p > 0` and finite `mu > 0`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid fields or `mu`, and [`Error::NoValue`]
/// for `w <= 0` or a result outside the finite range of the type.
///
/// # Example
/// ```
/// use ricemath_orbit::Equinoctial;
/// let q = Equinoctial { p: 1.0_f64, f: 0.0, g: 0.0, h: 0.0, k: 0.0, l: 0.0 };
/// let s = ricemath_orbit::equinoctial::equinoctial_to_state(q, 1.0)?;
/// assert_eq!(s.r, [1.0, 0.0, 0.0]);
/// # Ok::<(), ricemath_orbit::Error>(())
/// ```
pub fn equinoctial_to_state<T: Float>(elements: Equinoctial<T>, mu: T) -> Result<State<T>, Error> {
    check_elements(elements)?;
    positive("mu", mu)?;
    let Equinoctial { p, f, g, h, k, l } = elements;
    let (cl, sl) = (l.cos(), l.sin());
    let w = T::ONE + f * cl + g * sl;
    if w <= T::ZERO {
        return Err(no_value("no point of the conic at this longitude"));
    }
    let (fhat, ghat) = frame(h, k);
    let r = scale(p / w, add(scale(cl, fhat), scale(sl, ghat)));
    let v = scale(
        (mu / p).sqrt(),
        add(scale(-(g + sl), fhat), scale(f + cl, ghat)),
    );
    for x in r.into_iter().chain(v) {
        value(x)?;
    }
    Ok(State { r, v })
}

/// Converts a state using angular momentum `hv = r x v`, `p = |hv|^2 / mu`
/// and projections of the eccentricity vector on the equinoctial frame.
/// The longitude is in `[0, 2 pi)`. Position must be nonzero, all components finite,
/// and `mu` finite and positive.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid `r`, `v` or `mu`, and
/// [`Error::NoValue`] for radial motion, inclination pi or a nonfinite result.
///
/// # Example
/// ```
/// use ricemath_orbit::State;
/// let s = State { r: [1.0_f64, 0.0, 0.0], v: [0.0, 1.0, 0.0] };
/// let q = ricemath_orbit::equinoctial::state_to_equinoctial(s, 1.0)?;
/// assert_eq!(q.p, 1.0);
/// assert_eq!(q.f, 0.0);
/// # Ok::<(), ricemath_orbit::Error>(())
/// ```
pub fn state_to_equinoctial<T: Float>(state: State<T>, mu: T) -> Result<Equinoctial<T>, Error> {
    for x in state.r {
        check_finite("r", x)?;
    }
    let rn = norm(state.r);
    if rn == T::ZERO {
        return Err(invalid("r", "must be nonzero"));
    }
    for x in state.v {
        check_finite("v", x)?;
    }
    positive("mu", mu)?;
    let hv = cross(state.r, state.v);
    let hn = norm(hv);
    if hn == T::ZERO {
        return Err(no_value("radial motion has no orbital frame"));
    }
    let [hx, hy, hz] = hv;
    let c = if hz >= T::ZERO {
        hn + hz
    } else {
        (hx * hx + hy * hy) / (hn - hz)
    };
    if c == T::ZERO {
        return Err(no_value("inclination pi has no equinoctial frame"));
    }
    let (h, k) = (-hy / c, hx / c);
    let (fhat, ghat) = frame(h, k);
    let ev = sub(
        scale(T::ONE / mu, cross(state.v, hv)),
        scale(T::ONE / rn, state.r),
    );
    let a = dot(state.r, ghat).atan2(dot(state.r, fhat));
    let l = if a < T::ZERO { a + T::TAU } else { a };
    checked_elements(Equinoctial {
        p: hn * hn / mu,
        f: dot(ev, fhat),
        g: dot(ev, ghat),
        h,
        k,
        l: if l >= T::TAU || l == T::ZERO {
            T::ZERO
        } else {
            l
        },
    })
}

/// Converts with `f = e cos(argp + raan)`, `g = e sin(argp + raan)`,
/// `h = tan(i/2) cos(raan)` and `k = tan(i/2) sin(raan)`; `l` keeps its turns.
/// Fields must be finite, `p > 0`, `e >= 0` and `i` in `[0, pi]`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for an invalid field and [`Error::NoValue`]
/// for inclination pi or a nonfinite result.
///
/// # Example
/// ```
/// use ricemath_orbit::Classical;
/// let c = Classical { p: 1.0_f64, e: 0.5, i: 0.0, raan: 0.0, argp: 0.0, nu: 0.0 };
/// let q = ricemath_orbit::equinoctial::classical_to_equinoctial(c)?;
/// assert_eq!(q.f, 0.5);
/// # Ok::<(), ricemath_orbit::Error>(())
/// ```
pub fn classical_to_equinoctial<T: Float>(elements: Classical<T>) -> Result<Equinoctial<T>, Error> {
    let Classical {
        p,
        e,
        i,
        raan,
        argp,
        nu,
    } = elements;
    positive("p", p)?;
    if !(e.is_finite() && e >= T::ZERO) {
        return Err(invalid("e", "must be finite and at least 0"));
    }
    if !(i.is_finite() && i >= T::ZERO && i.to_f64() <= core::f64::consts::PI) {
        return Err(invalid("i", "must be finite and in [0, pi]"));
    }
    check_finite("raan", raan)?;
    check_finite("argp", argp)?;
    check_finite("nu", nu)?;
    if i == T::PI {
        return Err(no_value("inclination pi has no equinoctial frame"));
    }
    let t = (i * T::HALF).tan();
    let lp = argp + raan;
    checked_elements(Equinoctial {
        p,
        f: e * lp.cos(),
        g: e * lp.sin(),
        h: t * raan.cos(),
        k: t * raan.sin(),
        l: raan + argp + nu,
    })
}

/// Converts with `e = hypot(f, g)`, `i = 2 atan(hypot(h, k))` and
/// the node and periapsis longitudes from `atan2`. Inputs require finite fields and `p > 0`.
/// Node and periapsis argument are in `[0, 2 pi)`, true anomaly in `(-pi, pi]`;
/// the node is zero when `h = k = 0`, and periapsis longitude is zero when `e = 0`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid fields or [`Error::NoValue`]
/// for a nonfinite result.
///
/// # Example
/// ```
/// use ricemath_orbit::Equinoctial;
/// let q = Equinoctial { p: 1.0_f64, f: 0.5, g: 0.0, h: 0.0, k: 0.0, l: 0.0 };
/// let c = ricemath_orbit::equinoctial::equinoctial_to_classical(q)?;
/// assert_eq!(c.e, 0.5);
/// # Ok::<(), ricemath_orbit::Error>(())
/// ```
pub fn equinoctial_to_classical<T: Float>(elements: Equinoctial<T>) -> Result<Classical<T>, Error> {
    check_elements(elements)?;
    let Equinoctial { p, f, g, h, k, l } = elements;
    let e = value(f.hypot(g))?;
    let t = h.hypot(k);
    let raan = if t == T::ZERO {
        T::ZERO
    } else {
        wrap_positive(k.atan2(h))
    };
    let lp = if e == T::ZERO { T::ZERO } else { g.atan2(f) };
    Ok(Classical {
        p,
        e,
        i: T::TWO * t.atan(),
        raan,
        argp: wrap_positive(lp - raan),
        nu: wrap_signed(l - lp),
    })
}
