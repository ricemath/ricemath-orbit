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
//! 3. `classical_to_equinoctial`: `t = tan(i / 2)`, `lp = argp + raan`; `f = e cos lp`,
//!    `g = e sin lp`, `h = t cos raan`, `k = t sin raan`, `l = raan + argp + nu` (no
//!    reduction). True inclination pi is not a valid float: `f64::PI` is below pi, so `t`
//!    is finite there, and `f32::PI` fails the input check. A non-finite result gives
//!    `Error::NoValue`.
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

pub use crate::equinoctial_u::{
    EquinoctialPropagated, EquinoctialU, classical_to_equinoctial_propagate,
    classical_to_equinoctial_u, eccentric_longitude_from_mean_propagate,
    eccentric_longitude_from_mean_u, equinoctial_to_classical_propagate,
    equinoctial_to_classical_u, equinoctial_to_state_propagate, equinoctial_to_state_u,
    mean_longitude_from_true_propagate, mean_longitude_from_true_u,
    true_longitude_from_mean_propagate, true_longitude_from_mean_u,
};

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
    let inverse = T::ONE / (T::ONE + h * h + k * k);
    let fhat = [T::ONE - k * k + h * h, T::TWO * h * k, -T::TWO * k];
    let ghat = [T::TWO * h * k, T::ONE + k * k - h * h, T::TWO * h];
    (scale(inverse, fhat), scale(inverse, ghat))
}

fn wrap_positive<T: Float>(x: T) -> T {
    // atan2 reduces arbitrary finite angles without a quotient that can overflow.
    let a = x.sin().atan2(x.cos());
    let b = if a < T::ZERO { a + T::TAU } else { a };
    if b >= T::TAU { T::ZERO } else { b.abs() }
}

fn wrap_signed<T: Float>(x: T) -> T {
    let a = x.sin().atan2(x.cos());
    if a <= -T::PI { T::PI } else { a }
}

/// Converts elements using `r = p / (1 + f cos(l) + g sin(l))` and the frame above.
/// All fields must be finite, with `p > 0` and finite `mu > 0`.
/// Use it when your data uses modified equinoctial elements.
///
/// # Usage
///
/// Use this to obtain a Cartesian state without classical circular/equatorial
/// angle singularities; use [`crate::classical_to_state`] for classical inputs.
/// All fields must be finite: `p > 0` in `L`, dimensionless `f`, `g`, `h`, `k`,
/// and longitude `l` in radians. Finite `mu > 0` is in `L^3 / t^2`; output position
/// is in `L` and velocity in `L / t`.
/// Do not pass degrees or a longitude with `1 + f cos(l) + g sin(l) <= 0`.
/// This element set is singular at inclination pi.
///
/// # Precision and provenance
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/equinoctial.yaml`; no text source read); locator: missing.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for a nonfinite field, `p <= 0`, or nonfinite
/// or nonpositive `mu`, checked in field order then `mu`.
/// Returns [`Error::NoValue`] when `w = 1 + f cos(l) + g sin(l) <= 0`, or when
/// an output component is nonfinite, including overflow in the frame calculation.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::equinoctial_to_state;
/// use ricemath_orbit::Equinoctial;
/// let q = Equinoctial { p: 1.0_f64, f: 0.0, g: 0.0, h: 0.0, k: 0.0, l: 0.0 };
/// let s = equinoctial_to_state(q, 1.0).unwrap();
/// assert_eq!(s.r, [1.0, 0.0, 0.0]);
/// ```
///
/// # See also
///
/// [`state_to_equinoctial`] is the inverse; [`crate::classical_to_state`] accepts
/// classical elements; [`equinoctial_to_classical`] changes element sets.
///
/// # References
///
/// - Walker et al. (1985), A set of modified equinoctial orbit elements, locator missing; role: formula; read: none.
/// - Vallado (2013), Fundamentals of Astrodynamics and Applications, locator missing; role: formula; read: none.
/// - Method: `docs/methods/equinoctial.md#equinoctial_to_state`.
/// - Gap: no source was read: the paper is named with locator missing.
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

/// Converts a state by `p = |r x v|^2 / mu` and eccentricity projections on the frame above.
/// Longitude is in `[0, 2 pi)`. Components must be finite, `r` nonzero, and `mu > 0` finite.
/// Use it to avoid poorly defined classical orientation angles.
///
/// # Usage
///
/// Use this to recover elements smoothly through circular and equatorial motion;
/// use [`crate::state_to_classical`] when classical orientation angles are needed.
/// Position must be finite and nonzero in `L`, velocity finite in `L / t`, and
/// `mu` finite and positive in `L^3 / t^2`. Output `p` is in `L`, `f`, `g`, `h`, `k`
/// are dimensionless, and longitude `l` is in `[0, 2 pi)` radians.
/// Do not mix length units. Radial motion and inclination pi have no frame in
/// this element set; the classical set can represent a nonradial orbit at pi.
///
/// # Precision and provenance
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/equinoctial.yaml`; no text source read); locator: missing.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite or zero position, nonfinite
/// velocity, or nonfinite or nonpositive `mu`, checked in that order.
/// Returns [`Error::NoValue`] for zero angular momentum (radial motion), a zero
/// frame denominator (inclination pi), or a nonfinite output field.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::state_to_equinoctial;
/// use ricemath_orbit::State;
/// let s = State { r: [1.0_f64, 0.0, 0.0], v: [0.0, 1.0, 0.0] };
/// let q = state_to_equinoctial(s, 1.0).unwrap();
/// assert_eq!((q.p, q.f), (1.0, 0.0));
/// ```
///
/// # See also
///
/// [`equinoctial_to_state`] reconstructs a state; [`crate::state_to_classical`]
/// returns classical elements; [`equinoctial_to_classical`] converts the result.
///
/// # References
///
/// - Walker et al. (1985), A set of modified equinoctial orbit elements, locator missing; role: formula; read: none.
/// - Vallado (2013), Fundamentals of Astrodynamics and Applications, locator missing; role: formula; read: none.
/// - Method: `docs/methods/equinoctial.md#state_to_equinoctial`.
/// - Gap: no source was read: the paper is named with locator missing.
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
        l: if l >= T::TAU { T::ZERO } else { l.abs() },
    })
}

/// Converts with `f = e cos(argp + raan)`, `g = e sin(argp + raan)`,
/// `h = tan(i/2) cos(raan)` and `k = tan(i/2) sin(raan)`; `l` keeps its turns.
/// Fields must be finite, `p > 0`, `e >= 0` and `i` in `[0, pi]`.
/// Use it before calculations that need those coordinates.
///
/// # Usage
///
/// Use this to change element sets without computing a state; use
/// [`crate::classical_to_state`] when position and velocity are needed.
/// All fields must be finite: `p > 0` in `L`, dimensionless `e >= 0`, `i` in
/// `[0, pi]`, and `raan`, `argp`, `nu` in radians. Output `p` retains its units;
/// `f`, `g`, `h`, `k` are dimensionless and `l = raan + argp + nu` keeps its turns.
/// Do not pass degrees. The set is singular at true inclination pi: `f64::PI`
/// lies below pi and is accepted, while `f32::PI` lies above pi and is rejected.
///
/// # Precision and provenance
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/equinoctial.yaml`; no text source read); locator: missing.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for a nonfinite field, `p <= 0`, `e < 0`,
/// or `i` outside `[0, pi]`, checked in field order. In particular, `f32::PI`
/// is rejected as an inclination. Returns [`Error::NoValue`] for a nonfinite
/// output field, including overflow in the sums of input angles.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::classical_to_equinoctial;
/// use ricemath_orbit::Classical;
/// let c = Classical { p: 1.0_f64, e: 0.5, i: 0.0, raan: 0.0, argp: 0.0, nu: 0.0 };
/// let q = classical_to_equinoctial(c).unwrap();
/// assert_eq!(q.f, 0.5);
/// ```
///
/// # See also
///
/// [`equinoctial_to_classical`] reverses the element conversion;
/// [`crate::classical_to_state`] produces a Cartesian state.
///
/// # References
///
/// - Walker et al. (1985), A set of modified equinoctial orbit elements, locator missing; role: formula; read: none.
/// - Method: `docs/methods/equinoctial.md#classical_to_equinoctial`.
/// - Gap: no source was read: the paper is named with locator missing.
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
    // f64::PI is below true pi, so tan(i/2) stays finite. f32::PI fails the check above.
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

/// Converts by `e = hypot(f, g)`, `i = 2 atan(hypot(h, k))` and the longitudes above.
/// Fields must be finite with `p > 0`. Node and periapsis argument are in `[0, 2 pi)`,
/// true anomaly in `(-pi, pi]`; zero node/eccentricity uses zero node/periapsis longitude.
/// Use it to display or exchange orbit data.
///
/// # Usage
///
/// Use this to recover classical elements without computing a state; use
/// [`equinoctial_to_state`] when position and velocity are needed.
/// All fields must be finite: `p > 0` in `L`, dimensionless `f`, `g`, `h`, `k`,
/// and longitude `l` in radians. Output `p` retains its units; `e` is dimensionless,
/// `i` is in `[0, pi]`, `raan` and `argp` in `[0, 2 pi)`, and `nu` in `(-pi, pi]` radians.
/// Do not pass degrees. Zero `h`, `k` sets the node to zero; zero `f`, `g` sets
/// periapsis longitude to zero. Classical angles are ill-conditioned near these limits.
///
/// # Precision and provenance
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/equinoctial.yaml`; no text source read); locator: missing.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for a nonfinite field or `p <= 0`, checked
/// in field order. Returns [`Error::NoValue`] if `hypot(f, g)` is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::equinoctial_to_classical;
/// use ricemath_orbit::Equinoctial;
/// let q = Equinoctial { p: 1.0_f64, f: 0.5, g: 0.0, h: 0.0, k: 0.0, l: 0.0 };
/// let c = equinoctial_to_classical(q).unwrap();
/// assert_eq!(c.e, 0.5);
/// ```
///
/// # See also
///
/// [`classical_to_equinoctial`] converts back; [`equinoctial_to_state`] produces
/// a Cartesian state without passing through classical angles.
///
/// # References
///
/// - Walker et al. (1985), A set of modified equinoctial orbit elements, locator missing; role: formula; read: none.
/// - Method: `docs/methods/equinoctial.md#equinoctial_to_classical`.
/// - Gap: no source was read: the paper is named with locator missing.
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
        i: crate::classical::clamp_inclination(T::TWO * t.atan()),
        raan,
        argp: wrap_positive(lp - raan),
        nu: wrap_signed(l - lp),
    })
}

fn longitude_e<T: Float>(f: T, g: T, name: &'static str, angle: T) -> Result<T, Error> {
    check_finite("f", f)?;
    check_finite("g", g)?;
    let e = f.hypot(g);
    crate::error::check_elliptic_e(e)?;
    check_finite(name, angle)?;
    Ok(e)
}

/// Converts true to mean longitude through eccentric longitude, in radians.
/// # Usage
/// Pass `f = e cos(lp)`, `g = e sin(lp)`, `lp = argp + raan`; output is in `[0, 2 pi)`.
/// # Precision and provenance
/// Use it to connect an equinoctial position to time.
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/equinoctial_longitude.yaml`; no text source read); locator: missing.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for nonfinite `f`, `g`, invalid `hypot(f, g) >= 1`,
/// or nonfinite `true_longitude`, checked in that order.
/// # Examples
/// ```
/// use ricemath_orbit::equinoctial::mean_longitude_from_true;
/// assert!(mean_longitude_from_true(0.0_f64, 0.0, 1.0).is_ok());
/// ```
/// # See also
/// [`true_longitude_from_mean`] is the inverse.
///
/// # References
///
/// - Vallado (2013), Fundamentals of Astrodynamics and Applications, locator missing; role: formula; read: none.
/// - Method: `docs/methods/equinoctial.md#mean_longitude_from_true`.
/// - Gap: no source was read and no full derivation is written; Vallado 2013 is named with locator missing.
pub fn mean_longitude_from_true<T: Float>(f: T, g: T, true_longitude: T) -> Result<T, Error> {
    let e = longitude_e(f, g, "true_longitude", true_longitude)?;
    let l = wrap_positive(true_longitude);
    if e == T::ZERO {
        return Ok(l);
    }
    let s = ((T::ONE - e) * (T::ONE + e)).sqrt();
    let (sl, cl) = (l.sin(), l.cos());
    let big_f = l + T::TWO * (g * cl - f * sl).atan2(T::ONE + s + f * cl + g * sl);
    Ok(wrap_positive(big_f - f * big_f.sin() + g * big_f.cos()))
}

/// Solves `lambda = F - f sin(F) + g cos(F)` for eccentric longitude.
/// # Usage
/// Uses the inputs and units of [`mean_longitude_from_true`]; output is in `[0, 2 pi)`.
/// Safeguarded [Newton](https://en.wikipedia.org/wiki/Newton%27s_method) takes at most 100 steps in `[lambda - e, lambda + e]`.
/// # Precision and provenance
/// Use it as an intermediate step in an equinoctial position calculation.
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/equinoctial_longitude.yaml`; no text source read); locator: missing.
///
/// # Errors
/// Returns [`Error::InvalidInput`] in the same order as [`mean_longitude_from_true`].
/// Returns [`Error::NoConvergence`] if 100 iterations do not converge.
/// # Examples
/// ```
/// use ricemath_orbit::equinoctial::eccentric_longitude_from_mean;
/// assert!(eccentric_longitude_from_mean(0.0_f64, 0.0, 1.0).is_ok());
/// ```
/// # See also
/// [`true_longitude_from_mean`] returns true longitude from the same inputs.
///
/// # References
///
/// - Vallado (2013), Fundamentals of Astrodynamics and Applications, locator missing; role: formula; read: none.
/// - Method: `docs/methods/equinoctial.md#eccentric_longitude_from_mean`.
/// - Gap: no source was read and no full derivation is written; Vallado 2013 is named with locator missing.
pub fn eccentric_longitude_from_mean<T: Float>(f: T, g: T, mean_longitude: T) -> Result<T, Error> {
    let e = longitude_e(f, g, "mean_longitude", mean_longitude)?;
    let mean = wrap_positive(mean_longitude);
    if e == T::ZERO {
        return Ok(mean);
    }
    let (mut low, mut high) = (mean - e, mean + e);
    let mut eccentric = mean;
    for _ in 0..100 {
        let (s, c) = (eccentric.sin(), eccentric.cos());
        let residual = (eccentric - mean) - f * s + g * c;
        if residual == T::ZERO {
            return Ok(wrap_positive(eccentric));
        }
        if residual < T::ZERO {
            low = eccentric;
        } else {
            high = eccentric;
        }
        let derivative = T::ONE - f * c - g * s;
        let step = residual / derivative;
        if step.abs() <= T::TWO * T::EPSILON * eccentric.abs() {
            return Ok(wrap_positive(eccentric));
        }
        let next = eccentric - step;
        eccentric = if next > low && next < high {
            next
        } else {
            low + (high - low) * T::HALF
        };
    }
    Err(Error::NoConvergence {
        reason: "equinoctial Kepler equation did not converge in 100 steps",
    })
}

/// Converts mean longitude to true longitude on an ellipse.
/// # Usage
/// Uses the inputs and units of [`eccentric_longitude_from_mean`]; output is in `[0, 2 pi)`.
/// # Precision and provenance
/// Use it to recover position in an equinoctial orbit calculation.
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/equinoctial_longitude.yaml`; no text source read); locator: missing.
///
/// # Errors
/// Returns [`Error::InvalidInput`] in the same order as [`mean_longitude_from_true`].
/// Returns [`Error::NoConvergence`] if the eccentric longitude solve fails.
/// # Examples
/// ```
/// use ricemath_orbit::equinoctial::true_longitude_from_mean;
/// assert!(true_longitude_from_mean(0.0_f64, 0.0, 1.0).is_ok());
/// ```
/// # See also
/// [`mean_longitude_from_true`] converts back to mean longitude.
///
/// # References
///
/// - Vallado (2013), Fundamentals of Astrodynamics and Applications, locator missing; role: formula; read: none.
/// - Method: `docs/methods/equinoctial.md#true_longitude_from_mean`.
/// - Gap: no source was read and no full derivation is written; Vallado 2013 is named with locator missing.
pub fn true_longitude_from_mean<T: Float>(f: T, g: T, mean_longitude: T) -> Result<T, Error> {
    let eccentric = eccentric_longitude_from_mean(f, g, mean_longitude)?;
    let e = f.hypot(g);
    if e == T::ZERO {
        return Ok(eccentric);
    }
    let lp = g.atan2(f);
    Ok(wrap_positive(
        crate::anomaly::true_from_eccentric(eccentric - lp, e)? + lp,
    ))
}
