//! The state transition matrix of the two-body problem and the first-order propagation of a
//! state covariance.
//!
//! Use it to see how the uncertainty of an orbit state grows with time, for example to plan
//! a tracking pass or to start a filter. State order: `x, y, z, vx, vy, vz` (position in `L`,
//! velocity in `L/t`, `mu` in `L^3/t^2`).
//!
//! Method. [`state_transition_matrix`] is the 6 by 6 derivative of [`crate::propagate()`] with
//! respect to the start state. It uses the same way as the `_propagate` forms of the crate:
//! forward derivatives of the exact steps (`f`, `g`, `fdot`, `gdot`) with the implicit
//! derivative of the universal Kepler equation for the universal anomaly `chi`, never the
//! derivative of the root loop. The formula is derived here: `dchi = -(dF/dp) dp / F'(chi)`
//! with `F'(chi)` the radius after the step, and the slopes of the Stumpff functions in `slopes`. Then
//!
//! ```text
//! P(t) = M P(0) M^T            (propagate_covariance)
//! P(t) = M P(0) M^T + Q        (propagate_covariance_with_noise)
//! ```
//!
//! The result is first order: it holds while the uncertainty is small against the curvature of
//! the orbit. For a circular orbit, 1 orbit and 10 orbits, the tests compare the result with a
//! Monte Carlo sample; the along-track error grows with the number of orbits, so the first order
//! rule fails sooner for 10 orbits than for 1.
//!
//! The matrix has determinant 1 and `M(-dt)` is the inverse of `M(dt)`. Spec:
//! `spec/covariance.yaml`. Nothing here allocates; matrices are returned by value.
//!
//! Version without uncertainty classes: the `_u` and `_propagate` forms are not added; the
//! output is a matrix and the input is a matrix, so the forms of `crate::uncertain` (one scalar
//! with a standard deviation) do not describe it. `f32` works through the type parameter.

use crate::dual::D;
use crate::error::{Error, check_finite, invalid, no_value, value};
use crate::float::Float;
use crate::propagate::universal_anomaly;
use crate::stumpff::{stumpff_c2, stumpff_c3};
use crate::types::State;

/// A 6 by 6 matrix, row major. State order: `x, y, z, vx, vy, vz`.
pub type Matrix6<T> = [[T; 6]; 6];

type D6<T> = D<T, 6>;

/// Series terms for the Stumpff slopes near 0.
const SERIES_TERMS: u16 = 24;

fn at<T: Float>(m: &Matrix6<T>, i: usize, j: usize) -> T {
    m.get(i)
        .and_then(|row| row.get(j))
        .copied()
        .unwrap_or(T::ZERO)
}

/// `-sum (i+1) (-psi)^i / (first + 2 i)!`: the slope of `c2` (`first` 4) or `c3` (`first` 5)
/// from the power series, for `|psi| < 1`.
fn slope_series<T: Float>(first: u16, psi: T) -> T {
    let mut term = T::ONE;
    for i in 1..=first {
        term = term / T::from(i);
    }
    let mut sum = term;
    for j in 0..SERIES_TERMS {
        let a = first + 2 * j + 1;
        term = -term * psi / (T::from(a) * T::from(a + 1));
        sum = sum + term * T::from(j + 2);
    }
    -sum
}

/// `(dc2/dpsi, dc3/dpsi)`. Derived from the series: `c2' = (1 - psi c3 - 2 c2) / (2 psi)` and
/// `c3' = (c2 - 3 c3) / (2 psi)`; near 0 the series is used so that nothing cancels.
fn slopes<T: Float>(psi: T, c2: T, c3: T) -> (T, T) {
    if psi.abs() < T::ONE {
        (slope_series(4, psi), slope_series(5, psi))
    } else {
        let d = T::TWO * psi;
        (
            (T::ONE - psi * c3 - T::TWO * c2) / d,
            (c2 - T::from(3_u16) * c3) / d,
        )
    }
}

/// `c2` and `c3` of a number with derivatives.
fn stumpff_d<T: Float>(psi: &D6<T>) -> Result<(D6<T>, D6<T>), Error> {
    let fail = |_| no_value("a Stumpff function has no finite value");
    let c2 = stumpff_c2(psi.v).map_err(fail)?;
    let c3 = stumpff_c3(psi.v).map_err(fail)?;
    let (s2, s3) = slopes(psi.v, c2, c3);
    let with = |v: T, slope: T| {
        let mut g = psi.g;
        for x in &mut g {
            *x = *x * slope;
        }
        D { v, g }
    };
    Ok((with(c2, s2), with(c3, s3)))
}

fn check_parts<T: Float>(name: &'static str, v: [T; 3]) -> Result<(), Error> {
    v.iter().try_for_each(|&x| check_finite(name, x))
}

fn scale_d<T: Float>(d: &D6<T>, s: T) -> D6<T> {
    let mut g = d.g;
    for x in &mut g {
        *x = *x * s;
    }
    D { v: d.v, g }
}

/// The 6 by 6 derivative of [`crate::propagate()`] with respect to the start state. Use it to carry an uncertainty forward.
///
/// # Usage
///
/// Same units and limits as [`crate::propagate()`]. `dt = 0` gives the identity. The
/// determinant is 1, and the matrix for `-dt` (from the end state) is the inverse.
///
/// # Errors
///
/// `InvalidInput` in the order of [`crate::propagate()`]: `"r"` (not finite or zero), `"v"`,
/// `"dt"`, `"mu"` (finite and above 0). `NoValue` and `NoConvergence` as for the propagation.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::{State, covariance::state_transition_matrix};
/// let s = State { r: [1.0_f64, 0.0, 0.0], v: [0.0, 1.0, 0.0] };
/// let m = state_transition_matrix(s, 0.0, 1.0).unwrap();
/// assert_eq!(m[0][0], 1.0);
/// ```
///
/// # See also
///
/// [`propagate_covariance`] uses the matrix; [`crate::propagate()`] is the plain call.
///
/// # References
///
/// - Vallado (2013), Fundamentals of Astrodynamics and Applications, locator missing; role: algorithm; read: none.
/// - Method: `docs/methods/covariance.md#state_transition_matrix`.
/// - Gap: no source was read; the universal-variable solution needs a locator.
pub fn state_transition_matrix<T: Float>(
    state: State<T>,
    dt: T,
    mu: T,
) -> Result<Matrix6<T>, Error> {
    check_parts("r", state.r)?;
    if state.r.iter().all(|&x| x == T::ZERO) {
        return Err(invalid("r", "must not be the zero vector"));
    }
    check_parts("v", state.v)?;
    check_finite("dt", dt)?;
    if !(mu.is_finite() && mu > T::ZERO) {
        return Err(invalid("mu", "must be finite and greater than 0"));
    }
    let [x, y, z] = state.r;
    let [vx, vy, vz] = state.v;
    let (x, y, z) = (D6::var(x, 0), D6::var(y, 1), D6::var(z, 2));
    let (vx, vy, vz) = (D6::var(vx, 3), D6::var(vy, 4), D6::var(vz, 5));
    let c = D6::<T>::c;
    let r0 = (x * x + y * y + z * z).sqrt();
    let rv = x * vx + y * vy + z * vz;
    let v2 = vx * vx + vy * vy + vz * vz;
    let alpha = c(T::TWO) / r0 - v2 / c(mu);
    let sqmu = mu.sqrt();
    let chi_v = universal_anomaly(r0.v, rv.v, alpha.v, dt, mu)?;
    // Implicit derivative of F(chi, p) = 0: dchi = -(dF/dp) / F'(chi).
    let chi_c = c(chi_v);
    let psi_c = alpha * chi_c * chi_c;
    let (c2, c3) = stumpff_d(&psi_c)?;
    let f_p = rv / c(sqmu) * chi_c * chi_c * c2
        + (c(T::ONE) - alpha * r0) * chi_c * chi_c * chi_c * c3
        + r0 * chi_c
        - c(sqmu * dt);
    let f_chi = chi_v * chi_v * c2.v
        + rv.v / sqmu * chi_v * (T::ONE - psi_c.v * c3.v)
        + r0.v * (T::ONE - psi_c.v * c2.v);
    if !(f_chi.is_finite() && f_chi > T::ZERO) {
        return Err(no_value("the universal Kepler slope is not positive"));
    }
    let chi = D {
        v: chi_v,
        g: scale_d(&f_p, -T::ONE / f_chi).g,
    };
    let psi = alpha * chi * chi;
    let (c2, c3) = stumpff_d(&psi)?;
    let one = c(T::ONE);
    let f = one - chi * chi * c2 / r0;
    let g = chi * (r0 * (one - psi * c3) + rv / c(sqmu) * chi * c2) / c(sqmu);
    let (rx, ry, rz) = (f * x + g * vx, f * y + g * vy, f * z + g * vz);
    let n = (rx * rx + ry * ry + rz * rz).sqrt();
    let fdot = c(sqmu) * chi * (psi * c3 - one) / (r0 * n);
    let gdot = one - chi * chi * c2 / n;
    let out = [
        rx,
        ry,
        rz,
        fdot * x + gdot * vx,
        fdot * y + gdot * vy,
        fdot * z + gdot * vz,
    ];
    for d in &out {
        if !d.g.iter().all(|a| a.is_finite()) {
            return Err(no_value("the transition matrix is not finite"));
        }
    }
    let [a, b, cc, d, e, h] = out;
    Ok([a.g, b.g, cc.g, d.g, e.g, h.g])
}

/// Checks a covariance: finite, symmetric within `64 eps` relative, no negative diagonal.
fn check_covariance<T: Float>(name: &'static str, p: &Matrix6<T>) -> Result<(), Error> {
    let tol = T::from(64_u16) * T::EPSILON;
    for i in 0..6 {
        let d = at(p, i, i);
        if !d.is_finite() || d < T::ZERO {
            return Err(invalid(name, "must be finite with no negative diagonal"));
        }
        for j in 0..i {
            let (a, b) = (at(p, i, j), at(p, j, i));
            if !a.is_finite() || !b.is_finite() {
                return Err(invalid(name, "must be finite with no negative diagonal"));
            }
            if (a - b).abs() > tol * (a.abs() + b.abs()) {
                return Err(invalid(name, "must be symmetric"));
            }
        }
    }
    Ok(())
}

/// `M S M^T` from the upper triangle of `s`, symmetric to the last bit.
fn congruence<T: Float>(m: &Matrix6<T>, s: &Matrix6<T>) -> Matrix6<T> {
    let up = |i: usize, j: usize| if i <= j { at(s, i, j) } else { at(s, j, i) };
    // a = M S
    let a: Matrix6<T> = core::array::from_fn(|i| {
        core::array::from_fn(|j| (0..6).fold(T::ZERO, |sum, k| sum + at(m, i, k) * up(k, j)))
    });
    let mut out = [[T::ZERO; 6]; 6];
    for i in 0..6 {
        for j in i..6 {
            let v = (0..6).fold(T::ZERO, |sum, k| sum + at(&a, i, k) * at(m, j, k));
            if let Some(r) = out.get_mut(i).and_then(|row| row.get_mut(j)) {
                *r = v;
            }
            if let Some(r) = out.get_mut(j).and_then(|row| row.get_mut(i)) {
                *r = v;
            }
        }
    }
    out
}

fn finite_matrix<T: Float>(m: Matrix6<T>) -> Result<Matrix6<T>, Error> {
    for row in &m {
        for &x in row {
            value(x)?;
        }
    }
    Ok(m)
}

/// The covariance `M P M^T` after `dt`, to first order. Use it to see how the uncertainty of an orbit state grows.
///
/// # Usage
///
/// `cov` is the 6 by 6 covariance of the state (units `L^2`, `L^2/t`, `L^2/t^2`), symmetric
/// (within `64 eps` relative) with no negative diagonal. The result is symmetric bit for bit
/// (it is built from the upper triangle). First order: valid while the uncertainty is small
/// against the curvature of the orbit; after many orbits the along-track error grows and the
/// rule fails first. In the tests the Monte Carlo spread agrees with it to a few percent for
/// 1 orbit and for 10 orbits with a small start error.
///
/// # Errors
///
/// `InvalidInput`: as [`state_transition_matrix`], then `"cov"` (not finite, not symmetric,
/// or a negative diagonal).
///
/// # Examples
///
/// ```
/// use ricemath_orbit::{State, covariance::propagate_covariance};
/// let s = State { r: [1.0_f64, 0.0, 0.0], v: [0.0, 1.0, 0.0] };
/// let mut p = [[0.0_f64; 6]; 6];
/// for i in 0..6 { p[i][i] = 1e-6; }
/// let q = propagate_covariance(s, p, 1.0, 1.0).unwrap();
/// assert_eq!(q[0][1], q[1][0]);
/// ```
///
/// # See also
///
/// [`propagate_covariance_with_noise`] adds process noise.
///
/// # References
///
/// - Method: `docs/methods/covariance.md#propagate_covariance`.
/// - Status: complete.
pub fn propagate_covariance<T: Float>(
    state: State<T>,
    cov: Matrix6<T>,
    dt: T,
    mu: T,
) -> Result<Matrix6<T>, Error> {
    let m = state_transition_matrix(state, dt, mu)?;
    check_covariance("cov", &cov)?;
    finite_matrix(congruence(&m, &cov))
}

/// The covariance `M P M^T + Q` after `dt`. Use it for the prediction step of a filter.
///
/// # Usage
///
/// `noise` is the covariance added over the step, in the units of `cov`.
///
/// # Errors
///
/// As [`propagate_covariance`]; `"noise"` is checked as `"cov"` is.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::{State, covariance::propagate_covariance_with_noise};
/// let s = State { r: [1.0_f64, 0.0, 0.0], v: [0.0, 1.0, 0.0] };
/// let mut p = [[0.0_f64; 6]; 6];
/// for i in 0..6 { p[i][i] = 1e-6; }
/// let q = propagate_covariance_with_noise(s, p, p, 1.0, 1.0).unwrap();
/// assert!(q[5][5] > 1e-6);
/// ```
///
/// # See also
///
/// [`propagate_covariance`] has no process noise.
///
/// # References
///
/// - Method: `docs/methods/covariance.md#propagate_covariance_with_noise`.
/// - Status: complete.
pub fn propagate_covariance_with_noise<T: Float>(
    state: State<T>,
    cov: Matrix6<T>,
    noise: Matrix6<T>,
    dt: T,
    mu: T,
) -> Result<Matrix6<T>, Error> {
    let m = state_transition_matrix(state, dt, mu)?;
    check_covariance("cov", &cov)?;
    check_covariance("noise", &noise)?;
    let base = congruence(&m, &cov);
    let out: Matrix6<T> = core::array::from_fn(|i| {
        core::array::from_fn(|j| {
            let n = if i <= j {
                at(&noise, i, j)
            } else {
                at(&noise, j, i)
            };
            at(&base, i, j) + n
        })
    });
    finite_matrix(out)
}
