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
    let [x, y, z] = v;
    if x.is_finite() && y.is_finite() && z.is_finite() {
        Ok(())
    } else {
        Err(invalid(name, "must be finite"))
    }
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
    let unbounded = || no_value("the universal anomaly bracket is not finite");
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

/// The universal anomaly `chi` for a time step `dt`.
///
/// `chi` solves
/// `(rv0 / sqrt(mu)) chi^2 c2 + (1 - alpha r0) chi^3 c3 + r0 chi = sqrt(mu) dt`,
/// with `psi = alpha chi^2` and the Stumpff functions `c2(psi)` and `c3(psi)`.
/// The derivative is the radius
/// `chi^2 c2 + (rv0 / sqrt(mu)) chi (1 - psi c3) + r0 (1 - psi c2)`.
///
/// `r0` and `mu` are finite and greater than 0. `rv0`, `alpha` and `dt` are finite.
/// `dt = 0` gives 0. The root is a safeguarded Newton iteration on a doubling bracket
/// (at most 2000 doublings and 200 steps; module doc).
///
/// # Errors
///
/// [`Error::InvalidInput`] when an input is outside its domain. The name is the first
/// failing argument, in the order `r0`, `rv0`, `alpha`, `dt`, `mu`. [`Error::NoValue`]
/// when the bracket does not close, when a Stumpff value is not finite, or when the result
/// is not finite. [`Error::NoConvergence`] when the Newton steps do not meet the stop rule.
///
/// # Example
///
/// ```
/// // A circular orbit, r0 = 1, alpha = 1, mu = 1: chi = dt (here exact).
/// let chi = ricemath_orbit::propagate::universal_anomaly(1.0_f64, 0.0, 1.0, 2.0, 1.0).unwrap();
/// assert_eq!(chi, 2.0_f64);
/// ```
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

/// The state at time `dt` from `state`, for every conic, by the universal variable.
///
/// With `r0 = |r|`, `rv0 = r . v`, `alpha = 2 / r0 - (v . v) / mu`,
/// `chi` from [`universal_anomaly`] and `psi = alpha chi^2`:
/// `f = 1 - chi^2 c2 / r0`,
/// `g = chi (r0 (1 - psi c3) + (rv0 / sqrt(mu)) chi c2) / sqrt(mu)`,
/// `fdot = sqrt(mu) chi (psi c3 - 1) / (r0 |r1|)`,
/// `gdot = 1 - chi^2 c2 / |r1|`,
/// `r1 = f r + g v` and `v1 = fdot r + gdot v`.
///
/// The textbook `g = dt - chi^3 c3 / sqrt(mu)` subtracts two large terms after many
/// revolutions; this `g` does not. A state with `dt = 0` comes back with the same bits.
///
/// Each part of `state.r` is finite and `state.r` is not the zero vector. Each part of
/// `state.v` is finite. `dt` is finite. `mu` is finite and greater than 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside its domain. The name is `"r"`, `"v"`,
/// `"dt"` or `"mu"`, the first failure in that order. [`Error::NoValue`] when the
/// universal anomaly has no finite value or a part of the new state is not finite.
/// [`Error::NoConvergence`] when `chi` does not converge.
///
/// # Example
///
/// ```
/// use ricemath_orbit::State;
/// // dt = 0 returns the same bits.
/// let state = State {
///     r: [1.0_f64, 0.0, 0.0],
///     v: [0.0, 1.0, 0.0],
/// };
/// let out = ricemath_orbit::propagate::propagate(state, 0.0, 1.0).unwrap();
/// assert_eq!(out.r, state.r);
/// assert_eq!(out.v, state.v);
/// ```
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
