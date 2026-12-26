//! The solutions of [Kepler's equation](https://en.wikipedia.org/wiki/Kepler%27s_equation): the eccentric, hyperbolic and true anomaly from the mean
//! anomaly, for the ellipse, the parabola and the hyperbola.
//!
//! ```text
//! pub fn eccentric_from_mean<T: Float>(mean_anomaly: T, e: T) -> Result<T, Error>
//! pub fn hyperbolic_from_mean<T: Float>(mean_anomaly: T, e: T) -> Result<T, Error>
//! pub fn true_from_parabolic_mean<T: Float>(mean_anomaly: T) -> Result<T, Error>
//! pub fn parabolic_mean_from_true<T: Float>(true_anomaly: T) -> Result<T, Error>
//! pub fn true_from_mean<T: Float>(mean_anomaly: T, e: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names (variant `-`).
//!
//! Inputs, checked first in this order: the anomaly finite (`crate::error::check_finite`, name
//! `"mean_anomaly"` or `"true_anomaly"`); then `e`: `eccentric_from_mean`
//! `crate::error::check_elliptic_e`, `hyperbolic_from_mean` `crate::error::check_hyperbolic_e`,
//! `true_from_mean` finite and at least 0 (`crate::error::invalid("e", ..)`). Each result goes
//! through `crate::error::value`.
//!
//! Method (design point C8 of `PLAN.md`):
//!
//! 1. `eccentric_from_mean`: the root `E` of `E - e sin E = M` with the same number of turns.
//!    `e == 0`: `E = M`. Else `n = round(M / (2 pi))`, `m = M - n 2 pi` (in `[-pi, pi]`),
//!    solve for `|m|` and give the sign of `m`, then `E = E_m + n 2 pi`. For `0 < x <= pi` the
//!    function `f(x) = mean_from_eccentric(x, e) - |m|` (the stable form of
//!    `crate::anomaly::mean_from_eccentric`) rises and is convex, so [Newton steps](https://en.wikipedia.org/wiki/Newton%27s_method) from a point
//!    with `f >= 0` fall to the root without overshoot. Start: `hi = min(|m| + e, pi)`,
//!    `lo = |m|`; `c = cbrt(6 |m|)`: when `c < hi` and `f(c) >= 0`, `hi = c`, else when
//!    `c > lo`, `lo = c`. Iterate from `x = hi`: `x' = x - f(x) / f'(x)` with
//!    `f'(x) = (1 - e) + 2 e sin^2(x / 2)`; when `x'` is not inside `[lo, x]`, take
//!    `(lo + x) / 2`. Stop when `f(x) == 0` or `|x' - x| <= 2 EPSILON x'`; at most 100 steps,
//!    then `Error::NoConvergence`. `m == 0` gives 0; `|m| == pi` gives `pi`.
//! 2. `hyperbolic_from_mean`: the root `H` of `e sinh H - H = M`; odd in `M` (solve for `|M|`).
//!    `M == 0` gives 0. `f(x) = mean_from_hyperbolic(x, e) - |M|` rises and is convex for
//!    `x >= 0`. Bounds: `lo = asinh(|M| / e)`, `hi = min(|M| / (e - 1), cbrt(6 |M| / e))`; when
//!    `b = asinh(2 |M| / e) < hi` and `f(b) >= 0`, `hi = b`. [Newton steps](https://en.wikipedia.org/wiki/Newton%27s_method) from `x = hi` as in 1,
//!    with `f'(x) = (e - 1) + 2 e sinh^2(x / 2)` (the stable form of `e cosh x - 1`); at most
//!    100 steps.
//! 3. `true_from_parabolic_mean`: the parabolic mean anomaly is `M = D + D^3 / 3` with
//!    `D = tan(nu / 2)` (that is `M = sqrt(mu / (2 q^3)) (t - tp)`, `q` the periapsis radius).
//!    `D = 2 sinh(asinh(3 M / 2) / 3)` (the real root of the cubic), `nu = 2 atan(D)`.
//! 4. `parabolic_mean_from_true`: `|nu| >= pi` uses the real pi, so `f64::PI` is finite and
//!    `f32::PI` gives `Error::NoValue`. Reject `a = |nu| > T::PI`; else `D = tan(a / 2)` must
//!    be finite and nonnegative. Compute `M = D (1 + D^2 / 3)` with the sign of `nu`;
//!    an overflow gives `Error::NoValue`.
//! 5. `true_from_mean`: `e < 1`: `crate::anomaly::true_from_eccentric(eccentric_from_mean(M, e),
//!    e)`; `e == 1`: `true_from_parabolic_mean(M)` (`M` is then the parabolic mean anomaly of
//!    3); `e > 1`: `crate::anomaly::true_from_hyperbolic(hyperbolic_from_mean(M, e), e)`.
//!
//! The stable residual keeps the relative accuracy of the root at `e` near 1 and a small `M`
//! (the textbook residual `E - e sin E - M` loses it there). The tolerance of a solver row is
//! `k = 64` times `eps` times the condition scale of the row; that scale holds the condition of
//! the root with respect to `M` and `e`, which is large at `e` near 1.

use crate::anomaly::{
    eccentric_from_true, hyperbolic_from_true, mean_from_eccentric, mean_from_hyperbolic,
    true_from_eccentric, true_from_hyperbolic,
};
use crate::error::{Error, check_elliptic_e, check_finite, check_hyperbolic_e, invalid, value};
use crate::float::Float;

pub use crate::kepler_u::{
    eccentric_from_mean_propagate, eccentric_from_mean_u, hyperbolic_from_mean_propagate,
    hyperbolic_from_mean_u, parabolic_mean_from_true_propagate, parabolic_mean_from_true_u,
    time_of_flight_propagate, time_of_flight_u, true_at_time_propagate, true_at_time_u,
    true_from_mean_propagate, true_from_mean_u, true_from_parabolic_mean_propagate,
    true_from_parabolic_mean_u,
};

/// The step limit of the [Newton](https://en.wikipedia.org/wiki/Newton%27s_method) solvers.
const MAX_STEPS: u32 = 100;

fn small<T: Float>(n: u16) -> T {
    T::from(n)
}

/// [Newton steps](https://en.wikipedia.org/wiki/Newton%27s_method) from `hi` (where `f >= 0`) on a rising convex `f` with derivative `df`; `lo`
/// is a lower bound of the root. A step outside `[lo, x]` becomes the midpoint.
fn newton<T: Float>(lo: T, hi: T, f: impl Fn(T) -> T, df: impl Fn(T) -> T) -> Result<T, Error> {
    let (mut lo, mut hi) = (lo, hi);
    let mut x = hi;
    for _ in 0..MAX_STEPS {
        let fx = f(x);
        if fx == T::ZERO {
            return Ok(x);
        }
        if fx > T::ZERO {
            hi = x;
        } else {
            lo = x;
        }
        let mut next = x - fx / df(x);
        if !(next >= lo && next <= hi) {
            next = (lo + hi) * T::HALF;
        }
        if (next - x).abs() <= T::TWO * T::EPSILON * next {
            return Ok(next);
        }
        x = next;
    }
    Err(Error::NoConvergence {
        reason: "Kepler's equation: the step limit was reached",
    })
}

/// The eccentric anomaly `E` of an ellipse from the mean anomaly: the root of
/// `E - e sin E = M` with the same number of turns as `M`.
/// Use it to solve for position from a time coordinate.
///
/// `mean_anomaly` is any finite `M`, `e` is finite, at least 0 and less than 1. The method is
/// safeguarded [Newton steps](https://en.wikipedia.org/wiki/Newton%27s_method) on the stable residual of `crate::anomaly::mean_from_eccentric`.
///
/// # Usage
///
/// Solve elliptic Kepler motion when you need eccentric anomaly; use
/// [`true_from_mean`] when you need the orbital angle instead.
/// `mean_anomaly` is any finite angle in radians, and dimensionless `e` is finite
/// with `0 <= e < 1`. The output is in radians and preserves complete turns.
/// Do not pass degrees or use this elliptic solver for `e = 1`.
///
/// # Precision and provenance
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/kepler.yaml`; no text source read); locator: missing.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"mean_anomaly"` or `"e"` for an input outside its domain;
/// [`Error::NoConvergence`] after 100 steps; [`Error::NoValue`] for a result that is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::eccentric_from_mean;
/// let e = 0.5;
/// let eccentric = eccentric_from_mean(1.0_f64, e).unwrap();
/// assert!((eccentric - e * eccentric.sin() - 1.0).abs() <= 64.0 * f64::EPSILON);
/// ```
///
/// # See also
///
/// [`mean_from_eccentric`] is the inverse; [`true_from_mean`] returns true anomaly;
/// [`hyperbolic_from_mean`] solves the hyperbolic equation.
///
/// # References
///
/// - Vallado (2013), Fundamentals of Astrodynamics and Applications, locator missing; role: algorithm; read: none.
/// - Method: `docs/methods/kepler.md#eccentric_from_mean`.
/// - Gap: no source was read and no full derivation is written; Vallado 2013 is named with locator missing.
pub fn eccentric_from_mean<T: Float>(mean_anomaly: T, e: T) -> Result<T, Error> {
    check_finite("mean_anomaly", mean_anomaly)?;
    check_elliptic_e(e)?;
    if e == T::ZERO {
        return value(mean_anomaly);
    }
    let turns = (mean_anomaly / T::TAU).round();
    let m = mean_anomaly - turns * T::TAU;
    let am = m.abs();
    let root = if am == T::ZERO {
        T::ZERO
    } else if am >= T::PI {
        T::PI
    } else {
        let resid = |x: T| mean_from_eccentric(x, e).map_or(T::MAX, |v| v - am);
        let mut hi = (am + e).min(T::PI);
        let mut lo = am;
        let c = (small::<T>(6) * am).cbrt();
        if c < hi {
            if resid(c) >= T::ZERO {
                hi = c;
            } else if c > lo {
                lo = c;
            }
        }
        let half_sin = |x: T| (x * T::HALF).sin();
        newton(lo, hi, resid, |x| {
            (T::ONE - e) + T::TWO * e * half_sin(x) * half_sin(x)
        })?
    };
    value(root.copysign(m) + turns * T::TAU)
}

/// The hyperbolic anomaly `H` from the mean anomaly: the root of `e sinh H - H = M`.
/// Use it to solve for position from time.
///
/// `mean_anomaly` is any finite `M`, `e` is finite and greater than 1. The result is odd in
/// `M`. The method is safeguarded [Newton steps](https://en.wikipedia.org/wiki/Newton%27s_method) on the stable residual of
/// `crate::anomaly::mean_from_hyperbolic`.
///
/// # Usage
///
/// Solve hyperbolic Kepler motion when you need `H`; use [`true_from_mean`]
/// for the true anomaly, or [`eccentric_from_mean`] for an ellipse.
/// `mean_anomaly` is any finite, dimensionless hyperbolic mean anomaly;
/// `e` is finite and greater than 1. The output `H` is dimensionless.
/// Do not wrap the mean anomaly into one revolution or pass `e = 1`.
///
/// # Precision and provenance
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/kepler.yaml`; no text source read); locator: missing.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"mean_anomaly"` or `"e"` for an input outside its domain;
/// [`Error::NoConvergence`] after 100 steps; [`Error::NoValue`] for a result that is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::hyperbolic_from_mean;
/// let e = 2.0;
/// let h = hyperbolic_from_mean(1.0_f64, e).unwrap();
/// assert!((e * h.sinh() - h - 1.0).abs() <= 64.0 * f64::EPSILON);
/// ```
///
/// # See also
///
/// [`mean_from_hyperbolic`] is the inverse; [`true_from_mean`] returns true anomaly;
/// [`eccentric_from_mean`] solves the elliptic equation.
///
/// # References
///
/// - Vallado (2013), Fundamentals of Astrodynamics and Applications, locator missing; role: algorithm; read: none.
/// - Method: `docs/methods/kepler.md#hyperbolic_from_mean`.
/// - Gap: no source was read and no full derivation is written; Vallado 2013 is named with locator missing.
pub fn hyperbolic_from_mean<T: Float>(mean_anomaly: T, e: T) -> Result<T, Error> {
    check_finite("mean_anomaly", mean_anomaly)?;
    check_hyperbolic_e(e)?;
    let am = mean_anomaly.abs();
    if am == T::ZERO {
        return value(mean_anomaly);
    }
    let resid = |x: T| mean_from_hyperbolic(x, e).map_or(T::MAX, |v| v - am);
    let lo = (am / e).asinh();
    let mut hi = (am / (e - T::ONE)).min((small::<T>(6) * am / e).cbrt());
    let b = (T::TWO * am / e).asinh();
    if b < hi && resid(b) >= T::ZERO {
        hi = b;
    }
    let root = newton(lo, hi, resid, |x| {
        let s = (x * T::HALF).sinh();
        (e - T::ONE) + T::TWO * e * s * s
    })?;
    value(root.copysign(mean_anomaly))
}

/// The true anomaly of a parabola from the parabolic mean anomaly `M = D + D^3 / 3`,
/// `D = tan(nu / 2)` ([Barker's equation](https://en.wikipedia.org/wiki/Parabolic_trajectory#Barker%27s_equation)).
/// Use it when you know the parabolic time coordinate.
///
/// `mean_anomaly` is any finite `M`. The real root of the cubic is
/// `D = 2 sinh(asinh(3 M / 2) / 3)`, and the result is `2 atan(D)`.
///
/// # Usage
///
/// Solve [Barker's equation](https://en.wikipedia.org/wiki/Parabolic_trajectory#Barker%27s_equation) for a parabolic orbit; use [`true_from_mean`]
/// when the eccentricity may describe another conic.
/// `mean_anomaly` is finite and dimensionless: `M = sqrt(mu / (2 q^3)) (t - tp)`,
/// where `q` is periapsis radius, `tp` is periapsis time, and `mu` has units `L^3/t^2`.
/// The result is in radians. Do not substitute an elliptic mean angle for [Barker](https://en.wikipedia.org/wiki/Parabolic_trajectory#Barker%27s_equation)'s `M`.
///
/// # Precision and provenance
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/kepler.yaml`; no text source read); locator: missing.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"mean_anomaly"` for a value that is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::true_from_parabolic_mean;
/// let nu = true_from_parabolic_mean(4.0_f64 / 3.0).unwrap();
/// assert!((nu - core::f64::consts::FRAC_PI_2).abs() <= 64.0 * f64::EPSILON);
/// ```
///
/// # See also
///
/// [`parabolic_mean_from_true`] is the inverse; [`true_from_mean`] handles any conic.
///
/// # References
///
/// - Vallado (2013), Fundamentals of Astrodynamics and Applications, locator missing; role: see-also; read: none.
/// - Method: `docs/methods/kepler.md#true_from_parabolic_mean`.
/// - Status: complete.
pub fn true_from_parabolic_mean<T: Float>(mean_anomaly: T) -> Result<T, Error> {
    check_finite("mean_anomaly", mean_anomaly)?;
    let d = T::TWO * ((small::<T>(3) * mean_anomaly * T::HALF).asinh() / small::<T>(3)).sinh();
    value(T::TWO * d.atan())
}

/// The parabolic mean anomaly `M = D (1 + D^2 / 3)`, `D = tan(nu / 2)`, from the true anomaly.
/// Use it to connect a location to time.
///
/// `true_anomaly` is finite with `|nu| < pi` for the real pi. Thus `f64::PI` is inside the
/// domain, while `f32::PI` is outside it.
///
/// # Usage
///
/// Convert a parabolic orbital angle to [Barker](https://en.wikipedia.org/wiki/Parabolic_trajectory#Barker%27s_equation)'s dimensionless mean anomaly;
/// use [`true_from_parabolic_mean`] for the inverse conversion.
/// `true_anomaly` is finite, in radians, with `|nu| < pi` for the real pi.
/// `f64::consts::PI` is inside that bound; `f32::consts::PI` is outside it.
/// Do not pass degrees or the parabolic asymptote; near it the result can overflow.
///
/// # Precision and provenance
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/kepler.yaml`; no text source read); locator: missing.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"true_anomaly"` for a value that is not finite; [`Error::NoValue`]
/// for `|nu| >= pi` and for an overflow.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::parabolic_mean_from_true;
/// let mean = parabolic_mean_from_true(core::f64::consts::FRAC_PI_2).unwrap();
/// assert!((mean - 4.0 / 3.0).abs() <= 64.0 * f64::EPSILON);
/// ```
///
/// # See also
///
/// [`true_from_parabolic_mean`] is the inverse; [`crate::mean_from_eccentric`]
/// converts eccentric anomaly for an ellipse.
///
/// # References
///
/// - Vallado (2013), Fundamentals of Astrodynamics and Applications, locator missing; role: see-also; read: none.
/// - Method: `docs/methods/kepler.md#parabolic_mean_from_true`.
/// - Status: complete.
pub fn parabolic_mean_from_true<T: Float>(true_anomaly: T) -> Result<T, Error> {
    check_finite("true_anomaly", true_anomaly)?;
    let a = true_anomaly.abs();
    if a > T::PI {
        return Err(Error::NoValue {
            reason: "the parabola has no point at |true anomaly| >= pi",
        });
    }
    let d = (a * T::HALF).tan();
    if !d.is_finite() || d < T::ZERO {
        return Err(Error::NoValue {
            reason: "the parabola has no point at |true anomaly| >= pi",
        });
    }
    value((d * (T::ONE + d * d / small::<T>(3))).copysign(true_anomaly))
}

/// The true anomaly from the mean anomaly for any conic, chosen by `e`.
/// Use it when the path can be closed or open.
///
/// `e < 1` uses [`eccentric_from_mean`], `e == 1` uses [`true_from_parabolic_mean`] (`M` is the
/// parabolic mean anomaly), `e > 1` uses [`hyperbolic_from_mean`]. `e` is finite and at least 0.
///
/// # Usage
///
/// Get the orbital angle directly for any conic; use [`eccentric_from_mean`]
/// or [`hyperbolic_from_mean`] when you need the intermediate anomaly.
/// `mean_anomaly` is finite; `e` is finite, dimensionless and at least 0.
/// For `e < 1`, `M` is in radians and complete turns are preserved; for `e > 1`,
/// `M` is the dimensionless hyperbolic mean anomaly. The output is in radians.
/// At `e = 1`, supply [Barker](https://en.wikipedia.org/wiki/Parabolic_trajectory#Barker%27s_equation)'s `M = D + D^3 / 3`, not an elliptic mean angle.
///
/// # Precision and provenance
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/kepler.yaml`; no text source read); locator: missing.
///
/// # Errors
///
/// [`Error::InvalidInput`] for non-finite `mean_anomaly`, or non-finite or negative `e`.
/// [`Error::NoConvergence`] if the elliptic or hyperbolic solver reaches 100 steps;
/// [`Error::NoValue`] if a solver or anomaly conversion produces a non-finite result.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::true_from_mean;
/// // On a circular orbit the true and mean angles are identical.
/// let nu = true_from_mean(core::f64::consts::FRAC_PI_2, 0.0).unwrap();
/// assert_eq!(nu, core::f64::consts::FRAC_PI_2);
/// ```
///
/// # See also
///
/// [`eccentric_from_mean`] returns elliptic eccentric anomaly;
/// [`hyperbolic_from_mean`] returns hyperbolic anomaly;
/// [`true_from_parabolic_mean`] accepts [Barker](https://en.wikipedia.org/wiki/Parabolic_trajectory#Barker%27s_equation)'s mean anomaly.
///
/// # References
///
/// - Vallado (2013), Fundamentals of Astrodynamics and Applications, locator missing; role: algorithm; read: none.
/// - Method: `docs/methods/kepler.md#true_from_mean`.
/// - Gap: no source was read and no full derivation is written; Vallado 2013 is named with locator missing.
pub fn true_from_mean<T: Float>(mean_anomaly: T, e: T) -> Result<T, Error> {
    check_finite("mean_anomaly", mean_anomaly)?;
    if !(e.is_finite() && e >= T::ZERO) {
        return Err(invalid("e", "must be finite and at least 0"));
    }
    if e < T::ONE {
        true_from_eccentric(eccentric_from_mean(mean_anomaly, e)?, e)
    } else if e == T::ONE {
        true_from_parabolic_mean(mean_anomaly)
    } else {
        true_from_hyperbolic(hyperbolic_from_mean(mean_anomaly, e)?, e)
    }
}

/// Checks `p`, `e` and `mu` of a conic (names `"p"`, `"e"`, `"mu"`).
fn check_conic<T: Float>(p: T, e: T, mu: T) -> Result<(), Error> {
    if !(p.is_finite() && p > T::ZERO) {
        return Err(invalid("p", "must be finite and positive"));
    }
    if !(e.is_finite() && e >= T::ZERO) {
        return Err(invalid("e", "must be finite and at least 0"));
    }
    if !(mu.is_finite() && mu > T::ZERO) {
        return Err(invalid("mu", "must be finite and positive"));
    }
    Ok(())
}

/// The mean anomaly at the true anomaly `nu` and the mean motion of the conic `(p, e)`.
fn mean_and_motion<T: Float>(p: T, e: T, nu: T, mu: T) -> Result<(T, T), Error> {
    let p3 = p * p * p;
    if e < T::ONE {
        let q = (T::ONE - e) * (T::ONE + e);
        let mean = mean_from_eccentric(eccentric_from_true(nu, e)?, e)?;
        Ok((mean, value((mu * q * q * q / p3).sqrt())?))
    } else if e == T::ONE {
        let n = T::TWO * (mu / p3).sqrt();
        Ok((parabolic_mean_from_true(nu)?, value(n)?))
    } else {
        let q = (e - T::ONE) * (e + T::ONE);
        let mean = mean_from_hyperbolic(hyperbolic_from_true(nu, e)?, e)?;
        Ok((mean, value((mu * q * q * q / p3).sqrt())?))
    }
}

/// The time from periapsis to the true anomaly `nu` on a conic with `e` near 1 but not 1.
///
/// The angular momentum gives `dt/dnu = sqrt(p^3 / mu) / (1 + e cos nu)^2`. With
/// `D = tan(nu / 2)`, `a = 1 + e` and `b = 1 - e` this is
/// `dt/dD = sqrt(p^3 / mu) 2 (1 + D^2) / (a + b D^2)^2`. With `beta = b / a` and the
/// binomial series of `(1 + beta D^2)^-2` the integral from 0 to `D` is
/// `sqrt(p^3 / mu) (2 / a^2) sum_k (k + 1) (-beta)^k (D^(2k+1) / (2k+1) + D^(2k+3) / (2k+3))`.
/// The `k = 0` term is [Barker's equation](https://en.wikipedia.org/wiki/Parabolic_trajectory#Barker%27s_equation). The series has no cancellation of the kind in
/// `(E - e sin E) / n` with a small `n`; it is used when `0 < |b| <= 1/64` and
/// `|beta| D^2 <= 1/16`, else `None`. For an ellipse the result is the time modulo the period.
fn near_parabolic_time<T: Float>(p: T, e: T, nu: T, mu: T) -> Option<T> {
    let b = T::ONE - e;
    if b == T::ZERO || b.abs() > T::ONE / small::<T>(64) {
        return None;
    }
    let a = T::ONE + e;
    let beta = b / a;
    let d = (nu * T::HALF).tan();
    let x = d * d;
    let g = -beta * x;
    if !g.is_finite() || g.abs() > T::ONE / small::<T>(16) {
        return None;
    }
    let mut sum = T::ZERO;
    let mut power = d;
    for k in 0..MAX_STEPS {
        let kk = T::from(u16::try_from(k).ok()?);
        let one = small::<T>(1);
        let term =
            (kk + one) * power * (one / (T::TWO * kk + one) + x / (T::TWO * kk + small::<T>(3)));
        let next = sum + term;
        if next == sum {
            break;
        }
        sum = next;
        power = power * g;
    }
    let t = (p * p * p / mu).sqrt() * (T::TWO / (a * a)) * sum;
    t.is_finite().then_some(t)
}

/// The time of flight on a conic from the true anomaly `nu1` to the true anomaly `nu2`.
/// Use it to schedule arrival at a chosen location.
///
/// `p` is the semi-latus rectum and `mu` the gravitational parameter, both positive; `e` is the
/// eccentricity, finite and at least 0. Angles are in radians. The mean anomaly of each end
/// comes from the anomaly conversions, and the time is the difference over the mean motion
/// `n`: `sqrt(mu (1 - e^2)^3 / p^3)` (ellipse), `2 sqrt(mu / p^3)` (parabola, [Barker](https://en.wikipedia.org/wiki/Parabolic_trajectory#Barker%27s_equation)'s mean
/// anomaly) or `sqrt(mu (e^2 - 1)^3 / p^3)` (hyperbola).
///
/// # Usage
///
/// For an ellipse the result is moved into `[0, period)`: the time to go forward from `nu1` to
/// `nu2`. For a parabola or a hyperbola the result may be negative (`nu2` before `nu1`).
/// Use [`true_at_time`] for the inverse.
///
/// # Precision and provenance
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/time_of_flight.yaml`; no text source read); locator: missing.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `p` or `mu` not finite and positive, `e` not finite or
/// negative, or a non-finite angle. [`Error::NoValue`] for an angle at or beyond the
/// asymptote of a parabola or a hyperbola, or a non-finite result.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::kepler::time_of_flight;
/// // A circle: a quarter turn takes a quarter of the period 2 pi sqrt(p^3 / mu).
/// let t = time_of_flight(1.0_f64, 0.0, 0.0, core::f64::consts::FRAC_PI_2, 1.0).unwrap();
/// assert!((t - core::f64::consts::FRAC_PI_2).abs() <= 64.0 * f64::EPSILON);
/// ```
///
/// # See also
///
/// [`true_at_time`] is the inverse; [`true_from_mean`] solves [Kepler's equation](https://en.wikipedia.org/wiki/Kepler%27s_equation).
///
/// # References
///
/// - Vallado (2013), Fundamentals of Astrodynamics and Applications, locator missing; role: formula; read: none.
/// - Method: `docs/methods/kepler.md#time_of_flight`.
/// - Gap: no source was read and no full derivation is written; Vallado 2013 is named with locator missing.
pub fn time_of_flight<T: Float>(p: T, e: T, nu1: T, nu2: T, mu: T) -> Result<T, Error> {
    check_conic(p, e, mu)?;
    check_finite("nu1", nu1)?;
    check_finite("nu2", nu2)?;
    let (m1, n) = mean_and_motion(p, e, nu1, mu)?;
    let (m2, _) = mean_and_motion(p, e, nu2, mu)?;
    let t = match (
        near_parabolic_time(p, e, nu1, mu),
        near_parabolic_time(p, e, nu2, mu),
    ) {
        (Some(t1), Some(t2)) => t2 - t1,
        _ => (m2 - m1) / n,
    };
    if e < T::ONE {
        let period = T::TAU / n;
        let r = t - period * (t / period).round();
        value(if r < T::ZERO { r + period } else { r })
    } else {
        value(t)
    }
}

/// The true anomaly after the time `dt` on a conic that starts at the true anomaly `nu0`.
/// Use it when you know its path and starting direction.
///
/// `p`, `e`, `mu` and the angle are as for [`time_of_flight`]; `dt` is finite and may be
/// negative. The mean anomaly `M0 + n dt` goes to [`true_from_mean`]. The result is in radians,
/// wrapped to `(-pi, pi]`.
///
/// # Usage
///
/// Use it to propagate a position on a conic in time without a state vector. Several periods
/// in `dt` are fine for an ellipse.
///
/// # Precision and provenance
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/time_of_flight.yaml`; no text source read); locator: missing.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `p` or `mu` not finite and positive, `e` not finite or
/// negative, or a non-finite `nu0` or `dt`. [`Error::NoValue`] for `nu0` at or beyond the
/// asymptote, a parabola time that gives no point, or a non-finite result.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::kepler::true_at_time;
/// // A circle: after a quarter of the period the angle is pi/2.
/// let nu = true_at_time(1.0_f64, 0.0, 0.0, core::f64::consts::FRAC_PI_2, 1.0).unwrap();
/// assert!((nu - core::f64::consts::FRAC_PI_2).abs() <= 64.0 * f64::EPSILON);
/// ```
///
/// # See also
///
/// [`time_of_flight`] is the inverse; [`true_from_mean`] converts the mean anomaly.
///
/// # References
///
/// - Vallado (2013), Fundamentals of Astrodynamics and Applications, locator missing; role: formula; read: none.
/// - Method: `docs/methods/kepler.md#true_at_time`.
/// - Gap: no source was read and no full derivation is written; Vallado 2013 is named with locator missing.
pub fn true_at_time<T: Float>(p: T, e: T, nu0: T, dt: T, mu: T) -> Result<T, Error> {
    check_conic(p, e, mu)?;
    check_finite("nu0", nu0)?;
    check_finite("dt", dt)?;
    let (m0, n) = mean_and_motion(p, e, nu0, mu)?;
    let nu = true_from_mean(m0 + n * dt, e)?;
    let wrapped = nu - T::TAU * (nu / T::TAU).round();
    value(if wrapped <= -T::PI {
        wrapped + T::TAU
    } else {
        wrapped
    })
}

#[cfg(test)]
mod tests {
    use super::newton;
    use crate::error::Error;
    use core::cell::Cell;

    /// Runs `newton` on `f(x) = x - root` (derivative 1) and returns the result, the number of
    /// evaluations and the bits of the first three points where `f` was evaluated.
    fn run(lo: f64, hi: f64, root: f64) -> (Result<f64, Error>, usize, [u64; 3]) {
        let count = Cell::new(0_usize);
        let seen = Cell::new([0_u64; 3]);
        let result = newton(
            lo,
            hi,
            |x| {
                let mut points = seen.get();
                if let Some(slot) = points.get_mut(count.get()) {
                    *slot = x.to_bits();
                }
                seen.set(points);
                count.set(count.get() + 1);
                x - root
            },
            |_| 1.0,
        );
        (result, count.get(), seen.get())
    }

    #[test]
    fn newton_step_inside_the_bracket_is_taken_and_ends_on_a_zero() {
        let (result, count, seen) = run(0.0, 3.0, 1.0);
        assert_eq!(result.map(f64::to_bits), Ok(1.0_f64.to_bits()));
        assert_eq!(count, 2);
        assert_eq!(seen, [3.0_f64.to_bits(), 1.0_f64.to_bits(), 0]);
    }

    #[test]
    fn newton_step_above_the_bracket_becomes_the_midpoint() {
        // `f < 0` at `hi`: the bracket is `[hi, hi]`, the step goes to 5 and is replaced by 3.
        let (result, count, _) = run(0.0, 3.0, 5.0);
        assert_eq!(result.map(f64::to_bits), Ok(3.0_f64.to_bits()));
        assert_eq!(count, 1);
    }

    #[test]
    fn newton_step_below_the_bracket_becomes_the_midpoint() {
        // The step goes to 1, below `lo = 1.5`: midpoints 2.75 and 2.125 follow.
        let (result, _, seen) = run(1.5, 4.0, 1.0);
        assert_eq!(seen, [4.0_f64, 2.75, 2.125].map(f64::to_bits));
        let Ok(value) = result else {
            panic!("no result");
        };
        assert!((value - 1.5).abs() <= 1e-12, "value {value}");
    }
}

#[cfg(test)]
mod boundary_tests {
    use super::near_parabolic_time;

    #[test]
    fn series_ratio_of_exactly_one_sixteenth_is_accepted() {
        // Inputs for which `|beta| D^2` rounds to exactly 1/16 in `f32`.
        for (j, bits) in [(9_u16, 1_075_864_800_u32), (21, 1_076_157_899)] {
            let e = 1.0_f32 - f32::from(64 - j) / 4096.0;
            let nu = f32::from_bits(bits);
            assert!(near_parabolic_time(1.0, e, nu, 1.0).is_some(), "{j}");
            let above = f32::from_bits(bits + 8);
            assert!(near_parabolic_time(1.0, e, above, 1.0).is_none(), "{j}");
        }
    }
}
