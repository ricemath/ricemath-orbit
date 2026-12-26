//! Relative motion near a target on a circular orbit: the Clohessy-Wiltshire (Hill) equations.
//!
//! Frame: `x` radial outward, `y` along the track, `z` normal to the orbit plane. The target
//! is on a circle with mean motion `n` (rad/s). Positions are in one length unit (for example
//! metres) and velocities in the same length unit per second. With `c = cos(n t)` and
//! `s = sin(n t)`, the position after time `t` is
//!
//! ```text
//! x = (4 - 3c) x0 + (s/n) vx0 + (2/n)(1 - c) vy0
//! y = 6 (s - n t) x0 + y0 - (2/n)(1 - c) vx0 + ((4 s - 3 n t)/n) vy0
//! z = c z0 + (s/n) vz0
//! ```
//!
//! and the velocity is the time derivative of these lines. The functions here write that
//! solution, its 6 by 6 transition matrix, the two-impulse transfer to the origin and the
//! Hill drift of a small difference in semi-major axis.
//!
//! Fixture rows: `tests/data/relative.tsv` (made by `tools/oracle/gen_relative.py`).
//! Spec: `spec/relative.yaml`. Nothing here allocates; the matrix is returned by value.
//!
//! The solution is exact for a circular target and small relative distances. It is not valid
//! for an elliptic target, a large distance from the target, drag or perturbations.
//! Cancellation: `4 s - 3 n t` and `s - n t` lose digits when `n t` is below about 1e-3;
//! the measured accuracy is in `docs/expansion/relative-motion-and-low-thrust.md`.

use crate::error::{Error, invalid, no_value, value};
use crate::float::Float;

/// A 6 by 6 matrix, row major. State order: `x, y, z, vx, vy, vz`.
pub type Matrix6<T> = [[T; 6]; 6];

/// The relative position and velocity `(r, v)` of a chaser in the frame of the target.
pub type RelativeState<T> = ([T; 3], [T; 3]);

fn check_mean_motion<T: Float>(n: T) -> Result<(), Error> {
    if n.is_finite() && n > T::ZERO {
        Ok(())
    } else {
        Err(invalid("n", "must be finite and greater than 0"))
    }
}

fn check_vec<T: Float>(name: &'static str, v: [T; 3]) -> Result<(), Error> {
    if v.iter().all(|x| x.is_finite()) {
        Ok(())
    } else {
        Err(invalid(name, "must have three finite components"))
    }
}

/// The 6 by 6 state transition matrix of the Clohessy-Wiltshire equations for the time `t`.
/// Use it to propagate relative states near a circular target.
///
/// `n` is the mean motion of the target in rad/s (greater than 0). `t` is the elapsed time in
/// s (finite, and may be negative). The state order is `x, y, z, vx, vy, vz`. The matrix has
/// determinant 1, and `M(t1 + t2) = M(t2) M(t1)`. Rows 0 to 2 are the position lines in the
/// module doc.
///
/// # Usage
///
/// Give the mean motion `n` of the target in rad/s and a time `t` in s. Multiply the matrix with a state in one length unit and that unit per s.
///
/// # Precision and provenance
///
/// Clohessy and Wiltshire (J. Aerospace Sci. 27, 1960): `read: via` the task text of
/// locator: missing. See `spec/relative.yaml`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `n` (not finite or not above 0) and `t` (not finite) in argument
/// order. [`Error::NoValue`] if an entry is not finite.
///
/// # Examples
///
/// ```
/// let m = ricemath_orbit::relative::cw_state_transition(0.00113_f64, 0.0).unwrap();
/// assert_eq!(m[0][0], 1.0);
/// assert_eq!(m[4][4], 1.0);
/// ```
///
/// # See also
///
/// [`cw_propagate`] applies the matrix to one state.
///
/// # References
///
/// - Clohessy and Wiltshire (1960), Terminal guidance system for satellite rendezvous, locator missing; role: formula; read: none.
/// - Method: `docs/methods/relative.md#cw_state_transition`.
/// - Gap: no source was read; the Clohessy-Wiltshire solution needs a locator.
pub fn cw_state_transition<T: Float>(n: T, t: T) -> Result<Matrix6<T>, Error> {
    check_mean_motion(n)?;
    if !t.is_finite() {
        return Err(invalid("t", "must be finite"));
    }
    let nt = n * t;
    let c = nt.cos();
    let s = nt.sin();
    let omc = T::TWO * (nt * T::HALF).sin() * (nt * T::HALF).sin();
    let sd = sin_minus_arg(nt);
    let z = T::ZERO;
    let one = T::ONE;
    let three = T::from(3);
    let four = T::from(4);
    let six = T::from(6);
    let sn = s / n;
    let kn = T::TWO * omc / n;
    let m = [
        [one + three * omc, z, z, sn, kn, z],
        [six * sd, one, z, -kn, (nt + four * sd) / n, z],
        [z, z, c, z, z, sn],
        [three * n * s, z, z, c, T::TWO * s, z],
        [-(six * n * omc), z, z, -(T::TWO * s), one - four * omc, z],
        [z, z, -(n * s), z, z, c],
    ];
    for row in &m {
        for e in row {
            value(*e)?;
        }
    }
    Ok(m)
}

/// `sin(x) - x` without cancellation: a Maclaurin series for `|x| < 1/2`, the direct form otherwise.
/// The two forms agree within rounding at the change.
fn sin_minus_arg<T: Float>(x: T) -> T {
    if x.abs() >= T::HALF {
        return x.sin() - x;
    }
    let x2 = x * x;
    let mut term = -(x * x2) / T::from(6);
    let mut sum = term;
    for k in 2_u16..12 {
        let a = T::from(2 * k);
        let b = T::from(2 * k + 1);
        term = -term * x2 / (a * b);
        sum = sum + term;
    }
    sum
}

/// Propagates a relative state `(r0, v0)` by the time `t` with the Clohessy-Wiltshire solution.
/// Use it to predict where a chaser drifts near a target on a circular orbit.
///
/// `r0` is the position (length unit, for example m) and `v0` the velocity (length unit per
/// s) in the frame of the module doc. `n` is the mean motion of the target in rad/s and `t`
/// the time in s. The result is `(r, v)` at `t`.
///
/// # Usage
///
/// Give the position in one length unit, the velocity in that unit per s, the mean motion `n` in rad/s and a time `t` in s. The target must be on a circular orbit and the distances small.
///
/// # Precision and provenance
///
/// Same equations as [`cw_state_transition`]; `read: via` the task text; locator: missing.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `n`, `t`, `r0`, `v0` in argument order (names `"n"`, `"t"`,
/// `"r0"`, `"v0"`). [`Error::NoValue`] if a result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::relative::cw_propagate;
/// let (r, _v) = cw_propagate([100.0_f64, -250.0, 40.0], [0.2, -0.1, 0.05], 0.00113, 1700.0).unwrap();
/// assert!((r[0] - 431.46014095872).abs() < 1e-8);
/// ```
///
/// # See also
///
/// [`cw_two_impulse`] finds the burns that bring the chaser to the target.
///
/// # References
///
/// - Method: `docs/methods/relative.md#cw_propagate`.
/// - Status: complete.
pub fn cw_propagate<T: Float>(
    r0: [T; 3],
    v0: [T; 3],
    n: T,
    t: T,
) -> Result<RelativeState<T>, Error> {
    check_mean_motion(n)?;
    if !t.is_finite() {
        return Err(invalid("t", "must be finite"));
    }
    check_vec("r0", r0)?;
    check_vec("v0", v0)?;
    let m = cw_state_transition(n, t)?;
    let s0 = [r0[0], r0[1], r0[2], v0[0], v0[1], v0[2]];
    let mut out = [T::ZERO; 6];
    for (o, row) in out.iter_mut().zip(m.iter()) {
        let mut sum = T::ZERO;
        for (a, b) in row.iter().zip(s0.iter()) {
            sum = sum + *a * *b;
        }
        *o = value(sum)?;
    }
    let [x, y, z, vx, vy, vz] = out;
    Ok(([x, y, z], [vx, vy, vz]))
}

/// The two burns of a transfer from `(r0, v0)` to the origin in the time `tof`, arriving at rest.
/// Use it to plan the final approach of a rendezvous near a circular target.
///
/// `n` is the mean motion of the target in rad/s, `tof` the flight time in s (greater than 0),
/// `r0` the start position and `v0` the start velocity. The first burn `dv1` (length unit per
/// s) changes `v0` to the velocity that reaches the origin at `tof`; the second burn `dv2`
/// cancels the arrival velocity. The method solves the position block of the transition matrix
/// for the start velocity: the in-plane 2 by 2 block by Cramer's rule, and `z` by a quotient.
///
/// # Usage
///
/// Give the start position and velocity, the mean motion `n` in rad/s and a flight time `tof` in s. Avoid flight times where the position block is singular; they return an error.
///
/// # Precision and provenance
///
/// `read: via` the equations given in the work description; locator: missing.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `n`, `tof`, `r0`, `v0` in argument order (`tof` must be finite and
/// greater than 0). [`Error::NoValue`] where the position block is singular: `n tof` close to
/// `k pi` (the `z` part) or at a root of the in-plane determinant `8 (1 - cos x) - 3 x sin x`
/// other than 0 (`x = 2 k pi` and others); the test is `|s| <= sqrt(eps)` for `z` and
/// `|det| <= sqrt(eps)` for the plane, for `n tof` above 1. [`Error::NoValue`] also for a
/// result that is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::relative::cw_two_impulse;
/// let (dv1, dv2) = cw_two_impulse([100.0_f64, 0.0, 0.0], [0.0; 3], 0.0011, 2000.0).unwrap();
/// assert!(dv1[0].is_finite() && dv2[0].is_finite());
/// assert!(cw_two_impulse([1.0_f64, 0.0, 0.0], [0.0; 3], 1.0, core::f64::consts::PI).is_err());
/// ```
///
/// # See also
///
/// [`cw_propagate`] checks the result: propagate `(r0, v0 + dv1)` by `tof`.
///
/// # References
///
/// - Clohessy and Wiltshire (1960), Terminal guidance system for satellite rendezvous, locator missing; role: algorithm; read: none.
/// - Method: `docs/methods/relative.md#cw_two_impulse`.
/// - Gap: no source was read; the two-impulse solution needs a locator.
pub fn cw_two_impulse<T: Float>(
    r0: [T; 3],
    v0: [T; 3],
    n: T,
    tof: T,
) -> Result<([T; 3], [T; 3]), Error> {
    check_mean_motion(n)?;
    if !(tof.is_finite() && tof > T::ZERO) {
        return Err(invalid("tof", "must be finite and greater than 0"));
    }
    check_vec("r0", r0)?;
    check_vec("v0", v0)?;
    let nt = n * tof;
    let c = nt.cos();
    let s = nt.sin();
    let half = (nt * T::HALF).sin();
    let omc = T::TWO * half * half;
    let four = T::from(4);
    let three = T::from(3);
    let six = T::from(6);
    let limit = T::EPSILON.sqrt();
    let det = T::from(8) * omc - three * nt * s;
    if nt > T::ONE && (det.abs() <= limit || s.abs() <= limit) {
        return Err(no_value(
            "the position block is singular at this flight time (n tof near k pi or a root of the plane determinant)",
        ));
    }
    if s == T::ZERO {
        return Err(no_value(
            "the position block is singular at this flight time",
        ));
    }
    // In-plane block B = [[s/n, 2 omc/n], [-2 omc/n, (4 s - 3 nt)/n]]; det B = det / n^2.
    let b11 = s / n;
    let b12 = T::TWO * omc / n;
    let b22 = (four * s - three * nt) / n;
    let det_b = det / (n * n);
    // Right side: -(Phi_rr r0), in the plane.
    let p0 = -((four - three * c) * r0[0]);
    let p1 = -(six * (s - nt) * r0[0] + r0[1]);
    let wx = (b22 * p0 - b12 * p1) / det_b;
    let wy = (b12 * p0 + b11 * p1) / det_b;
    let wz = -(c * r0[2]) * n / s;
    let dv1 = [wx - v0[0], wy - v0[1], wz - v0[2]];
    let ax = three * n * s * r0[0] + c * wx + T::TWO * s * wy;
    let ay = -(six * n * omc) * r0[0] - T::TWO * s * wx + (four * c - three) * wy;
    let az = -(n * s) * r0[2] + c * wz;
    let dv2 = [-ax, -ay, -az];
    for e in dv1.iter().chain(dv2.iter()) {
        value(*e)?;
    }
    Ok((dv1, dv2))
}

/// The drift along the track per orbit of a chaser whose semi-major axis differs by `da`.
/// Use it to size a coasting phase of a rendezvous.
///
/// Returns `-3 pi da` (same length unit as `da`): a chaser on a higher orbit (`da > 0`) falls
/// behind (negative along-track drift). The rate is [`hill_drift_rate`].
///
/// # Usage
///
/// Give the difference `da` in semi-major axis (chaser minus target) in any length unit. The result is in the same unit.
///
/// # Precision and provenance
///
/// Derived: the rate of [`hill_drift_rate`] times the period `2 pi / n`. `read: via` the task
/// text; locator: missing.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `da` is not finite; [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// let d = ricemath_orbit::relative::hill_drift_per_orbit(1.0_f64).unwrap();
/// assert!((d + 3.0 * core::f64::consts::PI).abs() < 1e-15);
/// ```
///
/// # See also
///
/// [`hill_drift_rate`] gives the rate; [`cw_propagate`] gives the full motion.
///
/// # References
///
/// - Clohessy and Wiltshire (1960), Terminal guidance system for satellite rendezvous, locator missing; role: formula; read: none.
/// - Method: `docs/methods/relative.md#hill_drift_per_orbit`.
/// - Gap: no source was read; the drift formula needs a locator.
pub fn hill_drift_per_orbit<T: Float>(da: T) -> Result<T, Error> {
    if !da.is_finite() {
        return Err(invalid("da", "must be finite"));
    }
    value(-(T::from(3) * T::PI * da))
}

/// The rate of the along-track drift for a difference `da` in semi-major axis.
/// Use it with [`hill_drift_per_orbit`] for a drift time.
///
/// Returns `-(3/2) n da` (length unit per s, for `n` in rad/s).
///
/// # Usage
///
/// Give the mean motion `n` of the target in rad/s and the difference `da` in semi-major axis. The result is in the length unit of `da` per s.
///
/// # Precision and provenance
///
/// Derived (the secular term of the along-track line of the module doc): `read: via` the task
/// text; locator: missing.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `n` (finite, above 0) and `da` (finite) in argument order.
///
/// # Examples
///
/// ```
/// let v = ricemath_orbit::relative::hill_drift_rate(0.001_f64, 10.0).unwrap();
/// assert!((v + 0.015).abs() < 1e-15);
/// ```
///
/// # See also
///
/// [`hill_drift_per_orbit`] gives the drift for one whole orbit.
///
/// # References
///
/// - Clohessy and Wiltshire (1960), Terminal guidance system for satellite rendezvous, locator missing; role: formula; read: none.
/// - Method: `docs/methods/relative.md#hill_drift_rate`.
/// - Gap: no source was read; the drift formula needs a locator.
pub fn hill_drift_rate<T: Float>(n: T, da: T) -> Result<T, Error> {
    check_mean_motion(n)?;
    if !da.is_finite() {
        return Err(invalid("da", "must be finite"));
    }
    value(-(T::from(3) * T::HALF * n * da))
}
