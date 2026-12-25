//! Impulsive transfers between circular orbits ([Hohmann](https://en.wikipedia.org/wiki/Hohmann_transfer_orbit) and [bi-elliptic](https://en.wikipedia.org/wiki/Bi-elliptic_transfer)) and plane changes.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names; variant: the field (`dv1`, `dv2`, `dv3`, `tof`) or `-`.
//!
//! Inputs, checked first in the order of the arguments: `r1`, `rb`, `r2`, `mu` finite and
//! greater than 0; `bielliptic` then `rb >= max(r1, r2)`, else `InvalidInput` `"rb"`; `v`,
//! `v1`, `v2` finite and at least 0; `angle` finite, at least 0, and at most the `f64` value
//! of pi (`f32::PI` is larger than that value, so it is rejected).
//!
//! Method (design point C11 of `PLAN.md`; each difference of two square roots is written as a
//! quotient, so that a transfer between two near radii keeps its relative accuracy):
//!
//! 1. `hohmann`: `s = r1 + r2`, `d = (r2 - r1) / s`, `q1 = sqrt(2 r2 / s)`, `q2 = sqrt(2 r1 / s)`;
//!    `dv1 = sqrt(mu / r1) d / (q1 + 1)` (= `sqrt(mu / r1) (q1 - 1)`),
//!    `dv2 = sqrt(mu / r2) d / (1 + q2)` (= `sqrt(mu / r2) (1 - q2)`),
//!    `tof = pi a sqrt(a / mu)` with `a = s / 2`.
//! 2. `bielliptic`: `dv1` as `hohmann` from `r1` to `rb`; `dv3 = -(sqrt(mu / r2) (rb - r2) / (r2 +
//!    rb) / (1 + sqrt(2 rb / (r2 + rb))))`; `dv2 = sqrt(2 mu / rb) (x - y) / (sqrt(x) + sqrt(y))`
//!    with `x = r2 / (r2 + rb)`, `y = r1 / (r1 + rb)` and `x - y = rb (r2 - r1) / ((r2 + rb)
//!    (r1 + rb))`; `tof = pi (a1 sqrt(a1 / mu) + a2 sqrt(a2 / mu))`, `a1 = (r1 + rb) / 2`,
//!    `a2 = (r2 + rb) / 2`.
//! 3. `plane_change`: `2 v sin(angle / 2)`.
//! 4. `combined_plane_change`: `hypot(v1 - v2, 2 sqrt(v1 v2) sin(angle / 2))` (the law of
//!    cosines `sqrt(v1^2 + v2^2 - 2 v1 v2 cos(angle))` cancels at a small angle and near speeds).
//!
//! The tolerance of the rows is `k = 32` times `eps` times the condition scale.

use crate::error::{Error, invalid, value};
use crate::float::Float;
use crate::types::{BiElliptic, Hohmann};

pub use crate::maneuver_u::{
    BiEllipticPropagated, BiEllipticU, HohmannPropagated, HohmannU, bielliptic_propagate,
    bielliptic_u, combined_plane_change_propagate, combined_plane_change_u,
    departure_delta_v_propagate, departure_delta_v_u, hohmann_propagate, hohmann_u,
    phasing_propagate, phasing_u, plane_change_propagate, plane_change_u,
    rendezvous_phase_angle_propagate, rendezvous_phase_angle_u,
};

/// Finite and strictly positive (`r1`, `rb`, `r2`, `mu`).
fn check_positive<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v > T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and greater than 0"))
    }
}

/// Finite and at least 0 (a speed).
fn check_speed<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v >= T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and at least 0"))
    }
}

/// Finite, at least 0, and at most the `f64` value of pi.
///
/// `f32::PI` is above that value, so the same bound rejects it (the f32 fixture does).
fn check_angle<T: Float>(angle: T) -> Result<(), Error> {
    if angle.is_finite() && angle >= T::ZERO && angle.to_f64() <= core::f64::consts::PI {
        Ok(())
    } else {
        Err(invalid("angle", "must be finite and in [0, pi]"))
    }
}

/// Half a period of the ellipse with semi-major axis `a`: `pi a sqrt(a / mu)`.
fn half_period<T: Float>(a: T, mu: T) -> T {
    T::PI * a * (a / mu).sqrt()
}

/// The [Hohmann transfer](https://en.wikipedia.org/wiki/Hohmann_transfer_orbit) between two circular orbits of radii `r1` and `r2`.
/// Use it to plan a direct change of orbit height.
///
/// `dv1` is the burn on the first orbit and `dv2` the burn on the second (negative when the
/// transfer is downward). `tof` is half the period of the transfer ellipse. With
/// `s = r1 + r2`, `d = (r2 - r1) / s`, `q1 = sqrt(2 r2 / s)` and `q2 = sqrt(2 r1 / s)`:
///
/// `dv1 = sqrt(mu / r1) d / (q1 + 1)`, `dv2 = sqrt(mu / r2) d / (1 + q2)`,
/// `tof = pi a sqrt(a / mu)` with `a = s / 2`.
///
/// `r1`, `r2` and `mu` are finite and greater than 0. The quotient form is the one in the
/// module doc: `sqrt(mu / r1) (q1 - 1)` cancels when the two radii are close.
///
/// # Usage
///
/// Plan two coplanar impulsive burns between circular orbits; use [`bielliptic`]
/// for a transfer through a chosen intermediate apoapsis.
/// `r1` and `r2` are finite positive radii in one length unit `L`;
/// `mu` is finite and positive in `L^3/t^2`. Burns are in `L/t`, flight time in `t`.
/// Use radii from the central body, not altitudes. Burns are signed velocity changes:
/// a downward transfer has negative burns; sum their magnitudes for a fuel budget.
///
/// # Precision and provenance
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/maneuver.yaml`; no text source read); locator: missing.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"r1"`, `"r2"` or `"mu"` when that argument is not finite and
/// greater than 0. [`Error::NoValue`] when a result is not a finite value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::hohmann;
/// // Raise a circular orbit in consistent normalized units.
/// let transfer = hohmann(1.0_f64, 2.0, 1.0).unwrap();
/// assert!(transfer.dv1 > 0.0 && transfer.dv2 > 0.0);
/// assert!(transfer.tof > 0.0);
/// ```
///
/// # See also
///
/// [`bielliptic`] uses three burns; [`plane_change`] changes the plane at fixed speed;
/// [`lambert`](crate::lambert()) solves a transfer between arbitrary noncollinear endpoints.
///
/// # References
///
/// - Vallado (2013), Fundamentals of Astrodynamics and Applications, locator missing; role: see-also; read: none.
/// - Method: `docs/methods/maneuver.md#hohmann`.
/// - Status: complete.
pub fn hohmann<T: Float>(r1: T, r2: T, mu: T) -> Result<Hohmann<T>, Error> {
    check_positive("r1", r1)?;
    check_positive("r2", r2)?;
    check_positive("mu", mu)?;
    let s = r1 + r2;
    let d = (r2 - r1) / s;
    let q_to = (T::TWO * r2 / s).sqrt();
    let q_from = (T::TWO * r1 / s).sqrt();
    let dv1 = (mu / r1).sqrt() * d / (q_to + T::ONE);
    let dv2 = (mu / r2).sqrt() * d / (T::ONE + q_from);
    let tof = half_period(s * T::HALF, mu);
    Ok(Hohmann {
        dv1: value(dv1)?,
        dv2: value(dv2)?,
        tof: value(tof)?,
    })
}

/// The [bi-elliptic transfer](https://en.wikipedia.org/wiki/Bi-elliptic_transfer) from radius `r1` through apoapsis `rb` to radius `r2`.
/// Use it to compare this route with a direct two-burn transfer.
///
/// `dv1` is the [Hohmann](https://en.wikipedia.org/wiki/Hohmann_transfer_orbit) departure burn from `r1` to `rb`. At `rb`,
/// `dv2 = sqrt(2 mu / rb) (x - y) / (sqrt(x) + sqrt(y))` with `x = r2 / (r2 + rb)`,
/// `y = r1 / (r1 + rb)` and `x - y = rb (r2 - r1) / ((r2 + rb) (r1 + rb))` (negative when
/// `r2 < r1`). The arrival burn is
/// `dv3 = -(sqrt(mu / r2) (rb - r2) / (r2 + rb) / (1 + sqrt(2 rb / (r2 + rb))))`.
/// `tof = pi (a1 sqrt(a1 / mu) + a2 sqrt(a2 / mu))` with `a1 = (r1 + rb) / 2` and
/// `a2 = (r2 + rb) / 2`.
///
/// `r1`, `rb`, `r2` and `mu` are finite and greater than 0, and `rb` is at least the larger
/// of `r1` and `r2`.
///
/// # Usage
///
/// Plan three coplanar impulsive burns through an intermediate apoapsis;
/// compare with [`hohmann`] for a two-burn transfer.
/// `r1`, `rb`, `r2` are finite positive radii in one length unit `L`, with
/// `rb >= max(r1, r2)`; `mu` is finite and positive in `L^3/t^2`.
/// Burns are signed changes in `L/t`, and total flight time is in `t`.
/// Use radii, not altitudes, and sum burn magnitudes rather than signed burns.
///
/// # Precision and provenance
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/maneuver.yaml`; no text source read); locator: missing.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"r1"`, `"rb"`, `"r2"` or `"mu"` when that argument is not finite
/// and greater than 0, and `"rb"` when `rb` is below `r1` or `r2`. [`Error::NoValue`] when a
/// result is not a finite value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::bielliptic;
/// // Raise the orbit through an apoapsis beyond the arrival radius.
/// let transfer = bielliptic(1.0_f64, 3.0, 2.0, 1.0).unwrap();
/// assert!(transfer.dv1 > 0.0 && transfer.dv2 > 0.0);
/// assert!(transfer.dv3 < 0.0 && transfer.tof > 0.0);
/// ```
///
/// # See also
///
/// [`hohmann`] uses two burns; [`combined_plane_change`] combines a speed and plane change.
///
/// # References
///
/// - Vallado (2013), Fundamentals of Astrodynamics and Applications, locator missing; role: formula; read: none.
/// - Method: `docs/methods/maneuver.md#bielliptic`.
/// - Gap: no source was read and no full derivation is written; Vallado 2013 is named with locator missing.
pub fn bielliptic<T: Float>(r1: T, rb: T, r2: T, mu: T) -> Result<BiElliptic<T>, Error> {
    check_positive("r1", r1)?;
    check_positive("rb", rb)?;
    check_positive("r2", r2)?;
    check_positive("mu", mu)?;
    if rb < r1.max(r2) {
        return Err(invalid("rb", "must be at least the larger of r1 and r2"));
    }
    let s = r1 + rb;
    let d = (rb - r1) / s;
    let q_to = (T::TWO * rb / s).sqrt();
    let dv1 = (mu / r1).sqrt() * d / (q_to + T::ONE);
    let x = r2 / (r2 + rb);
    let y = r1 / (r1 + rb);
    let gap = rb * (r2 - r1) / ((r2 + rb) * (r1 + rb));
    let dv2 = (T::TWO * mu / rb).sqrt() * gap / (x.sqrt() + y.sqrt());
    let q_rb = (T::TWO * rb / (r2 + rb)).sqrt();
    let dv3 = -((mu / r2).sqrt() * (rb - r2) / (r2 + rb) / (T::ONE + q_rb));
    let a1 = (r1 + rb) * T::HALF;
    let a2 = (r2 + rb) * T::HALF;
    let tof = T::PI * (a1 * (a1 / mu).sqrt() + a2 * (a2 / mu).sqrt());
    Ok(BiElliptic {
        dv1: value(dv1)?,
        dv2: value(dv2)?,
        dv3: value(dv3)?,
        tof: value(tof)?,
    })
}

/// The speed change of a plane change by `angle` at speed `v`: `2 v sin(angle / 2)`.
/// Use it to estimate the cost of a change of orbit plane.
///
/// `v` is finite and at least 0. `angle` is finite, at least 0, and at most the `f64` value
/// of pi (radians). `f32::PI` is above that value and is rejected.
///
/// # Usage
///
/// Find the impulse magnitude for a plane change at unchanged speed;
/// use [`combined_plane_change`] if the speed also changes.
/// `v` is a finite nonnegative speed in `L/t`; the result has the same units.
/// `angle` is finite and in `[0, pi]` radians, bounded by the `f64` value of pi.
/// Do not pass degrees. `f32::consts::PI` exceeds the bound and is rejected;
/// use a smaller representable angle or `f64` at that endpoint.
///
/// # Precision and provenance
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/maneuver.yaml`; no text source read); locator: missing.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"v"` when `v` is not finite and at least 0, or `"angle"` when
/// `angle` is not finite and in `[0, pi]` (at most the `f64` value of pi). [`Error::NoValue`]
/// when the result is not a finite value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::plane_change;
/// // Reversing the velocity at unchanged speed costs twice the speed.
/// let dv = plane_change(1.0_f64, core::f64::consts::PI).unwrap();
/// assert!((dv - 2.0).abs() <= 32.0 * f64::EPSILON);
/// ```
///
/// # See also
///
/// [`combined_plane_change`] also changes speed; [`hohmann`] transfers between circular orbits.
///
/// # References
///
/// - Vallado (2013), Fundamentals of Astrodynamics and Applications, locator missing; role: see-also; read: none.
/// - Method: `docs/methods/maneuver.md#plane_change`.
/// - Status: complete.
pub fn plane_change<T: Float>(v: T, angle: T) -> Result<T, Error> {
    check_speed("v", v)?;
    check_angle(angle)?;
    value(T::TWO * v * (angle * T::HALF).sin())
}

/// The speed change of a burn that changes the speed from `v1` to `v2` and the plane by `angle`.
/// Use it to compare one combined burn with separate burns.
///
/// `hypot(v1 - v2, 2 sqrt(v1 v2) sin(angle / 2))`. The law of cosines cancels when the angle is
/// small and the two speeds are close (module doc). `v1` and `v2` are finite and at least 0.
/// `angle` is finite, at least 0, and at most the `f64` value of pi (radians). `f32::PI` is
/// above that value and is rejected.
///
/// # Usage
///
/// Find one impulse magnitude for simultaneous speed and plane changes;
/// use [`plane_change`] when the speed stays constant.
/// `v1` and `v2` are finite nonnegative speeds in the same `L/t` unit;
/// the result is in `L/t`. `angle` is finite and in `[0, pi]` radians,
/// bounded by the `f64` value of pi. Do not pass degrees or signed burns as speeds.
/// `f32::consts::PI` exceeds the bound; use a smaller angle or `f64` there.
///
/// # Precision and provenance
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/maneuver.yaml`; no text source read); locator: missing.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"v1"` or `"v2"` when that speed is not finite and at least 0, or
/// `"angle"` when `angle` is not finite and in `[0, pi]` (at most the `f64` value of pi).
/// [`Error::NoValue`] when the result is not a finite value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::combined_plane_change;
/// // With no plane change, only the speed difference remains (same speed units).
/// let dv = combined_plane_change(3.0_f64, 7.0, 0.0).unwrap();
/// assert_eq!(dv, 4.0);
/// ```
///
/// # See also
///
/// [`plane_change`] keeps the speed fixed; [`hohmann`] gives signed coplanar transfer burns.
///
/// # References
///
/// - Vallado (2013), Fundamentals of Astrodynamics and Applications, locator missing; role: see-also; read: none.
/// - Method: `docs/methods/maneuver.md#combined_plane_change`.
/// - Status: complete.
pub fn combined_plane_change<T: Float>(v1: T, v2: T, angle: T) -> Result<T, Error> {
    check_speed("v1", v1)?;
    check_speed("v2", v2)?;
    check_angle(angle)?;
    let lateral = T::TWO * (v1 * v2).sqrt() * (angle * T::HALF).sin();
    value((v1 - v2).hypot(lateral))
}

/// The burn from a circular orbit of radius `r` to hyperbolic excess speed `v_inf`.
/// Use it to estimate a departure burn.
///
/// Returns `sqrt(v_inf^2 + 2 mu/r) - sqrt(mu/r)` as a rationalized
/// difference, with scaled products to avoid squaring the excess speed.
///
/// # Usage
///
/// Supply positive circular-orbit radius `r`, nonnegative excess speed `v_inf`,
/// and positive gravitational parameter `mu`. Use consistent length and time
/// units; the returned burn magnitude has the same speed unit as `v_inf`.
///
/// # Precision and provenance
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/phasing.yaml`; no text source read); locator: missing.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonpositive or nonfinite `r` or `mu`,
/// or negative or nonfinite `v_inf`, checked in argument order.
/// Returns [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// let dv = ricemath_orbit::maneuver::departure_delta_v(1.0_f64, 0.0, 1.0).unwrap();
/// assert!((dv - (2.0_f64.sqrt() - 1.0)).abs() < 1e-15);
/// ```
///
/// # See also
///
/// [`hohmann`] computes burns between circular orbits; [`combined_plane_change`]
/// combines a speed change with an inclination change.
///
/// # References
///
/// - Vallado (2013), Fundamentals of Astrodynamics and Applications, locator missing; role: formula; read: none.
/// - Method: `docs/methods/maneuver.md#departure_delta_v`.
/// - Gap: no source was read and no full derivation is written; Vallado 2013 is named with locator missing.
pub fn departure_delta_v<T: Float>(r: T, v_inf: T, mu: T) -> Result<T, Error> {
    check_positive("r", r)?;
    check_speed("v_inf", v_inf)?;
    check_positive("mu", mu)?;
    let circular = (mu / r).sqrt();
    let hyperbolic = v_inf.hypot(T::TWO.sqrt() * circular);
    let ratio = circular / hyperbolic;
    value((v_inf * (v_inf / hyperbolic) + circular * ratio) / (T::ONE + ratio))
}

/// Two equal burn magnitudes and the elapsed time for a phasing maneuver.
/// Use it to close an angular gap to another body.
///
/// The target leads by `phase` radians, with `abs(phase) < 2 pi`. The chaser
/// completes `revs` ellipses of period `(2 pi revs - phase) / (revs n)`, where
/// `n = sqrt(mu/r^3)`. The ellipse passes through radius `r`; both burns are
/// the absolute difference between its [vis-viva](https://en.wikipedia.org/wiki/Vis-viva_equation) speed and circular speed.
/// Logarithmic forms retain small phase angles without subtracting near speeds.
///
/// # Usage
///
/// Supply the shared circular-orbit radius `r`, target lead `phase` in radians,
/// positive revolution count `revs`, and positive gravitational parameter `mu`.
/// Use consistent length and time units. The result holds the two burn magnitudes
/// and total flight time.
///
/// # Precision and provenance
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/phasing.yaml`; no text source read); locator: missing.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonpositive or nonfinite `r` or `mu`,
/// nonfinite or out-of-range `phase`, or zero `revs`, in argument order.
/// An ellipse with nonpositive period or other apsis returns `"phase"`.
/// Returns [`Error::NoValue`] if a result is not finite.
///
/// # Examples
///
/// ```
/// let h = ricemath_orbit::maneuver::phasing(1.0_f64, 0.0, 2, 1.0).unwrap();
/// assert_eq!(h.dv1, 0.0);
/// assert!((h.tof - 4.0 * core::f64::consts::PI).abs() < 1e-14);
/// ```
///
/// # See also
///
/// [`rendezvous_phase_angle`] gives the lead for a [Hohmann](https://en.wikipedia.org/wiki/Hohmann_transfer_orbit) rendezvous;
/// [`Hohmann`] describes the returned burn magnitudes and time.
///
/// # References
///
/// - Vallado (2013), Fundamentals of Astrodynamics and Applications, locator missing; role: formula; read: none.
/// - Method: `docs/methods/maneuver.md#phasing`.
/// - Gap: no source was read and no full derivation is written; Vallado 2013 is named with locator missing.
pub fn phasing<T: Float>(r: T, phase: T, revs: u32, mu: T) -> Result<Hohmann<T>, Error> {
    check_positive("r", r)?;
    if !phase.is_finite() || phase.abs().to_f64() >= core::f64::consts::TAU {
        return Err(invalid(
            "phase",
            "must be finite and have magnitude below 2 pi",
        ));
    }
    if revs == 0 {
        return Err(invalid("revs", "must be greater than 0"));
    }
    check_positive("mu", mu)?;
    let [lo1, lo2, hi1, hi2] = revs.to_le_bytes();
    let turns = T::from(u16::from_le_bytes([hi1, hi2])) * T::from(256) * T::from(256)
        + T::from(u16::from_le_bytes([lo1, lo2]));
    let fraction = -phase / (T::TAU * turns);
    // r/a - 1, computed without rounding a/r to one at a small phase.
    let gap = (-(T::TWO / T::from(3)) * fraction.ln_1p()).exp_m1();
    if fraction <= -T::ONE || gap >= T::ONE {
        return Err(invalid("phase", "period and other apsis must be positive"));
    }
    let circular = (mu / r).sqrt();
    let dv = circular * gap.abs() / ((T::ONE - gap).sqrt() + T::ONE);
    let tof = (T::TAU * turns - phase) * r / circular;
    Ok(Hohmann {
        dv1: value(dv)?,
        dv2: value(dv)?,
        tof: value(tof)?,
    })
}

/// Initial target lead angle for a [Hohmann](https://en.wikipedia.org/wiki/Hohmann_transfer_orbit) rendezvous from `r1` to `r2`.
/// Use it to time a meeting between circular paths in the same plane.
///
/// Returns `pi (1 - ((r1 + r2)/(2 r2))^(3/2))` in radians, without wrapping.
/// The logarithmic form preserves the angle when the radii are nearly equal.
/// `mu` is checked for consistency with the [Hohmann](https://en.wikipedia.org/wiki/Hohmann_transfer_orbit) inputs; the angle is independent of it.
///
/// # Usage
///
/// Supply positive departure and target radii `r1` and `r2` in one length unit,
/// with positive `mu` in matching length and time units. The returned angle is
/// the target's initial lead in radians for the transfer computed by [`hohmann`].
///
/// # Precision and provenance
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/phasing.yaml`; no text source read); locator: missing.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonpositive or nonfinite `r1`, `r2`,
/// or `mu`, checked in argument order. Returns [`Error::NoValue`] for a nonfinite result.
///
/// # Examples
///
/// ```
/// let angle = ricemath_orbit::maneuver::rendezvous_phase_angle(1.0_f64, 1.0, 1.0).unwrap();
/// assert_eq!(angle, 0.0);
/// ```
///
/// # See also
///
/// [`hohmann`] computes the transfer burns and time; [`phasing`] adjusts phase
/// while returning to the same circular orbit.
///
/// # References
///
/// - Vallado (2013), Fundamentals of Astrodynamics and Applications, locator missing; role: formula; read: none.
/// - Method: `docs/methods/maneuver.md#rendezvous_phase_angle`.
/// - Gap: no source was read and no full derivation is written; Vallado 2013 is named with locator missing.
pub fn rendezvous_phase_angle<T: Float>(r1: T, r2: T, mu: T) -> Result<T, Error> {
    check_positive("r1", r1)?;
    check_positive("r2", r2)?;
    check_positive("mu", mu)?;
    let offset = ((r1 - r2) / r2) * T::HALF;
    value(-T::PI * ((T::ONE + T::HALF) * offset.ln_1p()).exp_m1())
}
