//! The circular restricted three-body problem (CR3BP): acceleration, Jacobi constant and the
//! five Lagrange points.
//!
//! Use it to find where a small body can rest in the rotating frame of two large bodies (for
//! example the Earth-Moon or Sun-Earth points) and to check an integration by its Jacobi constant.
//!
//! Units: distance between the two bodies, total mass and angular rate are all 1. With
//! `m = m2 / (m1 + m2)` and `0 < m <= 1/2`, body 1 is at `(-m, 0, 0)` and body 2 at
//! `(1 - m, 0, 0)`. The frame rotates with the bodies. With `r1` and `r2` the distances to
//! body 1 and body 2:
//!
//! ```text
//! ax = 2 vy + x - (1-m)(x+m)/r1^3 - m(x-1+m)/r2^3
//! ay = -2 vx + y (1 - (1-m)/r1^3 - m/r2^3)
//! az = -z ((1-m)/r1^3 + m/r2^3)
//! C  = x^2 + y^2 + 2(1-m)/r1 + 2m/r2 - v^2
//! ```
//!
//! Some books add `m (1 - m)` to `C`; the value here does not. `C` is constant along a path.
//! L4 and L5 are at `(1/2 - m, +-sqrt(3)/2)`. L1, L2 and L3 are the roots of `ax = 0` on the
//! x axis; each is found by a bracketed Newton method in the distance from the near body
//! (body 2 for L1 and L2, body 1 for L3), so a small `m` such as `3e-6` keeps its digits.
//!
//! A position at a body is an error (`InvalidInput`, name `"r"`). Nothing here allocates.
//! Spec: `spec/three_body.yaml`. Measured accuracy: `docs/expansion/three-body-and-covariance.md`.
//!
//! Sources (see the spec): Szebehely, Theory of Orbits, 1967; Curtis, Orbital Mechanics for
//! Engineering Students, 4th ed. 2020; Vallado, 4th ed. 2013. None was opened for this code;
//! the formulas are the ones of the task text.

use crate::error::{Error, check_finite, invalid, no_value, value};
use crate::float::Float;
use crate::types::State;

/// The five Lagrange points in CR3BP units, each `[x, y, z]` with `z = 0`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LagrangePoints<T> {
    /// Between the bodies.
    pub l1: [T; 3],
    /// Beyond body 2.
    pub l2: [T; 3],
    /// Beyond body 1.
    pub l3: [T; 3],
    /// Leads body 2 by 60 degrees (`y > 0`).
    pub l4: [T; 3],
    /// Trails body 2 by 60 degrees (`y < 0`).
    pub l5: [T; 3],
}

/// Newton steps before [`Error::NoConvergence`].
const NEWTON_STEPS: u16 = 200;

fn two<T: Float>() -> T {
    T::TWO
}

fn check_m<T: Float>(m: T) -> Result<(), Error> {
    if m.is_finite() && m > T::ZERO && m <= T::HALF {
        Ok(())
    } else {
        Err(invalid(
            "m",
            "must be finite, greater than 0 and at most 1/2",
        ))
    }
}

fn check_parts<T: Float>(name: &'static str, v: [T; 3]) -> Result<(), Error> {
    v.iter().try_for_each(|&x| check_finite(name, x))
}

/// `(r1, r2)`, the distances to the two bodies; an error at a body.
fn distances<T: Float>(r: [T; 3], m: T) -> Result<(T, T), Error> {
    let [x, y, z] = r;
    let r1 = ((x + m) * (x + m) + y * y + z * z).sqrt();
    let r2 = ((x - T::ONE + m) * (x - T::ONE + m) + y * y + z * z).sqrt();
    if r1 > T::ZERO && r2 > T::ZERO {
        Ok((r1, r2))
    } else {
        Err(invalid("r", "must not be at a body"))
    }
}

/// The mass ratio `m = m2 / (m1 + m2)`. Use it to set up the other three-body calls.
///
/// # Usage
///
/// Pass the two masses in one unit; body 1 is the larger one.
///
/// # Errors
///
/// `InvalidInput` (`"m1"`, `"m2"`) unless both are finite and greater than 0, and
/// `InvalidInput` (`"m2"`) when `m2 > m1` (name the larger body 1: `m <= 1/2`).
///
/// # Examples
///
/// ```
/// use ricemath_orbit::three_body::cr3bp_mass_ratio;
/// let m = cr3bp_mass_ratio(81.0_f64, 1.0).unwrap();
/// assert!((m - 1.0 / 82.0).abs() < 1e-15);
/// ```
///
/// # See also
///
/// [`lagrange_points`] takes the result.
///
/// # References
///
/// - Method: `docs/methods/three_body.md#cr3bp_mass_ratio`.
/// - Status: complete.
pub fn cr3bp_mass_ratio<T: Float>(m1: T, m2: T) -> Result<T, Error> {
    if !(m1.is_finite() && m1 > T::ZERO) {
        return Err(invalid("m1", "must be finite and greater than 0"));
    }
    if !(m2.is_finite() && m2 > T::ZERO) {
        return Err(invalid("m2", "must be finite and greater than 0"));
    }
    if m2 > m1 {
        return Err(invalid("m2", "must not exceed m1"));
    }
    value(m2 / (m1 + m2))
}

/// The acceleration in the rotating frame (CR3BP units) at position `r` with velocity `v`. Use it to integrate a path.
///
/// # Usage
///
/// Use CR3BP units (distance, total mass and angular rate are 1; the frame turns with the bodies). `m` is `m2/(m1+m2)` in `(0, 1/2]`.
///
/// # Errors
///
/// `InvalidInput`: `"r"` not finite or at a body, `"v"` not finite, `"m"` outside `(0, 1/2]`.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::three_body::cr3bp_acceleration;
/// let a = cr3bp_acceleration([0.5_f64, 0.0, 0.0], [0.0; 3], 0.01).unwrap();
/// assert!(a[0].is_finite());
/// ```
///
/// # See also
///
/// [`jacobi_constant`] is the conserved quantity of this motion.
///
/// # References
///
/// - Method: `docs/methods/three_body.md#cr3bp_acceleration`.
/// - Status: complete.
pub fn cr3bp_acceleration<T: Float>(r: [T; 3], v: [T; 3], m: T) -> Result<[T; 3], Error> {
    check_parts("r", r)?;
    check_parts("v", v)?;
    check_m(m)?;
    let [x, y, z] = r;
    let [vx, vy, _] = v;
    let (r1, r2) = distances(r, m)?;
    let k1 = (T::ONE - m) / (r1 * r1 * r1);
    let k2 = m / (r2 * r2 * r2);
    let ax = two::<T>() * vy + x - k1 * (x + m) - k2 * (x - T::ONE + m);
    let ay = -two::<T>() * vx + y * (T::ONE - k1 - k2);
    let az = -z * (k1 + k2);
    Ok([value(ax)?, value(ay)?, value(az)?])
}

/// The Jacobi constant `C = x^2 + y^2 + 2(1-m)/r1 + 2m/r2 - v^2` (CR3BP units). Use it to check an integration.
///
/// # Usage
///
/// Use CR3BP units, as in [`cr3bp_acceleration`]. The constant has no `m(1-m)` term.
///
/// Some books add `m (1 - m)`; this function does not.
///
/// # Errors
///
/// As [`cr3bp_acceleration`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::three_body::jacobi_constant;
/// let c = jacobi_constant([0.5_f64, 0.0, 0.0], [0.0; 3], 0.01).unwrap();
/// assert!(c > 3.0);
/// ```
///
/// # See also
///
/// [`cr3bp_acceleration`] is the force; [`lagrange_points`] gives the rest points.
///
/// # References
///
/// - Method: `docs/methods/three_body.md#jacobi_constant`.
/// - Status: complete.
pub fn jacobi_constant<T: Float>(r: [T; 3], v: [T; 3], m: T) -> Result<T, Error> {
    check_parts("r", r)?;
    check_parts("v", v)?;
    check_m(m)?;
    let (r1, r2) = distances(r, m)?;
    let [x, y, _] = r;
    let v2 = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
    value(x * x + y * y + two::<T>() * (T::ONE - m) / r1 + two::<T>() * m / r2 - v2)
}

/// A root of a monotone function on `(lo, hi)` by Newton steps kept inside the bracket.
/// `f` gives `(value, slope)`; `rising` tells whether `f` rises with `g`.
fn safe_newton<T: Float>(
    f: impl Fn(T) -> (T, T),
    rising: bool,
    mut lo: T,
    mut hi: T,
    start: T,
) -> Result<T, Error> {
    let mut g = if start > lo && start < hi {
        start
    } else {
        (lo + hi) * T::HALF
    };
    for _ in 0..NEWTON_STEPS {
        let (fv, fp) = f(g);
        if !fv.is_finite() || !fp.is_finite() {
            return Err(no_value("the collinear equation is not finite"));
        }
        if fv == T::ZERO {
            return Ok(g);
        }
        if (fv > T::ZERO) == rising {
            hi = g;
        } else {
            lo = g;
        }
        let mut next = g - fv / fp;
        if !(next > lo && next < hi) {
            next = (lo + hi) * T::HALF;
        }
        let step = (next - g).abs();
        g = next;
        if step <= two::<T>() * T::EPSILON * g.abs() {
            return Ok(g);
        }
    }
    Err(Error::NoConvergence {
        reason: "the collinear Lagrange point search did not converge",
    })
}

/// The five Lagrange points for the mass ratio `m` (CR3BP units). Use them to see where a small body can rest.
///
/// # Usage
///
/// Use CR3BP units. The five points are in the plane of the bodies (`z = 0`).
///
/// L1, L2 and L3 are roots of `ax = 0` on the x axis, found in the distance `g` from the near
/// body so that a small `m` keeps its digits: L1 `x = 1 - m - g`, L2 `x = 1 - m + g`, L3
/// `x = -m - g`. Each of the three equations is monotone in `g` on `(0, 1)`, so the bracket
/// is safe.
///
/// # Errors
///
/// `InvalidInput` (`"m"`) outside `(0, 1/2]`; `NoValue` when a collinear
/// separation cannot be represented or an iterate is not finite; `NoConvergence` after 200 steps.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::three_body::lagrange_points;
/// let p = lagrange_points(0.01215058560962404_f64).unwrap();
/// assert!((p.l1[0] - 0.836915125772357).abs() < 1e-13);
/// ```
///
/// # See also
///
/// [`jacobi_constant`] gives the constant at each point.
///
/// # References
///
/// - Method: `docs/methods/three_body.md#lagrange_points`.
/// - Status: complete.
pub fn lagrange_points<T: Float>(m: T) -> Result<LagrangePoints<T>, Error> {
    check_m(m)?;
    let one = T::ONE;
    let third = one / T::from(3_u16);
    let g0 = (m * third).cbrt();
    // The leading separation is (m/3)^(1/3). If both offsets round to one,
    // the returned coordinates cannot distinguish L1 and L2 from body 2.
    if one - g0 == one && one + g0 == one {
        return Err(no_value(
            "the collinear separation is below coordinate resolution",
        ));
    }
    // L1: f(g) = (1-m-g) - (1-m)/(1-g)^2 + m/g^2, falling.
    let g1 = safe_newton(
        |g| {
            let a = one - g;
            (
                (one - m - g) - (one - m) / (a * a) + m / (g * g),
                -one - two::<T>() * (one - m) / (a * a * a) - two::<T>() * m / (g * g * g),
            )
        },
        false,
        T::ZERO,
        one,
        g0,
    )?;
    // L2: f(g) = (1-m+g) - (1-m)/(1+g)^2 - m/g^2, rising.
    let g2 = safe_newton(
        |g| {
            let a = one + g;
            (
                (one - m + g) - (one - m) / (a * a) - m / (g * g),
                one + two::<T>() * (one - m) / (a * a * a) + two::<T>() * m / (g * g * g),
            )
        },
        true,
        T::ZERO,
        one,
        g0,
    )?;
    // L3: f(g) = -m - g + (1-m)/g^2 + m/(1+g)^2, falling.
    let seven_twelfths = T::from(7_u16) / T::from(12_u16);
    let g3 = safe_newton(
        |g| {
            let a = one + g;
            (
                -m - g + (one - m) / (g * g) + m / (a * a),
                -one - two::<T>() * (one - m) / (g * g * g) - two::<T>() * m / (a * a * a),
            )
        },
        false,
        T::ZERO,
        one,
        one - seven_twelfths * m,
    )?;
    let secondary = one - m;
    let x1 = secondary - g1;
    let x2 = secondary + g2;
    let x3 = -m - g3;
    if !(x1 > -m && x1 < secondary && x2 > secondary && x3 < -m) {
        return Err(no_value(
            "the collinear separation is below coordinate resolution",
        ));
    }
    let h = T::from(3_u16).sqrt() * T::HALF;
    let x45 = T::HALF - m;
    Ok(LagrangePoints {
        l1: [x1, T::ZERO, T::ZERO],
        l2: [x2, T::ZERO, T::ZERO],
        l3: [x3, T::ZERO, T::ZERO],
        l4: [x45, h, T::ZERO],
        l5: [x45, -h, T::ZERO],
    })
}

fn check_scale<T: Float>(name: &'static str, a: T) -> Result<(), Error> {
    if a.is_finite() && a > T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and greater than 0"))
    }
}

/// The angular rate `n = sqrt(mu_total / a^3)` of the two bodies in rad/s. Use it to change between CR3BP units and seconds.
///
/// # Usage
///
/// Give the sum of the two gravitational parameters in m^3/s^2 and the distance in m.
///
/// # Errors
///
/// `InvalidInput` (`"mu_total"`, `"a"`) unless finite and greater than 0; `NoValue` on overflow.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::three_body::cr3bp_angular_rate;
/// let n = cr3bp_angular_rate(4.0e14_f64, 3.84e8).unwrap();
/// assert!(n > 0.0);
/// ```
///
/// # See also
///
/// [`cr3bp_to_si`] uses the rate.
///
/// # References
///
/// - Method: `docs/methods/three_body.md#cr3bp_angular_rate`.
/// - Status: complete.
pub fn cr3bp_angular_rate<T: Float>(mu_total: T, a: T) -> Result<T, Error> {
    check_scale("mu_total", mu_total)?;
    check_scale("a", a)?;
    value((mu_total / (a * a * a)).sqrt())
}

/// A state in CR3BP units to metres and metres per second. Use it to show a result in SI units.
///
/// # Usage
///
/// Give the distance `a` between the bodies in m and the angular rate `n` in rad/s; the result is in m and m/s.
///
/// # Errors
///
/// `InvalidInput` (`"a"`, `"n"`, `"state"`); `NoValue` on overflow.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::{State, three_body::cr3bp_to_si};
/// let s = State { r: [1.0_f64, 0.0, 0.0], v: [0.0, 1.0, 0.0] };
/// let si = cr3bp_to_si(s, 3.844e8, 2.65e-6).unwrap();
/// assert_eq!(si.r[0], 3.844e8);
/// ```
///
/// # See also
///
/// [`cr3bp_from_si`] is the inverse.
///
/// # References
///
/// - Method: `docs/methods/three_body.md#cr3bp_to_si`.
/// - Status: complete.
pub fn cr3bp_to_si<T: Float>(state: State<T>, a: T, n: T) -> Result<State<T>, Error> {
    check_scale("a", a)?;
    check_scale("n", n)?;
    check_parts("state", state.r)?;
    check_parts("state", state.v)?;
    let w = a * n;
    let [x, y, z] = state.r;
    let [vx, vy, vz] = state.v;
    Ok(State {
        r: [value(x * a)?, value(y * a)?, value(z * a)?],
        v: [value(vx * w)?, value(vy * w)?, value(vz * w)?],
    })
}

/// A state in metres and metres per second to CR3BP units. Use it to start an integration from SI data.
///
/// # Usage
///
/// Give the distance `a` between the bodies in m and the angular rate `n` in rad/s; the input is in m and m/s.
///
/// # Errors
///
/// As [`cr3bp_to_si`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::{State, three_body::cr3bp_from_si};
/// let s = State { r: [3.844e8_f64, 0.0, 0.0], v: [0.0, 1000.0, 0.0] };
/// let u = cr3bp_from_si(s, 3.844e8, 2.65e-6).unwrap();
/// assert_eq!(u.r[0], 1.0);
/// ```
///
/// # See also
///
/// [`cr3bp_to_si`] is the inverse.
///
/// # References
///
/// - Method: `docs/methods/three_body.md#cr3bp_from_si`.
/// - Status: complete.
pub fn cr3bp_from_si<T: Float>(state: State<T>, a: T, n: T) -> Result<State<T>, Error> {
    check_scale("a", a)?;
    check_scale("n", n)?;
    check_parts("state", state.r)?;
    check_parts("state", state.v)?;
    let w = a * n;
    let [x, y, z] = state.r;
    let [vx, vy, vz] = state.v;
    Ok(State {
        r: [value(x / a)?, value(y / a)?, value(z / a)?],
        v: [value(vx / w)?, value(vy / w)?, value(vz / w)?],
    })
}

/// A time in CR3BP units to seconds: `t / n`. Use it to read the length of a path.
///
/// # Usage
///
/// Give the angular rate `n` in rad/s; the time unit of CR3BP is `1/n`.
///
/// # Errors
///
/// `InvalidInput` (`"t"` not finite, `"n"` not above 0).
///
/// # Examples
///
/// ```
/// use ricemath_orbit::three_body::cr3bp_time_to_si;
/// assert_eq!(cr3bp_time_to_si(2.0_f64, 0.5).unwrap(), 4.0);
/// ```
///
/// # See also
///
/// [`cr3bp_time_from_si`] is the inverse.
///
/// # References
///
/// - Method: `docs/methods/three_body.md#cr3bp_time_to_si`.
/// - Status: complete.
pub fn cr3bp_time_to_si<T: Float>(t: T, n: T) -> Result<T, Error> {
    check_finite("t", t)?;
    check_scale("n", n)?;
    value(t / n)
}

/// A time in seconds to CR3BP units: `t n`. Use it to set the length of an integration.
///
/// # Usage
///
/// Give the angular rate `n` in rad/s; the time unit of CR3BP is `1/n`.
///
/// # Errors
///
/// As [`cr3bp_time_to_si`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::three_body::cr3bp_time_from_si;
/// assert_eq!(cr3bp_time_from_si(4.0_f64, 0.5).unwrap(), 2.0);
/// ```
///
/// # See also
///
/// [`cr3bp_time_to_si`] is the inverse.
///
/// # References
///
/// - Method: `docs/methods/three_body.md#cr3bp_time_from_si`.
/// - Status: complete.
pub fn cr3bp_time_from_si<T: Float>(t: T, n: T) -> Result<T, Error> {
    check_finite("t", t)?;
    check_scale("n", n)?;
    value(t * n)
}

#[rustfmt::skip]
#[path = "generated/three_body.rs"]
mod forms;
pub use forms::*;
