//! The secular rates of the node, the periapsis and the mean anomaly from the `J2` term of the
//! gravity field (first order), and the inclination of a sun-synchronous orbit.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`; `j2_rates` (variant
//! `raan_dot`, `argp_dot`, `mean_anomaly_dot`) and `sun_synchronous_inclination` (variant `-`).
//!
//! Inputs, checked first in the order of the arguments: `a` finite and greater than 0; `e`
//! (`crate::error::check_elliptic_e`); `i` finite in `[0, pi]`; `raan_dot` finite; `mu`
//! finite and greater than 0; `j2` finite (any sign); `r_eq` finite and greater than 0.
//!
//! Method (design point C12 of `PLAN.md`): `n = sqrt(mu / a) / a`, `p = a (1 - e) (1 + e)`,
//! `q = r_eq / p`, `K = 3 n j2 q^2 / 2`, `eta = sqrt((1 - e) (1 + e))`, `c = cos i`:
//!
//! ```text
//! raan_dot         = -K c
//! argp_dot         = K (5 c^2 - 1) / 2
//! mean_anomaly_dot = n + K eta (3 c^2 - 1) / 2
//! sun-synchronous: c = -raan_dot / K; K == 0 or |c| > 1 gives Error::NoValue; i = acos(c)
//! ```
//!
//! The tolerance of the rows is `k = 32` times `eps` times the condition scale (the
//! cancellation of `5 c^2 - 1` at the critical inclination is in the scale: it comes from the
//! rounding of `i`).

use crate::error::{Error, check_elliptic_e, check_finite, invalid, no_value, value};
use crate::float::Float;
use crate::types::J2Rates;

pub use crate::j2_u::{
    J2RatesPropagated, J2RatesU, apsidal_period_propagate, apsidal_period_u, j2_rates_propagate,
    j2_rates_u, nodal_period_propagate, nodal_period_u, sun_synchronous_inclination_propagate,
    sun_synchronous_inclination_u, sun_synchronous_semi_major_axis_propagate,
    sun_synchronous_semi_major_axis_u,
};

/// `v` finite and greater than 0, or [`Error::InvalidInput`] named `name`.
fn check_positive<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v > T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and greater than 0"))
    }
}

/// `i` finite and in `[0, pi]`, with pi the mathematical constant.
///
/// `f32::PI` is the next value above that constant, so the bound is `f64::PI`. An `f32` equal
/// to `f32::PI` is outside the interval (the same rule as the fixture rows).
fn check_inclination<T: Float>(i: T) -> Result<(), Error> {
    if i.is_finite() && i >= T::ZERO && i.to_f64() <= core::f64::consts::PI {
        Ok(())
    } else {
        Err(invalid("i", "must be finite and in [0, pi]"))
    }
}

/// `n`, `K` and `eta` of the module doc. The caller has checked `a`, `e`, `mu`, `j2` and `r_eq`.
pub(crate) fn factors<T: Float>(a: T, e: T, mu: T, j2: T, r_eq: T) -> (T, T, T) {
    let n = Float::sqrt(mu / a) / a;
    let gap = T::ONE - e;
    let sum = T::ONE + e;
    let p = a * gap * sum;
    let q = r_eq / p;
    let k = T::from(3) * n * j2 * q * q / T::TWO;
    let eta = Float::sqrt(gap * sum);
    (n, k, eta)
}

/// The first-order secular rates of the node, the periapsis and the mean anomaly from `J2`.
/// Use it to estimate average changes rather than changes within one orbit.
///
/// # Usage
///
/// Use this for first-order secular rates from `J2`; use
/// [`sun_synchronous_inclination`] to solve for inclination at a required node rate.
/// Finite `a > 0` and `r_eq > 0` are lengths in `L`; finite `mu > 0` is in `L^3 / t^2`.
/// Dimensionless `e` is finite in `[0, 1)`, `i` finite in `[0, pi]` radians, and
/// `j2` finite and dimensionless with either sign. Rates are in radians per `t`;
/// the mean-anomaly rate includes mean motion.
/// Use semi-major axis `a`, not semi-latus rectum; keep lengths consistent.
/// `f32::PI` rounds above mathematical pi and is rejected as an inclination.
///
/// # Precision and provenance
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/j2.yaml`; no text source read); locator: missing.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside its domain. The name is the first failing
/// argument, in the order `a`, `e`, `i`, `mu`, `j2`, `r_eq`. [`Error::NoValue`] when a rate is
/// not a finite value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::j2_rates;
/// // j2 = 0: the nodal and apsidal rates are 0, and the mean-anomaly rate is the mean motion.
/// // a = 1 and mu = 1 give n = sqrt(mu / a) / a = 1.
/// let rates = j2_rates(1.0_f64, 0.0, 0.0, 1.0, 0.0, 1.0).unwrap();
/// assert_eq!(rates.raan_dot.abs().to_bits(), 0.0_f64.to_bits());
/// assert_eq!(rates.argp_dot.abs().to_bits(), 0.0_f64.to_bits());
/// assert_eq!(rates.mean_anomaly_dot.to_bits(), 1.0_f64.to_bits());
/// ```
///
/// # See also
///
/// [`sun_synchronous_inclination`] solves for an inclination at a required node rate.
///
/// # References
///
/// - Vallado (2013), Fundamentals of Astrodynamics and Applications, locator missing; role: formula; read: none.
/// - Method: `docs/methods/j2.md#j2_rates`.
/// - Gap: no source was read and no full derivation is written; Vallado 2013 is named with locator missing.
pub fn j2_rates<T: Float>(a: T, e: T, i: T, mu: T, j2: T, r_eq: T) -> Result<J2Rates<T>, Error> {
    check_positive("a", a)?;
    check_elliptic_e(e)?;
    check_inclination(i)?;
    check_positive("mu", mu)?;
    check_finite("j2", j2)?;
    check_positive("r_eq", r_eq)?;
    let (n, k, eta) = factors(a, e, mu, j2, r_eq);
    let c = Float::cos(i);
    let c2 = c * c;
    let raan_dot = -k * c;
    let argp_dot = k * (T::from(5) * c2 - T::ONE) / T::TWO;
    let mean_anomaly_dot = n + k * eta * (T::from(3) * c2 - T::ONE) / T::TWO;
    Ok(J2Rates {
        raan_dot: value(raan_dot)?,
        argp_dot: value(argp_dot)?,
        mean_anomaly_dot: value(mean_anomaly_dot)?,
    })
}

/// The inclination of a sun-synchronous orbit for a required nodal rate.
/// Use it to design a path that follows the Sun's apparent motion.
///
/// # Usage
///
/// Use this to find an inclination for a required secular node rate; use
/// [`j2_rates`] to evaluate all rates at a known inclination.
/// Finite `a > 0` and `r_eq > 0` are in `L`; finite `mu > 0` is in `L^3 / t^2`.
/// Dimensionless `e` is finite in `[0, 1)`; dimensionless `j2` and `raan_dot` must
/// be finite, with either sign. `raan_dot` is in radians per `t`; the result is
/// in `[0, pi]` radians. Use a consistent time unit for `mu` and the required rate.
/// Zero `J2` cannot fix an inclination, and rates with `|raan_dot / K| > 1`
/// are unattainable, where `K` is the factor in [`j2_rates`].
///
/// # Precision and provenance
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/j2.yaml`; no text source read); locator: missing.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside its domain. The name is the first failing
/// argument, in the order `a`, `e`, `raan_dot`, `mu`, `j2`, `r_eq`. [`Error::NoValue`] when
/// `K` is 0 or when `|raan_dot / K| > 1` (no inclination has that nodal rate).
/// Also returns [`Error::NoValue`] if arithmetic produces a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::sun_synchronous_inclination;
/// // A zero nodal rate is the inclination pi / 2 (bound: 1e-15).
/// let i = sun_synchronous_inclination(1.0_f64, 0.0, 0.0, 1.0, 1.0, 1.0)
///     .unwrap();
/// assert!((i - core::f64::consts::FRAC_PI_2).abs() <= 1e-15);
/// ```
///
/// # See also
///
/// [`j2_rates`] evaluates the node, periapsis and mean-anomaly rates at the result.
///
/// # References
///
/// - Vallado (2013), Fundamentals of Astrodynamics and Applications, locator missing; role: formula; read: none.
/// - Method: `docs/methods/j2.md#sun_synchronous_inclination`.
/// - Gap: no source was read and no full derivation is written; Vallado 2013 is named with locator missing.
pub fn sun_synchronous_inclination<T: Float>(
    a: T,
    e: T,
    raan_dot: T,
    mu: T,
    j2: T,
    r_eq: T,
) -> Result<T, Error> {
    check_positive("a", a)?;
    check_elliptic_e(e)?;
    check_finite("raan_dot", raan_dot)?;
    check_positive("mu", mu)?;
    check_finite("j2", j2)?;
    check_positive("r_eq", r_eq)?;
    let (_, k, _) = factors(a, e, mu, j2, r_eq);
    if k == T::ZERO {
        return Err(no_value("K is zero"));
    }
    let c = -raan_dot / k;
    if c.abs() > T::ONE {
        return Err(no_value("no inclination has this nodal rate"));
    }
    value(crate::classical::clamp_inclination(Float::acos(c)))
}

/// The period of the node-to-node passage, `2 pi / (mean_anomaly_dot + argp_dot)`.
/// Use it when the central body's bulge changes the crossing time.
///
/// # Usage
///
/// Use this for the time between two passes through the ascending node under first-order `J2`.
/// Inputs and units are those of [`j2_rates`]. The result is in the time unit of `mu`.
/// With `j2 = 0` it is the Kepler period.
///
/// # Precision and provenance
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/j2_periods.yaml`; no text source read); locator: missing.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside its domain; the name is the first failing
/// argument, in the order `a`, `e`, `i`, `mu`, `j2`, `r_eq`. [`Error::NoValue`] when the
/// sum of the two rates is not greater than 0 or the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::j2::nodal_period;
/// // j2 = 0, a = 1, mu = 1: n = 1, so the period is 2 pi.
/// let t = nodal_period(1.0_f64, 0.0, 0.0, 1.0, 0.0, 1.0).unwrap();
/// assert!((t - core::f64::consts::TAU).abs() <= 1e-15);
/// ```
///
/// # See also
///
/// [`apsidal_period`] gives the period of the periapsis rotation.
///
/// # References
///
/// - Vallado (2013), Fundamentals of Astrodynamics and Applications, locator missing; role: formula; read: none.
/// - Method: `docs/methods/j2.md#nodal_period`.
/// - Gap: no source was read and no full derivation is written; Vallado 2013 is named with locator missing.
pub fn nodal_period<T: Float>(a: T, e: T, i: T, mu: T, j2: T, r_eq: T) -> Result<T, Error> {
    let rates = j2_rates(a, e, i, mu, j2, r_eq)?;
    let rate = rates.mean_anomaly_dot + rates.argp_dot;
    if rate > T::ZERO {
        value(T::TAU / rate)
    } else {
        Err(no_value(
            "the rate of the argument of latitude is not positive",
        ))
    }
}

/// The period of the periapsis rotation, `2 pi / |argp_dot|`.
/// Use it to compare slow changes caused by a planet's bulge.
///
/// # Usage
///
/// Use this for the time of one turn of the line of apsides under first-order `J2`.
/// Inputs and units are those of [`j2_rates`]. The result is in the time unit of `mu`.
/// It is not defined at the critical inclination, where the rotation is 0.
///
/// # Precision and provenance
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/j2_periods.yaml`; no text source read); locator: missing.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside its domain; the name is the first failing
/// argument, in the order `a`, `e`, `i`, `mu`, `j2`, `r_eq`. [`Error::NoValue`] when
/// `argp_dot` is 0 or the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::j2::apsidal_period;
/// // j2 = 0: the periapsis does not turn.
/// assert!(apsidal_period(1.0_f64, 0.0, 0.0, 1.0, 0.0, 1.0).is_err());
/// ```
///
/// # See also
///
/// [`nodal_period`] gives the period between node passages.
///
/// # References
///
/// - Vallado (2013), Fundamentals of Astrodynamics and Applications, locator missing; role: formula; read: none.
/// - Method: `docs/methods/j2.md#apsidal_period`.
/// - Gap: no source was read and no full derivation is written; Vallado 2013 is named with locator missing.
pub fn apsidal_period<T: Float>(a: T, e: T, i: T, mu: T, j2: T, r_eq: T) -> Result<T, Error> {
    let rate = j2_rates(a, e, i, mu, j2, r_eq)?.argp_dot.abs();
    if rate > T::ZERO {
        value(T::TAU / rate)
    } else {
        Err(no_value("the periapsis does not turn"))
    }
}

/// The semi-major axis of an orbit with a required nodal rate (sun-synchronous design).
/// Use it when you have already chosen the shape and tilt.
///
/// # Usage
///
/// Use this to find `a` for a given `e`, `i` and node rate; use
/// [`sun_synchronous_inclination`] for the inverse. From
/// `raan_dot = -3/2 n j2 (r_eq / p)^2 cos i` the axis is
/// `(-3/2 sqrt(mu) j2 r_eq^2 cos i / ((1 - e^2)^2 raan_dot))^(2/7)`.
/// Units are those of [`j2_rates`]; `raan_dot` is in radians per `t`.
///
/// # Precision and provenance
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/j2_periods.yaml`; no text source read); locator: missing.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an input outside its domain; the name is the first failing
/// argument, in the order `e`, `i`, `raan_dot`, `mu`, `j2`, `r_eq`. [`Error::NoValue`] when
/// the base of the power is not greater than 0 (sign mismatch, `cos i = 0`, `j2 = 0` or
/// `raan_dot = 0`) or the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::j2::sun_synchronous_semi_major_axis;
/// // A rate of the wrong sign has no axis.
/// assert!(sun_synchronous_semi_major_axis(0.0_f64, 0.5, 1e-3, 1.0, 1e-3, 1.0).is_err());
/// ```
///
/// # See also
///
/// [`sun_synchronous_inclination`] is the inverse for the inclination.
///
/// # References
///
/// - Vallado (2013), Fundamentals of Astrodynamics and Applications, locator missing; role: formula; read: none.
/// - Method: `docs/methods/j2.md#sun_synchronous_semi_major_axis`.
/// - Gap: no source was read and no full derivation is written; Vallado 2013 is named with locator missing.
pub fn sun_synchronous_semi_major_axis<T: Float>(
    e: T,
    i: T,
    raan_dot: T,
    mu: T,
    j2: T,
    r_eq: T,
) -> Result<T, Error> {
    check_elliptic_e(e)?;
    check_inclination(i)?;
    check_finite("raan_dot", raan_dot)?;
    check_positive("mu", mu)?;
    check_finite("j2", j2)?;
    check_positive("r_eq", r_eq)?;
    if raan_dot == T::ZERO {
        return Err(no_value("raan_dot is zero"));
    }
    let eta2 = (T::ONE - e) * (T::ONE + e);
    let top = -T::from(3) * Float::sqrt(mu) * j2 * r_eq * r_eq * Float::cos(i) / T::TWO;
    let base = value(top / (eta2 * eta2 * raan_dot))?;
    if base > T::ZERO {
        value(Float::exp(Float::ln(base) * T::TWO / T::from(7)))
    } else {
        Err(no_value("no axis has this nodal rate"))
    }
}
