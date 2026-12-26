//! Conversions between a state and the classical elements (with the semi-latus rectum `p`).
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`: `classical_to_state`
//! (variant: the field `r_x` .. `v_z` of the result; arguments `p e i raan argp nu mu`) and
//! `state_to_classical` (variant: the field `p`, `e`, `i`, `raan`, `argp`, `nu`; arguments
//! `r_x r_y r_z v_x v_y v_z mu`).
//!
//! Inputs, checked first in this order. `classical_to_state`: `p` finite and greater than 0;
//! `e` finite and at least 0; `i` finite in `[0, pi]`; `raan`, `argp`, `nu` finite; `mu`
//! finite and greater than 0 (names: the field names, and `"mu"`). Then `d = 1 + e cos(nu)`:
//! `d <= 0`, or `e >= 1` with `|nu| >= pi`, gives `Error::NoValue` (no point of the conic).
//! `state_to_classical`: each part of `state.r` finite and `state.r` not the zero vector (name
//! `"r"`), each part of `state.v` finite (`"v"`), `mu` finite and greater than 0.
//!
//! Method of `classical_to_state` (design point C6 of `PLAN.md`): `r = p / d`; `u = argp + nu`;
//! radial and transverse unit vectors
//! `rhat = [cO cu - sO su ci, sO cu + cO su ci, su si]`,
//! `that = [-cO su - sO cu ci, -sO su + cO cu ci, cu si]` (`cO = cos(raan)`, `su = sin(u)`,
//! ...); `k = sqrt(mu / p)`; position `r rhat`; velocity `(k e sin nu) rhat + (k d) that`.
//!
//! Method of `state_to_classical`: `h = r x v`, `hn = |h|` (`crate::vector`); `hn == 0` gives
//! `Error::NoValue` (a straight-line orbit). `p = hn^2 / mu`. `i = atan2(hypot(hx, hy), hz)`
//! (the textbook `acos(hz / hn)` loses the small inclinations). Node: `nn = hypot(hx, hy)`; when
//! `nn > 0`: `raan = atan2(hx, -hy)` and `xhat = [-hy, hx, 0] / nn`; when `nn == 0`: `raan = 0`
//! and `xhat = [1, 0, 0]`. `yhat = (h / hn) x xhat`. Eccentricity vector
//! `ev = (v x h) / mu - r / |r|`, `e = |ev|`; `argp = atan2(ev . yhat, ev . xhat)` (0 when
//! `e == 0`); argument of latitude `u = atan2(r . yhat, r . xhat)`; `nu = u - argp`. Ranges:
//! `raan` and `argp` in `[0, 2 pi)` (add `2 pi` to a value below 0; a sum that rounds to
//! `2 pi` is 0), `nu` in `(-pi, pi]` (add or take away `2 pi` once).
//!
//! The tolerance of the rows is `k = 128` times `eps` times the condition scale of the row;
//! the scale of an angle of a nearly circular or nearly equatorial orbit is large (the angle
//! is ill-conditioned there), and the fixtures have no result within `1e-6` of a range edge.

use crate::error::{Error, check_finite, invalid, no_value, value};
use crate::float::Float;
use crate::types::{Classical, State};
use crate::vector::{add, cross, dot, norm, scale, sub};

pub use crate::classical_u::{
    StatePropagated, StateU, classical_to_state_propagate, classical_to_state_u,
};
pub use crate::conic_u::{
    ClassicalPropagated, ClassicalU, DelaunayPropagated, DelaunayU,
    classical_to_delaunay_propagate, classical_to_delaunay_u, delaunay_to_classical_propagate,
    delaunay_to_classical_u, flight_path_angle_propagate, flight_path_angle_u,
    radius_at_true_propagate, radius_at_true_u, speed_at_true_propagate, speed_at_true_u,
    true_at_radius_propagate, true_at_radius_u,
};

/// Converts classical elements to a Cartesian state for any conic.
/// Use it when your orbit data describes the size, shape, tilt, and current angle.
///
/// # Usage
///
/// Use this for a Cartesian position and velocity from classical elements of any
/// conic, including `e = 1`; use [`crate::equinoctial_to_state`] for that element set.
/// All fields must be finite: `p > 0` in length units `L`, dimensionless `e >= 0`,
/// `i` in `[0, pi]`, and `raan`, `argp`, `nu` in radians. Finite `mu > 0` is in
/// `L^3 / t^2`; output position is in `L` and velocity in `L / t`.
/// Use semi-latus rectum `p`, not semi-major axis; stay inside the conic's asymptotes.
/// `f32::PI` rounds above mathematical pi and is rejected as an inclination.
///
/// # Precision and provenance
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/classical.yaml`; no text source read); locator: missing.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for a nonfinite field or `mu`, `p <= 0`,
/// `e < 0`, `i` outside `[0, pi]`, or `mu <= 0`, checked in field order then `mu`.
/// Returns [`Error::NoValue`] when `1 + e cos(nu) <= 0`, when `e >= 1` and
/// `|nu| >= pi`, or when an intermediate angle or output component is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::classical_to_state;
/// use ricemath_orbit::Classical;
/// let elements = Classical {
///     p: 1.0_f64, e: 0.0, i: 0.0, raan: 0.0, argp: 0.0, nu: 0.0,
/// };
/// let state = classical_to_state(elements, 1.0)?;
/// // The unit circular orbit is exact at this angle.
/// assert_eq!(state.r, [1.0, 0.0, 0.0]);
/// assert_eq!(state.v, [0.0, 1.0, 0.0]);
/// # Ok::<(), ricemath_orbit::Error>(())
/// ```
///
/// # See also
///
/// [`state_to_classical`] is the inverse; [`crate::equinoctial_to_state`] accepts
/// modified equinoctial elements; [`crate::classical_to_equinoctial`] changes element sets.
///
/// # References
///
/// - Vallado (2013), Fundamentals of Astrodynamics and Applications, locator missing; role: formula; read: none.
/// - Method: `docs/methods/classical.md#classical_to_state`.
/// - Gap: no source was read and no full derivation is written; Vallado 2013 is named with locator missing.
pub fn classical_to_state<T: Float>(elements: Classical<T>, mu: T) -> Result<State<T>, Error> {
    let Classical {
        p,
        e,
        i,
        raan,
        argp,
        nu,
    } = elements;
    check_positive("p", p)?;
    if !(e.is_finite() && e >= T::ZERO) {
        return Err(invalid("e", "must be finite and at least 0"));
    }
    // Compare the represented input with pi before rounding pi to the input type.
    if !(i.is_finite() && i >= T::ZERO && i.to_f64() <= core::f64::consts::PI) {
        return Err(invalid("i", "must be finite and in [0, pi]"));
    }
    check_finite("raan", raan)?;
    check_finite("argp", argp)?;
    check_finite("nu", nu)?;
    check_positive("mu", mu)?;

    let d = T::ONE + e * nu.cos();
    if d <= T::ZERO || (e >= T::ONE && nu.abs() >= T::PI) {
        return Err(no_value("no point of the conic at this true anomaly"));
    }
    let u = value(argp + nu)?;
    let (co, so) = (raan.cos(), raan.sin());
    let (cu, su) = (u.cos(), u.sin());
    let (ci, si) = (i.cos(), i.sin());
    let radial = [co * cu - so * su * ci, so * cu + co * su * ci, su * si];
    let transverse = [-co * su - so * cu * ci, -so * su + co * cu * ci, cu * si];
    let k = (mu / p).sqrt();
    let r = scale(p / d, radial);
    let v = add(scale(k * e * nu.sin(), radial), scale(k * d, transverse));
    check_result_vector(r)?;
    check_result_vector(v)?;
    Ok(State { r, v })
}

/// Converts a Cartesian state to classical elements using angular momentum.
/// Use it to interpret a measured state.
///
/// # Usage
///
/// Use this to recover classical elements from position and velocity; prefer
/// [`crate::state_to_equinoctial`] near circular or equatorial orbits, where
/// classical orientation angles are ill-conditioned.
/// Position must be finite and nonzero in `L`, velocity finite in `L / t`, and
/// `mu` finite and positive in `L^3 / t^2`. Output `p` is in `L`, `e` dimensionless,
/// `i` in `[0, pi]`, `raan` and `argp` in `[0, 2 pi)`, and `nu` in `(-pi, pi]`, in radians.
/// The node is zero for equatorial motion and `argp` zero for exactly circular motion.
/// Do not mix length units; a radial state has no orbital plane.
///
/// # Precision and provenance
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/classical.yaml`; no text source read); locator: missing.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite or zero position, nonfinite
/// velocity, or nonfinite or nonpositive `mu`, checked in that order.
/// Returns [`Error::NoValue`] for zero angular momentum (radial motion), or
/// when a checked intermediate quantity or result is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::state_to_classical;
/// use ricemath_orbit::State;
/// let state = State { r: [1.0_f64, 0.0, 0.0], v: [0.0, 1.0, 0.0] };
/// let elements = state_to_classical(state, 1.0)?;
/// // These elements of the unit circle are exact.
/// assert_eq!(elements.p, 1.0);
/// assert_eq!(elements.e, 0.0);
/// assert_eq!(elements.i, 0.0);
/// assert_eq!(elements.raan, 0.0);
/// assert_eq!(elements.argp, 0.0);
/// assert_eq!(elements.nu, 0.0);
/// # Ok::<(), ricemath_orbit::Error>(())
/// ```
///
/// # See also
///
/// [`classical_to_state`] reconstructs a state; [`crate::state_to_equinoctial`]
/// avoids circular/equatorial angle singularities.
///
/// # References
///
/// - Vallado (2013), Fundamentals of Astrodynamics and Applications, locator missing; role: formula; read: none.
/// - Method: `docs/methods/classical.md#state_to_classical`.
/// - Gap: no source was read and no full derivation is written; Vallado 2013 is named with locator missing.
pub fn state_to_classical<T: Float>(state: State<T>, mu: T) -> Result<Classical<T>, Error> {
    let State { r, v } = state;
    if !r.into_iter().all(Float::is_finite) || r.into_iter().all(|x| x == T::ZERO) {
        return Err(invalid("r", "must be finite and not the zero vector"));
    }
    if !v.into_iter().all(Float::is_finite) {
        return Err(invalid("v", "must be finite"));
    }
    check_positive("mu", mu)?;

    let h = cross(r, v);
    let hn = value(norm(h))?;
    if hn == T::ZERO {
        return Err(no_value("a straight-line orbit has no orbital plane"));
    }
    let p = value(hn * hn / mu)?;
    let [hx, hy, hz] = h;
    let nn = hx.hypot(hy);
    let i = nn.atan2(hz);
    let (raan, xhat) = if nn > T::ZERO {
        (positive_angle(hx.atan2(-hy)), [-hy / nn, hx / nn, T::ZERO])
    } else {
        (T::ZERO, [T::ONE, T::ZERO, T::ZERO])
    };
    let yhat = cross(h.map(|x| x / hn), xhat);
    let rn = value(norm(r))?;
    let ev = sub(cross(v, h).map(|x| x / mu), r.map(|x| x / rn));
    let e = value(norm(ev))?;
    let argp = if e == T::ZERO {
        T::ZERO
    } else {
        dot(ev, yhat).atan2(dot(ev, xhat))
    };
    let u = dot(r, yhat).atan2(dot(r, xhat));
    let nu = u - argp;
    let nu = if nu <= -T::PI {
        nu + T::TAU
    } else if nu > T::PI {
        nu - T::TAU
    } else {
        nu
    };
    Ok(Classical {
        p,
        e,
        i: value(clamp_inclination(i))?,
        raan: value(raan)?,
        argp: value(positive_angle(argp))?,
        nu: value(nu)?,
    })
}

/// Returns `i` limited to the largest value of `T` that is not above the real pi.
/// `f32::PI` is 8.74e-8 above real pi; one step down (`2 * EPSILON` in `[2, 4)`) is below it.
/// `f64::PI` is below real pi, so an `f64` result never changes.
pub(crate) fn clamp_inclination<T: Float>(i: T) -> T {
    let mut x = i;
    while x.to_f64() > core::f64::consts::PI && x.is_finite() {
        x = x - T::EPSILON * T::TWO;
    }
    x
}

fn check_positive<T: Float>(name(name: &'static str, x: T) -> Result<(), Error> {
    if x.is_finite() && x > T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and greater than 0"))
    }
}

fn check_result_vector<T: Float>(v: [T; 3]) -> Result<(), Error> {
    for x in v {
        value(x)?;
    }
    Ok(())
}

fn positive_angle<T: Float>(angle: T) -> T {
    if angle < T::ZERO {
        let wrapped = angle + T::TAU;
        if wrapped >= T::TAU { T::ZERO } else { wrapped }
    } else {
        angle
    }
}

/// Canonical [Delaunay actions and angles](https://en.wikipedia.org/wiki/Orbital_elements#Delaunay_variables) of an elliptic orbit.
///
/// Actions have units of specific angular momentum. Angles are in radians;
/// the mean anomaly retains the turns of the supplied true anomaly.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Delaunay<T> {
    /// Action `sqrt(mu a)`.
    pub big_l: T,
    /// Action `sqrt(mu p)`.
    pub big_g: T,
    /// Signed action `G cos(i)`.
    pub big_h: T,
    /// Mean anomaly.
    pub l: T,
    /// Argument of periapsis.
    pub g: T,
    /// Longitude of the ascending node.
    pub h: T,
}

/// Converts classical elliptic elements to [Delaunay actions and angles](https://en.wikipedia.org/wiki/Orbital_elements#Delaunay_variables).
/// Use it when a calculation needs [Delaunay coordinates](https://en.wikipedia.org/wiki/Orbital_elements#Delaunay_variables).
///
/// Angular coordinates are retained even for circular or equatorial orbits.
///
/// # Usage
///
/// Supply elliptic classical elements and a positive gravitational parameter `mu`.
/// Angles are in radians; use consistent length and time units for `p` and `mu`.
/// The returned actions have units of length squared per unit time.
///
/// # Precision and provenance
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/delaunay.yaml`; no text source read); locator: missing.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid fields in the order `p`, `e`,
/// `i`, `raan`, `argp`, `nu`, then `mu`. Requires finite inputs, `p, mu > 0`,
/// `0 <= e < 1` and `0 <= i <= pi`. Returns [`Error::NoValue`] for overflow.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::{Classical, classical::classical_to_delaunay};
/// let c = Classical { p: 1.0_f64, e: 0.0, i: 0.0, raan: 0.0, argp: 0.0, nu: 0.5 };
/// let d = classical_to_delaunay(c, 1.0)?;
/// assert_eq!(d.big_l, 1.0);
/// assert_eq!(d.l, 0.5);
/// # Ok::<(), ricemath_orbit::Error>(())
/// ```
///
/// # See also
///
/// [`delaunay_to_classical`] performs the inverse conversion; [`Delaunay`] describes the fields.
///
/// # References
///
/// - Vallado (2013), Fundamentals of Astrodynamics and Applications, locator missing; role: formula; read: none.
/// - Method: `docs/methods/classical.md#classical_to_delaunay`.
/// - Gap: no source was read and no full derivation is written; Vallado 2013 is named with locator missing.
pub fn classical_to_delaunay<T: Float>(
    elements: Classical<T>,
    mu: T,
) -> Result<Delaunay<T>, Error> {
    let Classical {
        p,
        e,
        i,
        raan,
        argp,
        nu,
    } = elements;
    check_positive("p", p)?;
    crate::error::check_elliptic_e(e)?;
    if !(i.is_finite() && i >= T::ZERO && i.to_f64() <= core::f64::consts::PI) {
        return Err(invalid("i", "must be finite and in [0, pi]"));
    }
    check_finite("raan", raan)?;
    check_finite("argp", argp)?;
    check_finite("nu", nu)?;
    check_positive("mu", mu)?;
    let big_g = value(mu.sqrt() * p.sqrt())?;
    let big_l = value(big_g / ((T::ONE - e) * (T::ONE + e)).sqrt())?;
    let eccentric = crate::anomaly::eccentric_from_true(nu, e)?;
    Ok(Delaunay {
        big_l,
        big_g,
        big_h: big_g * i.cos(),
        l: crate::anomaly::mean_from_eccentric(eccentric, e)?,
        g: argp,
        h: raan,
    })
}

/// Converts [Delaunay actions and angles](https://en.wikipedia.org/wiki/Orbital_elements#Delaunay_variables) to classical elliptic elements.
/// Use it to get size, shape, and orientation for other orbit calculations.
///
/// Uses `e = sqrt((L-G)/L) sqrt(1+G/L)` and the angular momentum
/// triangle for inclination. Angles retain their supplied turns.
///
/// # Usage
///
/// Supply [Delaunay actions](https://en.wikipedia.org/wiki/Orbital_elements#Delaunay_variables) in length squared per unit time and angles in radians.
/// Use a positive `mu` in the matching length and time units. The result describes
/// an elliptic orbit with semi-latus rectum `p` in those length units.
///
/// # Precision and provenance
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/delaunay.yaml`; no text source read); locator: missing.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid fields in the order `big_l`,
/// `big_g`, `big_h`, `l`, `g`, `h`, then `mu`. Requires finite inputs,
/// `L > 0`, `0 < G <= L`, `|H| <= G` and `mu > 0`.
/// Returns [`Error::NoValue`] for overflow or an unrepresentable ellipse,
/// or [`Error::NoConvergence`] if [Kepler's equation](https://en.wikipedia.org/wiki/Kepler%27s_equation) does not converge.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::classical::{Delaunay, delaunay_to_classical};
/// let d = Delaunay { big_l: 1.0_f64, big_g: 1.0, big_h: 1.0, l: 0.5, g: 0.0, h: 0.0 };
/// let c = delaunay_to_classical(d, 1.0)?;
/// assert_eq!(c.p, 1.0);
/// assert_eq!(c.nu, 0.5);
/// # Ok::<(), ricemath_orbit::Error>(())
/// ```
///
/// # See also
///
/// [`classical_to_delaunay`] performs the inverse conversion; [`Classical`] describes the fields.
///
/// # References
///
/// - Vallado (2013), Fundamentals of Astrodynamics and Applications, locator missing; role: formula; read: none.
/// - Method: `docs/methods/classical.md#delaunay_to_classical`.
/// - Gap: no source was read and no full derivation is written; Vallado 2013 is named with locator missing.
pub fn delaunay_to_classical<T: Float>(d: Delaunay<T>, mu: T) -> Result<Classical<T>, Error> {
    let Delaunay {
        big_l,
        big_g,
        big_h,
        l,
        g,
        h,
    } = d;
    check_positive("big_l", big_l)?;
    if !(big_g.is_finite() && big_g > T::ZERO && big_g <= big_l) {
        return Err(invalid("big_g", "must be finite and in (0, L]"));
    }
    if !(big_h.is_finite() && big_h.abs() <= big_g) {
        return Err(invalid("big_h", "must be finite and in [-G, G]"));
    }
    check_finite("l", l)?;
    check_finite("g", g)?;
    check_finite("h", h)?;
    check_positive("mu", mu)?;
    let ratio = big_g / big_l;
    let e = ((big_l - big_g) / big_l).sqrt() * (T::ONE + ratio).sqrt();
    if e >= T::ONE {
        return Err(no_value(
            "the eccentricity rounds outside the elliptic domain",
        ));
    }
    let root_p = big_g / mu.sqrt();
    let p = value(root_p * root_p)?;
    if p <= T::ZERO {
        return Err(no_value("the semi-latus rectum underflows"));
    }
    let cosine = big_h / big_g;
    let sine = ((big_g - big_h.abs()) / big_g).sqrt() * (T::ONE + cosine.abs()).sqrt();
    Ok(Classical {
        p,
        e,
        i: clamp_inclination(sine.atan2(cosine)),
        raan: h,
        argp: g,
        nu: crate::kepler::true_from_mean(l, e)?,
    })
}

/// Returns the flight-path angle in radians at a true anomaly.
/// Use it to compare the motion direction with a direction across the radius.
///
/// # Usage
/// Supply dimensionless eccentricity `e >= 0` and finite anomaly `nu` in radians.
/// The signed angle is `atan2(e sin(nu), 1 + e cos(nu))`.
/// # Precision and provenance
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/conic_point.yaml`; no text source read); locator: missing.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for nonfinite inputs or negative `e`, in
/// argument order. Returns [`Error::NoValue`] at or beyond an asymptote or on overflow.
/// # Examples
/// ```
/// let angle = ricemath_orbit::classical::flight_path_angle(0.0_f64, 0.5)?;
/// assert_eq!(angle, 0.0);
/// # Ok::<(), ricemath_orbit::Error>(())
/// ```
/// # See also
/// [`radius_at_true`] and [`speed_at_true`] describe the same conic point.
///
/// # References
///
/// - Vallado (2013), Fundamentals of Astrodynamics and Applications, locator missing; role: see-also; read: none.
/// - Method: `docs/methods/classical.md#flight_path_angle`.
/// - Status: complete.
pub fn flight_path_angle<T: Float>(e: T, nu: T) -> Result<T, Error> {
    check_conic_e(e)?;
    check_finite("nu", nu)?;
    let (d, radial) = conic_components(e, nu)?;
    value(radial.atan2(d))
}

/// Returns the radius at a true anomaly, in the length units of `p`.
/// Use it to check height or clearance.
///
/// # Usage
/// Supply finite `p > 0`, dimensionless `e >= 0`, and `nu` in radians.
/// The conic equation gives `p / (1 + e cos(nu))`.
/// # Precision and provenance
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/conic_point.yaml`; no text source read); locator: missing.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid inputs in argument order.
/// Returns [`Error::NoValue`] at or beyond an asymptote or on overflow.
/// # Examples
/// ```
/// assert_eq!(ricemath_orbit::classical::radius_at_true(2.0_f64, 0.0, 0.5)?, 2.0);
/// # Ok::<(), ricemath_orbit::Error>(())
/// ```
/// # See also
/// [`true_at_radius`] returns the nonnegative anomaly at a radius.
///
/// # References
///
/// - Vallado (2013), Fundamentals of Astrodynamics and Applications, locator missing; role: see-also; read: none.
/// - Method: `docs/methods/classical.md#radius_at_true`.
/// - Status: complete.
pub fn radius_at_true<T: Float>(p: T, e: T, nu: T) -> Result<T, Error> {
    check_positive("p", p)?;
    check_conic_e(e)?;
    check_finite("nu", nu)?;
    let (d, _) = conic_components(e, nu)?;
    value(p / d)
}

/// Returns the speed at a true anomaly, in length units per time unit.
/// Use it to estimate speed near or far from the central body.
///
/// # Usage
/// Supply finite `p, mu > 0`, `e >= 0`, and `nu` in radians.
/// Use consistent units: `p` in `L` and `mu` in `L^3 / t^2`.
/// # Precision and provenance
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/conic_point.yaml`; no text source read); locator: missing.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid inputs in argument order.
/// Returns [`Error::NoValue`] at or beyond an asymptote or on overflow.
/// # Examples
/// ```
/// assert_eq!(ricemath_orbit::classical::speed_at_true(1.0_f64, 0.0, 0.5, 4.0)?, 2.0);
/// # Ok::<(), ricemath_orbit::Error>(())
/// ```
/// # See also
/// [`flight_path_angle`] returns the velocity direction relative to the transverse axis.
///
/// # References
///
/// - Vallado (2013), Fundamentals of Astrodynamics and Applications, locator missing; role: see-also; read: none.
/// - Method: `docs/methods/classical.md#speed_at_true`.
/// - Status: complete.
pub fn speed_at_true<T: Float>(p: T, e: T, nu: T, mu: T) -> Result<T, Error> {
    check_positive("p", p)?;
    check_conic_e(e)?;
    check_finite("nu", nu)?;
    check_positive("mu", mu)?;
    let (d, radial) = conic_components(e, nu)?;
    value((mu / p).sqrt() * d.hypot(radial))
}

/// Returns the true anomaly in `[0, pi]` at a radius.
/// Use it to locate an outward crossing of that distance.
///
/// # Usage
/// Supply finite `p, r > 0` in the same length units and dimensionless `e >= 0`.
/// The result is `acos((p / r - 1) / e)`; both orbit branches share this radius.
/// # Precision and provenance
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/conic_point.yaml`; no text source read); locator: missing.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for invalid inputs in argument order.
/// Returns [`Error::NoValue`] for a circle, an unreachable radius, or overflow.
/// # Examples
/// ```
/// assert_eq!(ricemath_orbit::classical::true_at_radius(2.0_f64, 1.0, 1.0)?, 0.0);
/// # Ok::<(), ricemath_orbit::Error>(())
/// ```
/// # See also
/// [`radius_at_true`] evaluates the forward conic equation.
///
/// # References
///
/// - Vallado (2013), Fundamentals of Astrodynamics and Applications, locator missing; role: formula; read: none.
/// - Method: `docs/methods/classical.md#true_at_radius`.
/// - Gap: no source was read and no full derivation is written; Vallado 2013 is named with locator missing.
pub fn true_at_radius<T: Float>(p: T, e: T, r: T) -> Result<T, Error> {
    check_positive("p", p)?;
    check_conic_e(e)?;
    check_positive("r", r)?;
    if e == T::ZERO {
        return Err(no_value(
            "a circle does not determine a true anomaly from radius",
        ));
    }
    let cosine = value((p / r - T::ONE) / e)?;
    if cosine.abs() > T::ONE {
        return Err(no_value("the radius is not reachable on this conic"));
    }
    value(cosine.acos())
}

fn check_conic_e<T: Float>(e: T) -> Result<(), Error> {
    if e.is_finite() && e >= T::ZERO {
        Ok(())
    } else {
        Err(invalid("e", "must be finite and at least 0"))
    }
}

fn conic_components<T: Float>(e: T, nu: T) -> Result<(T, T), Error> {
    let d = value(T::ONE + e * nu.cos())?;
    if d <= T::ZERO {
        return Err(no_value("no point of the conic at this true anomaly"));
    }
    Ok((d, value(e * nu.sin())?))
}
