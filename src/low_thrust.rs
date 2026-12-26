//! Slow transfers with electric propulsion, the Oberth effect and repeat ground tracks.
//!
//! Units: speeds in one length unit per second (for example km/s), accelerations in the same
//! length unit per s squared, times in s, angles in rad. Fixture rows:
//! `tests/data/relative.tsv` (made by `tools/oracle/gen_relative.py`); spec `spec/low_thrust.yaml`.
//!
//! - [`edelbaum_delta_v`], [`edelbaum_start_yaw`], [`constant_acceleration_time`]: the
//!   Edelbaum low-thrust transfer between circular orbits with an inclination change.
//! - [`oberth_excess_speed`]: the excess speed after a burn at the periapsis of a hyperbola.
//!   [`crate::maneuver::departure_delta_v`] gives the burn from a circular orbit; this function
//!   is its inverse direction (the speed for a given burn) and does not repeat it.
//! - [`ground_track_shift`], [`repeat_ground_track_semi_major_axis`]: the westward shift of the
//!   track per orbit, and the circular orbit with a repeating track.
//!
//! The repeat-track function has no J2 term. J2 moves the nodal period of the satellite and
//! the rotation of the node; use [`crate::j2::nodal_period`] for the nodal period at a given
//! orbit and correct the result with it.

use crate::error::{Error, invalid, no_value, value};
use crate::float::Float;

fn check_positive<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v > T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and greater than 0"))
    }
}

/// The delta-v of a low-thrust transfer between circular orbits with an inclination change.
/// Use it to size an electric-propulsion orbit raise with a plane change.
///
/// `v0` and `vf` are the circular speeds of the start and final orbits (km/s or any speed
/// unit), `di` the inclination change in rad, `0 <= di <= 2`. Returns
/// `sqrt(v0^2 - 2 v0 vf cos(pi di / 2) + vf^2)` in the unit of `v0`. The code writes it as
/// `hypot(v0 - vf, 2 sqrt(v0 vf) sin(pi di / 4))`, the same value without cancellation.
///
/// # Usage
///
/// Give the circular speeds `v0` and `vf` of the two orbits in one speed unit and the inclination change `di` in rad (0 to 2). The result is in the same speed unit.
///
/// # Precision and provenance
///
/// Edelbaum, ARS Journal 31(8), 1961: `read: via` the equations given in the work description;
/// locator: missing.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `v0`, `vf` (finite, above 0) and `di` (finite, in `[0, 2]`), in
/// argument order. [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// let dv = ricemath_orbit::low_thrust::edelbaum_delta_v(7.726_f64, 3.0747, 28.5_f64.to_radians()).unwrap();
/// assert!((dv - 5.95097410826).abs() < 1e-9);
/// ```
///
/// # See also
///
/// [`constant_acceleration_time`] turns the delta-v into a time.
///
/// # References
///
/// - Edelbaum (1961), Propulsion requirements for controllable satellites, locator missing; role: formula; read: none.
/// - Method: `docs/methods/low_thrust.md#edelbaum_delta_v`.
/// - Gap: no source was read; Edelbaum's formula needs a locator.
pub fn edelbaum_delta_v<T: Float>(v0: T, vf: T, di: T) -> Result<T, Error> {
    check_edelbaum(v0, vf, di)?;
    let quarter = T::PI * di / T::from(4);
    value((v0 - vf).hypot(T::TWO * (v0 * vf).sqrt() * quarter.sin()))
}

fn check_edelbaum<T: Float>(v0: T, vf: T, di: T) -> Result<(), Error> {
    check_positive("v0", v0)?;
    check_positive("vf", vf)?;
    if di.is_finite() && di >= T::ZERO && di <= T::TWO {
        Ok(())
    } else {
        Err(invalid("di", "must be finite and in [0, 2] rad"))
    }
}

/// The yaw angle of the thrust at the start of an Edelbaum transfer, in rad.
/// Use it with [`edelbaum_delta_v`] to steer the first part of the transfer.
///
/// Returns `b0` with `tan b0 = sin(pi di / 2) / (v0 / vf - cos(pi di / 2))`, computed with
/// `atan2` so that the angle is in `[0, pi]` for the allowed `di`.
///
/// # Usage
///
/// Give the same inputs as [`edelbaum_delta_v`]: two circular speeds and the inclination change in rad. The angle is in rad.
///
/// # Precision and provenance
///
/// Edelbaum, ARS Journal 31(8), 1961: `read: via` the task text; locator: missing.
///
/// # Errors
///
/// The same as [`edelbaum_delta_v`].
///
/// # Examples
///
/// ```
/// let b = ricemath_orbit::low_thrust::edelbaum_start_yaw(7.0_f64, 7.0, 0.0).unwrap();
/// assert_eq!(b, 0.0);
/// ```
///
/// # See also
///
/// [`edelbaum_delta_v`] gives the total speed change.
///
/// # References
///
/// - Edelbaum (1961), Propulsion requirements for controllable satellites, locator missing; role: formula; read: none.
/// - Method: `docs/methods/low_thrust.md#edelbaum_start_yaw`.
/// - Gap: no source was read; Edelbaum's yaw law needs a locator.
pub fn edelbaum_start_yaw<T: Float>(v0: T, vf: T, di: T) -> Result<T, Error> {
    check_edelbaum(v0, vf, di)?;
    let angle = T::PI * di * T::HALF;
    value(angle.sin().atan2(v0 / vf - angle.cos()))
}

/// The time of a burn at constant acceleration: `dv / a`.
/// Use it with [`edelbaum_delta_v`] for the duration of a low-thrust transfer.
///
/// `dv` is a speed (at least 0) and `a` the acceleration (above 0) in the same length unit
/// per s squared. Returns seconds when `dv` is in length per second.
///
/// # Usage
///
/// Give a speed change `dv` and an acceleration `a` in matching units. The result is in seconds when `dv` is per second.
///
/// # Precision and provenance
///
/// `read: via` the task text; locator: missing.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `dv` (finite, at least 0) and `a` (finite, above 0).
///
/// # Examples
///
/// ```
/// let t = ricemath_orbit::low_thrust::constant_acceleration_time(3.0_f64, 1.0e-3).unwrap();
/// assert!((t - 3000.0).abs() < 1e-9);
/// ```
///
/// # See also
///
/// [`edelbaum_delta_v`] gives the speed change of a slow transfer.
///
/// # References
///
/// - Method: `docs/methods/low_thrust.md#constant_acceleration_time`.
/// - Status: complete.
pub fn constant_acceleration_time<T: Float>(dv: T, a: T) -> Result<T, Error> {
    if !(dv.is_finite() && dv >= T::ZERO) {
        return Err(invalid("dv", "must be finite and at least 0"));
    }
    check_positive("a", a)?;
    value(dv / a)
}

/// The excess speed after a burn `dv` at the periapsis of a hyperbola with excess speed `v_inf`.
/// Use it to see how much a burn near a planet gains compared with a burn far away.
///
/// With `q = 2 mu / rp`, returns `sqrt((sqrt(v_inf^2 + q) + dv)^2 - q)`. `v_inf` is at least
/// 0 (0 for a parabola), `dv` is the burn along the velocity (negative for a braking burn),
/// `rp` the periapsis radius and `mu` the gravitational parameter, in consistent units. The
/// code writes `(a + dv)^2 - q` as `e (a + dv + sqrt(q))` with `e = v_inf^2 / (a + sqrt(q)) + dv`
/// and `a = sqrt(v_inf^2 + q)`, to avoid cancellation. For the burn from a circular orbit see
/// [`crate::maneuver::departure_delta_v`].
///
/// # Usage
///
/// Give the speed `v_inf` far away, the burn `dv`, the periapsis radius `rp` and the gravity strength `mu` in consistent units.
///
/// # Precision and provenance
///
/// Derived from the energy equation at periapsis; `read: via` the task text; locator: missing.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `v_inf` (finite, at least 0), `dv` (finite), `rp`, `mu` (finite,
/// above 0), in argument order. [`Error::NoValue`] when the orbit stays bound after the burn.
///
/// # Examples
///
/// ```
/// let v = ricemath_orbit::low_thrust::oberth_excess_speed(0.0_f64, 1.0, 7000.0, 398600.4418).unwrap();
/// assert!(v > 1.0);
/// ```
///
/// # See also
///
/// [`crate::maneuver::departure_delta_v`] gives the burn from a circular orbit.
///
/// # References
///
/// - Method: `docs/methods/low_thrust.md#oberth_excess_speed`.
/// - Status: complete.
pub fn oberth_excess_speed<T: Float>(v_inf: T, dv: T, rp: T, mu: T) -> Result<T, Error> {
    if !(v_inf.is_finite() && v_inf >= T::ZERO) {
        return Err(invalid("v_inf", "must be finite and at least 0"));
    }
    if !dv.is_finite() {
        return Err(invalid("dv", "must be finite"));
    }
    check_positive("rp", rp)?;
    check_positive("mu", mu)?;
    let q = T::TWO * mu / rp;
    let escape = q.sqrt();
    let periapsis = v_inf.hypot(escape);
    let e = v_inf * (v_inf / (periapsis + escape)) + dv;
    if e < T::ZERO {
        return Err(no_value("the orbit stays bound after the burn"));
    }
    value((e * (periapsis + dv + escape)).sqrt())
}

/// The westward shift of the ground track per orbit, in rad (west is negative).
/// Use it to see how far the track moves from one pass to the next.
///
/// Returns `-omega * period`: `period` in s (above 0) and `omega`, the rotation rate of the
/// body in rad/s (finite).
///
/// # Usage
///
/// Give the orbit period in s and the rotation rate of the body in rad/s. The result is in rad.
///
/// # Precision and provenance
///
/// `read: via` the task text; locator: missing.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `period` (finite, above 0) and `omega` (finite).
///
/// # Examples
///
/// ```
/// let d = ricemath_orbit::low_thrust::ground_track_shift(5400.0_f64, 7.2921159e-5).unwrap();
/// assert!(d < 0.0);
/// ```
///
/// # See also
///
/// [`repeat_ground_track_semi_major_axis`] chooses an orbit that repeats its track.
///
/// # References
///
/// - Method: `docs/methods/low_thrust.md#ground_track_shift`.
/// - Status: complete.
pub fn ground_track_shift<T: Float>(period: T, omega: T) -> Result<T, Error> {
    check_positive("period", period)?;
    if !omega.is_finite() {
        return Err(invalid("omega", "must be finite"));
    }
    value(-(omega * period))
}

/// The semi-major axis of a circular orbit whose ground track repeats after `revs` orbits in `days` days.
/// Use it to choose an altitude for a survey or a repeat-pass mission.
///
/// With `P = 2 pi days / (omega revs)` returns `(mu (P / 2 pi)^2)^(1/3)`, in the length unit of
/// `mu`. `days` is the number of body rotations (of period `2 pi / omega`). There is no J2
/// term: J2 changes the nodal period and the rotation of the node, so the true repeat orbit
/// is at another radius; use [`crate::j2::nodal_period`] to find the nodal period of a trial
/// orbit and correct the axis.
///
/// # Usage
///
/// Give the number of orbits `revs` and of body turns `days` of one repeat cycle, the rotation rate `omega` in rad/s and `mu`. The result is in the length unit of `mu`.
///
/// # Precision and provenance
///
/// Derived from Kepler's third law; `read: via` the task text; locator: missing.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `revs` and `days` (0), `omega` and `mu` (finite, above 0), in
/// argument order. [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// let a = ricemath_orbit::low_thrust::repeat_ground_track_semi_major_axis(15, 1, 7.2921159e-5_f64, 398600.4418).unwrap();
/// assert!(a > 6378.0 && a < 7000.0);
/// ```
///
/// # See also
///
/// [`ground_track_shift`] gives the shift per orbit; [`crate::j2::nodal_period`] gives the nodal period with J2.
///
/// # References
///
/// - Method: `docs/methods/low_thrust.md#repeat_ground_track_semi_major_axis`.
/// - Status: complete.
pub fn repeat_ground_track_semi_major_axis<T: Float>(
    revs: u32,
    days: u32,
    omega: T,
    mu: T,
) -> Result<T, Error> {
    if revs == 0 {
        return Err(invalid("revs", "must be greater than 0"));
    }
    if days == 0 {
        return Err(invalid("days", "must be greater than 0"));
    }
    check_positive("omega", omega)?;
    check_positive("mu", mu)?;
    let ratio = turns::<T>(days) / (omega * turns::<T>(revs));
    value((mu * ratio * ratio).cbrt())
}

/// A `u32` as a float without a cast.
fn turns<T: Float>(k: u32) -> T {
    let [lo1, lo2, hi1, hi2] = k.to_le_bytes();
    T::from(u16::from_le_bytes([hi1, hi2])) * T::from(256) * T::from(256)
        + T::from(u16::from_le_bytes([lo1, lo2]))
}
