//! Kepler propagation of a state by the universal variable (all conics), and the universal
//! anomaly itself. Fixture rows: `universal_anomaly` (arguments `r0 rv0 alpha dt mu`) and
//! `propagate` (variants `r_x`..`v_z`; arguments `r_x r_y r_z v_x v_y v_z dt mu`).
//!
//! Inputs are checked first, in argument order: `r0` and `mu` finite and greater than 0; `rv0`
//! (`r . v`), `alpha` (`2 / r0 - v^2 / mu`) and `dt` finite. `propagate`: `state.r` finite and
//! not zero (name `"r"`), `state.v` finite (`"v"`), `dt` finite, `mu` valid.
//!
//! Method (design point C9 of `PLAN.md`), `psi = alpha chi^2`, `c2`, `c3` from `crate::stumpff`:
//!
//! 1. `F(chi) = (rv0 / sqrt(mu)) chi^2 c2 + (1 - alpha r0) chi^3 c3 + r0 chi - sqrt(mu) dt`;
//!    `F'(chi)` is the radius, greater than 0, so `F` rises. `dt == 0` gives 0.
//! 2. Bracket: `lo = 0`, `hi = sqrt(mu) dt / r0`, halved until `F(hi)` is finite, then doubled
//!    while `F(hi)` has the sign of `-dt` (at most 2000 times, then `Error::NoValue`). A Stumpff
//!    error passes through as `Error::NoValue`.
//! 3. Newton steps from `hi`, guarded by the bracket (a step outside takes the middle; a step
//!    that keeps most of the bracket is followed by a bisection). Stop when `F == 0`, the step
//!    or bracket is at most `2 EPSILON` relative, or the step repeats the previous point within
//!    `256 EPSILON` (`F` at rounding). At most 200 steps, then `Error::NoConvergence`.
//! 4. `propagate`: `f = 1 - chi^2 c2 / r0`, the stable
//!    `g = chi (r0 (1 - psi c3) + (rv0 / sqrt(mu)) chi c2) / sqrt(mu)`, `r1 = f r + g v`,
//!    `n = |r1|`, `fdot = sqrt(mu) chi (psi c3 - 1) / (r0 n)`, `gdot = 1 - chi^2 c2 / n`,
//!    `v1 = fdot r + gdot v`. Each part goes through `crate::error::value`.
//!
//! A state with `dt = 0` comes back with the same bits. Row tolerance: `k = 64`
//! (`universal_anomaly`) and `k = 128` (`propagate`) times `eps` times the condition scale.

use crate::error::{Error, check_finite, invalid, no_value, value};
use crate::float::Float;
use crate::stumpff::{stumpff_c2, stumpff_c3};
use crate::types::State;
use crate::vector::{add, dot, norm, scale};

/// Doublings of the bracket before [`Error::NoValue`].
const BRACKET_DOUBLINGS: u16 = 2000;

/// Newton steps before [`Error::NoConvergence`].
const NEWTON_STEPS: u16 = 200;

/// Ulps inside which a repeated Newton point is the root (`F` is at rounding).
const CYCLE_ULPS: u16 = 256;

#[derive(Clone, Copy)]
struct Coeff<T> {
    r0: T,
    rv_over_sqrt_mu: T,
    alpha: T,
    target: T,
    neg_dt: T,
}

/// Finite and strictly greater than 0.
fn check_positive<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v > T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and greater than 0"))
    }
}

/// Each part of `v` finite.
fn check_parts<T: Float>(name: &'static str, v: [T; 3]) -> Result<(), Error> {
    v.iter().try_for_each(|&x| check_finite(name, x))
}

/// Both strictly positive, or both strictly negative. Zero has no sign.
fn same_sign<T: Float>(a: T, b: T) -> bool {
    (a > T::ZERO && b > T::ZERO) || (a < T::ZERO && b < T::ZERO)
}

/// `chi` is finite and lies between `lo` and `hi` (either order).
fn in_bracket<T: Float>(chi: T, lo: T, hi: T) -> bool {
    if !chi.is_finite() {
        return false;
    }
    let (left, right) = if lo <= hi { (lo, hi) } else { (hi, lo) };
    chi >= left && chi <= right
}

/// A Stumpff error is [`Error::NoValue`] (an overflow, or a non-finite `psi`).
fn stumpff_value<T>(result: Result<T, Error>) -> Result<T, Error> {
    result.map_err(|_| no_value("a Stumpff function has no finite value"))
}

/// `c2(psi)` and `c3(psi)`.
fn stumpff_pair<T: Float>(psi: T) -> Result<(T, T), Error> {
    Ok((
        stumpff_value(stumpff_c2(psi))?,
        stumpff_value(stumpff_c3(psi))?,
    ))
}

/// `F(chi)` and `F'(chi)` of the universal Kepler equation.
fn residual<T: Float>(c: &Coeff<T>, chi: T) -> Result<(T, T), Error> {
    let psi = c.alpha * chi * chi;
    let (c2, c3) = stumpff_pair(psi)?;
    let chi2 = chi * chi;
    let f =
        c.rv_over_sqrt_mu * chi2 * c2 + (T::ONE - c.alpha * c.r0) * chi2 * chi * c3 + c.r0 * chi
            - c.target;
    let fp = chi2 * c2 + c.rv_over_sqrt_mu * chi * (T::ONE - psi * c3) + c.r0 * (T::ONE - psi * c2);
    if f.is_finite() && fp.is_finite() {
        Ok((f, fp))
    } else {
        Err(no_value("the universal Kepler function is not finite"))
    }
}

/// `[lo, hi]` with `F(lo)` on the side of `-dt` and `F(hi)` off that side.
fn open_bracket<T: Float>(c: &Coeff<T>) -> Result<(T, T), Error> {
    let unbounded = || no_value("the bracket is not finite");
    let mut lo = T::ZERO;
    let mut hi = c.target / c.r0;
    // A huge first guess sits past the range of the Stumpff functions: halve it.
    for _ in 0..BRACKET_DOUBLINGS {
        if !hi.is_finite() || hi == T::ZERO {
            return Err(unbounded());
        }
        if residual(c, hi).is_ok() {
            break;
        }
        hi = hi * T::HALF;
    }
    for _ in 0..BRACKET_DOUBLINGS {
        if !same_sign(residual(c, hi)?.0, c.neg_dt) {
            return Ok((lo, hi));
        }
        lo = hi;
        hi = hi * T::TWO;
        if !hi.is_finite() {
            return Err(unbounded());
        }
    }
    Err(no_value("the universal anomaly bracket did not close"))
}

/// `true` when `step` or the bracket is at most `factor` ulps of the larger end.
fn within_ulps<T: Float>(step: T, chi: T, next: T, lo: T, hi: T, factor: u16) -> bool {
    let scale = T::from(factor) * T::EPSILON;
    let reach = chi.abs().max(next.abs());
    let width = lo.abs().max(hi.abs());
    step <= scale * reach || (hi - lo).abs() <= scale * width
}

/// Safeguarded Newton from `hi`. `lo` stays where `F` has the sign of `-dt`.
fn newton_chi<T: Float>(c: &Coeff<T>, mut lo: T, mut hi: T) -> Result<T, Error> {
    let mut chi = hi;
    let mut older = hi;
    let mut bisect = false;
    for _ in 0..NEWTON_STEPS {
        let (f, fp) = residual(c, chi)?;
        if f == T::ZERO {
            return value(chi);
        }
        let proposed = chi - f / fp;
        let width_before = (hi - lo).abs();
        let next = if !bisect && in_bracket(proposed, lo, hi) {
            proposed
        } else {
            lo * T::HALF + hi * T::HALF
        };
        let step = (next - chi).abs();
        let (f_next, _) = residual(c, next)?;
        if same_sign(f_next, c.neg_dt) {
            lo = next;
        } else {
            hi = next;
        }
        // A Newton step that keeps most of the bracket (an exponential `F`) is followed by a bisection.
        bisect = !bisect && (hi - lo).abs() > T::HALF * width_before;
        let done = f_next == T::ZERO || within_ulps(step, chi, next, lo, hi, 2);
        if done {
            return value(next);
        }
        // `F` at rounding bounces between two points and never hits 0.
        if next == older && within_ulps(step, chi, next, lo, hi, CYCLE_ULPS) {
            return value(if f.abs() <= f_next.abs() { chi } else { next });
        }
        older = chi;
        chi = next;
    }
    Err(Error::NoConvergence {
        reason: "universal anomaly",
    })
}

/// The universal anomaly `chi` for a time step `dt`: the root of
/// `(rv0 / sqrt(mu)) chi^2 c2 + (1 - alpha r0) chi^3 c3 + r0 chi = sqrt(mu) dt`
/// with `psi = alpha chi^2` (module doc). `r0` and `mu` are finite and greater than 0;
/// `rv0`, `alpha` and `dt` are finite. `dt = 0` gives 0.
///
/// # Usage
///
/// Solve for `chi` (units `sqrt(L)`) for any conic; use [`propagate`] to obtain a state.
/// `r0` is finite and positive in `L`; `rv0 = r . v` is finite in `L^2/t`;
/// `alpha = 2/r0 - |v|^2/mu` is finite in `1/L`, not an eccentricity.
/// `dt` is any finite time step in `t`, including negative or zero;
/// `mu` is finite and positive in `L^3/t^2`.
/// Use consistent length units and the position/velocity dot product for `rv0`,
/// not the radial speed alone.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the first bad argument (order `r0`, `rv0`, `alpha`, `dt`,
/// `mu`). [`Error::NoValue`] when the bracket does not close or a value is not finite.
/// [`Error::NoConvergence`] when the Newton steps do not meet the stop rule.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::universal_anomaly;
/// // Circular orbit in normalized units: chi = dt exactly here.
/// let chi = universal_anomaly(1.0_f64, 0.0, 1.0, 2.0, 1.0).unwrap();
/// assert_eq!(chi, 2.0);
/// ```
///
/// # See also
///
/// [`propagate`] returns the propagated state; [`stumpff_c2`] and [`stumpff_c3`]
/// evaluate the coefficients used in the universal Kepler equation.
pub fn universal_anomaly<T: Float>(r0: T, rv0: T, alpha: T, dt: T, mu: T) -> Result<T, Error> {
    check_positive("r0", r0)?;
    check_finite("rv0", rv0)?;
    check_finite("alpha", alpha)?;
    check_finite("dt", dt)?;
    check_positive("mu", mu)?;
    if dt == T::ZERO {
        return Ok(T::ZERO);
    }
    let sqrt_mu = mu.sqrt();
    let coeff = Coeff {
        r0,
        rv_over_sqrt_mu: rv0 / sqrt_mu,
        alpha,
        target: sqrt_mu * dt,
        neg_dt: -dt,
    };
    if !(coeff.rv_over_sqrt_mu.is_finite() && coeff.target.is_finite()) {
        return Err(no_value("the universal anomaly scale is not finite"));
    }
    let (lo, hi) = open_bracket(&coeff)?;
    newton_chi(&coeff, lo, hi)
}

/// `r1 = f r + g v` and `v1 = fdot r + gdot v`, each part through [`value`].
fn new_state<T: Float>(state: State<T>, r0: T, mu: T, dt: T) -> Result<State<T>, Error> {
    let sqrt_mu = mu.sqrt();
    let rv0 = dot(state.r, state.v);
    let alpha = T::TWO / r0 - dot(state.v, state.v) / mu;
    if !alpha.is_finite() {
        return Err(no_value("alpha is not a finite value of the type"));
    }
    let chi = universal_anomaly(r0, rv0, alpha, dt, mu)?;
    let psi = alpha * chi * chi;
    let (c2, c3) = stumpff_pair(psi)?;
    let chi2 = chi * chi;
    let f = T::ONE - chi2 * c2 / r0;
    let g = chi * (r0 * (T::ONE - psi * c3) + (rv0 / sqrt_mu) * chi * c2) / sqrt_mu;
    let r1 = add(scale(f, state.r), scale(g, state.v));
    let n = norm(r1);
    if !(n.is_finite() && n > T::ZERO) {
        return Err(no_value(
            "the propagated radius is not finite and greater than 0",
        ));
    }
    let fdot = sqrt_mu * chi * (psi * c3 - T::ONE) / (r0 * n);
    let gdot = T::ONE - chi2 * c2 / n;
    let v1 = add(scale(fdot, state.r), scale(gdot, state.v));
    let [rx, ry, rz] = r1;
    let [vx, vy, vz] = v1;
    Ok(State {
        r: [value(rx)?, value(ry)?, value(rz)?],
        v: [value(vx)?, value(vy)?, value(vz)?],
    })
}

/// The state at time `dt` from `state`, for every conic, by the universal variable:
/// `r1 = f r + g v` and `v1 = fdot r + gdot v` with `chi` from [`universal_anomaly`],
/// `f = 1 - chi^2 c2 / r0`, the stable `g = chi (r0 (1 - psi c3) + (rv0 / sqrt(mu)) chi c2)
/// / sqrt(mu)`, `fdot = sqrt(mu) chi (psi c3 - 1) / (r0 |r1|)`, `gdot = 1 - chi^2 c2 / |r1|`.
/// `state.r` is finite and not zero, `state.v` and `dt` are finite, `mu > 0`.
/// `dt = 0` returns the same bits.
///
/// # Usage
///
/// Advance or rewind an unperturbed two-body state on any conic;
/// use [`lambert`](crate::lambert()) to determine velocities from two endpoint positions.
/// `state.r` has finite components in `L` and is nonzero; `state.v` has finite
/// components in `L/t`. `dt` is finite in `t` (negative rewinds, zero keeps the bits);
/// `mu` is finite and positive in `L^3/t^2`. The output uses the same units.
/// Do not mix position and velocity length units or start at the zero radius.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite position or velocity components, a zero
/// position, non-finite `dt`, or non-finite or nonpositive `mu`, checked in that order;
/// also for invalid derived inputs passed to [`universal_anomaly`].
/// [`Error::NoValue`] for overflow, a failed anomaly bracket, or a zero or non-finite
/// propagated radius. [`Error::NoConvergence`] if the anomaly solver reaches 200 steps.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::{State, propagate};
/// let state = State { r: [1.0_f64, 0.0, 0.0], v: [0.0, 1.0, 0.0] };
/// // Advance a circular orbit by a quarter period in normalized units.
/// let out = propagate(state, core::f64::consts::FRAC_PI_2, 1.0).unwrap();
/// assert!(out.r[0].abs() <= 128.0 * f64::EPSILON);
/// assert!((out.r[1] - 1.0).abs() <= 128.0 * f64::EPSILON);
/// ```
///
/// # See also
///
/// [`universal_anomaly`] returns only `chi`; [`lambert`](crate::lambert()) finds endpoint velocities;
/// [`crate::true_from_mean`] advances the anomaly representation of a conic.
pub fn propagate<T: Float>(state: State<T>, dt: T, mu: T) -> Result<State<T>, Error> {
    check_parts("r", state.r)?;
    let r0 = norm(state.r);
    if r0 == T::ZERO {
        return Err(invalid("r", "must not be the zero vector"));
    }
    check_parts("v", state.v)?;
    check_finite("dt", dt)?;
    check_positive("mu", mu)?;
    if dt == T::ZERO {
        return Ok(state);
    }
    new_state(state, r0, mu, dt)
}

/// Propagates elliptic mean elements with the first-order J2 secular rates.
///
/// # Usage
///
/// `elements.p` and `r_eq` are positive lengths, `mu` is positive in `L^3/t^2`,
/// and `dt` is a finite time, with either sign. All inputs are finite; `e` is in
/// `[0, 1)`, `i` in `[0, pi]`, and `j2` may have either sign. Angles are radians.
/// The result keeps `p`, `e`, and `i`; node and periapsis are in `[0, 2 pi)`,
/// true anomaly in `(-pi, pi]`. These are mean elements, without periodic terms.
/// As in [`crate::j2::j2_rates`], `f32::PI` is above the inclination limit.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid field or argument, in order
/// `p`, `e`, `i`, `raan`, `argp`, `nu`, `dt`, `mu`, `j2`, `r_eq`.
/// [`Error::NoValue`] reports nonfinite derived axes, rates, or angles.
/// [`Error::NoConvergence`] reports failure of the elliptic Kepler solver.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::{Classical, propagate::propagate_j2_secular};
/// let elements = Classical {
///     p: 1.0_f64, e: 0.0, i: 0.0, raan: 0.0, argp: 0.0, nu: 0.0,
/// };
/// let out = propagate_j2_secular(elements, 1.0, 1.0, 0.0, 1.0)?;
/// assert!((out.nu - 1.0).abs() <= 128.0 * f64::EPSILON);
/// # Ok::<(), ricemath_orbit::Error>(())
/// ```
///
/// # See also
///
/// [`crate::j2::j2_rates`] gives the secular rates; [`propagate`] advances a
/// Cartesian state without perturbations.
pub fn propagate_j2_secular<T: Float>(
    elements: crate::types::Classical<T>,
    dt: T,
    mu: T,
    j2: T,
    r_eq: T,
) -> Result<crate::types::Classical<T>, Error> {
    let crate::types::Classical {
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
    check_finite("dt", dt)?;
    check_positive("mu", mu)?;
    check_finite("j2", j2)?;
    check_positive("r_eq", r_eq)?;
    let a = value(p / ((T::ONE - e) * (T::ONE + e)))?;
    if a <= T::ZERO {
        return Err(no_value("the semi-major axis is not positive"));
    }
    let rates = crate::j2::j2_rates(a, e, i, mu, j2, r_eq)?;
    let eccentric = crate::anomaly::eccentric_from_true(nu, e)?;
    let mean = crate::anomaly::mean_from_eccentric(eccentric, e)?;
    let mean1 = secular_signed_angle(value(mean + value(rates.mean_anomaly_dot * dt)?)?)?;
    Ok(crate::types::Classical {
        p,
        e,
        i,
        raan: secular_positive_angle(value(raan + value(rates.raan_dot * dt)?)?)?,
        argp: secular_positive_angle(value(argp + value(rates.argp_dot * dt)?)?)?,
        nu: secular_signed_angle(crate::kepler::true_from_mean(mean1, e)?)?,
    })
}

/// Reduce a finite angle to `(-pi, pi]` without a loop over revolutions.
fn secular_signed_angle<T: Float>(angle: T) -> Result<T, Error> {
    // Beyond this magnitude, quotient subtraction can lose the entire phase.
    // The libm trigonometric functions perform reduction with extra precision.
    let wrapped = if angle.abs() > T::ONE / T::EPSILON {
        value(angle.sin().atan2(angle.cos()))?
    } else {
        value(angle - T::TAU * (angle / T::TAU).round())?
    };
    value(if wrapped <= -T::PI {
        wrapped + T::TAU
    } else if wrapped > T::PI {
        wrapped - T::TAU
    } else {
        wrapped
    })
}

/// Reduce a finite angle to `[0, 2 pi)`, including rounding at the upper edge.
fn secular_positive_angle<T: Float>(angle: T) -> Result<T, Error> {
    let signed = secular_signed_angle(angle)?;
    let positive = if signed < T::ZERO {
        signed + T::TAU
    } else {
        signed
    };
    Ok(if positive >= T::TAU {
        T::ZERO
    } else {
        positive
    })
}
