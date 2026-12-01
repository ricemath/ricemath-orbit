//! Conversions between the true, eccentric (or hyperbolic) and mean anomalies of an ellipse and
//! a hyperbola.
//!
//! Row: seed. Spec: `spec/anomaly.yaml`. Fixture rows: `tests/fixtures/values.tsv` (and the
//! `_f32` twin), the functions of the same names.
//!
//! Ellipse, `0 <= e < 1`, with `beta = e / (1 + sqrt(1 - e^2))`:
//!
//! ```text
//! nu = E + 2 atan2(beta sin E,  (1 - beta) + 2 beta sin^2(E / 2))     (true from eccentric)
//! E  = nu - 2 atan2(beta sin nu, (1 - beta) + 2 beta cos^2(nu / 2))   (eccentric from true)
//! M  = E - e sin E;  |E| <= 1:  M = (1 - e) E + e (E - sin E)        (mean from eccentric)
//! ```
//!
//! The two angle maps are continuous and rising on the whole real line: the result has the same
//! number of turns as the input (`nu - E` is in `(-pi, pi)`), so no reduction of the input is
//! needed. `1 - beta = ((1 - e) + sqrt((1 - e)(1 + e))) / (1 + sqrt((1 - e)(1 + e)))` has no
//! cancellation at `e` near 1. `E - sin E` for `|E| <= 1` is the series
//! `sum_{k=1..10} (-1)^(k+1) E^(2k+1) / (2k+1)!`, summed from its first term.
//!
//! Hyperbola, `e > 1`:
//!
//! ```text
//! nu = 2 atan2(sqrt(e + 1) tanh(H / 2), sqrt(e - 1))                   (true from hyperbolic)
//! H  = 2 atanh(x),  x = sqrt(e - 1) tan(nu / 2) / sqrt(e + 1)          (hyperbolic from true)
//! M  = e sinh H - H;  |H| <= 1:  M = (e - 1) H + e (sinh H - H)        (mean from hyperbolic)
//! ```
//!
//! `sinh H - H` for `|H| <= 1` is the series `sum_{k=1..10} H^(2k+1) / (2k+1)!`. The forms with
//! the series keep their relative accuracy where `M` is much smaller than `E` (or `H`): at `e`
//! near 1 and a small anomaly, the textbook forms `E - e sin E` and `e sinh H - H` cancel
//! (design point C8 of `PLAN.md`). The fixture bound holds the condition of `M` with respect to
//! `e`, which is as large as that cancellation, so the bound alone does not reject the textbook
//! forms; the unit tests of this module check the relative accuracy.

use crate::error::{Error, check_elliptic_e, check_finite, check_hyperbolic_e, no_value, value};
use crate::float::Float;

/// `(beta, 1 - beta)` with `beta = e / (1 + sqrt(1 - e^2))`, for `0 <= e < 1`.
fn beta<T: Float>(e: T) -> (T, T) {
    let one_minus_e = T::ONE - e;
    let s = (one_minus_e * (T::ONE + e)).sqrt();
    let d = T::ONE + s;
    (e / d, (one_minus_e + s) / d)
}

/// `x - sin x` (`sign = -1`) or `sinh x - x` (`sign = 1`) by the series of the module doc, for
/// `|x| <= 1`.
fn odd_tail<T: Float>(x: T, sign: T) -> T {
    let x2 = sign * x * x;
    let mut term = x * x * x / T::from(6);
    let mut sum = term;
    for k in 2_u16..=10 {
        term = term * x2 / T::from(2 * k * (2 * k + 1));
        sum = sum + term;
    }
    sum
}

/// The true anomaly of an ellipse from the eccentric anomaly.
///
/// `eccentric_anomaly` is any finite angle `E` (radians) and `e` the eccentricity, finite, at
/// least 0 and less than 1. The result `nu` has the same number of turns as `E`: it is the
/// angle with `tan(nu / 2) = sqrt((1 + e) / (1 - e)) tan(E / 2)` and `|nu - E| < pi`
/// (module doc).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"eccentric_anomaly"` or `"e"` for an input outside its domain.
///
/// # Example
///
/// ```
/// use ricemath_orbit::anomaly::true_from_eccentric;
/// // cos(nu) = (cos E - e) / (1 - e cos E) = -0.6 at E = pi / 2, e = 0.6.
/// let nu = true_from_eccentric(core::f64::consts::FRAC_PI_2, 0.6).unwrap();
/// assert!((nu - 2.214_297_435_588_181).abs() < 1e-15);
/// ```
pub fn true_from_eccentric<T: Float>(eccentric_anomaly: T, e: T) -> Result<T, Error> {
    check_finite("eccentric_anomaly", eccentric_anomaly)?;
    check_elliptic_e(e)?;
    let (b, one_minus_b) = beta(e);
    let half = (eccentric_anomaly * T::HALF).sin();
    let den = one_minus_b + T::TWO * b * half * half;
    value(eccentric_anomaly + T::TWO * (b * eccentric_anomaly.sin()).atan2(den))
}

/// The eccentric anomaly of an ellipse from the true anomaly.
///
/// `true_anomaly` is any finite angle `nu` (radians) and `e` as in [`true_from_eccentric`].
/// The result `E` has the same number of turns as `nu` (the inverse of
/// [`true_from_eccentric`]).
///
/// # Errors
///
/// [`Error::InvalidInput`] `"true_anomaly"` or `"e"` for an input outside its domain.
///
/// # Example
///
/// ```
/// use ricemath_orbit::anomaly::eccentric_from_true;
/// let e = eccentric_from_true(2.214_297_435_588_181_f64, 0.6).unwrap();
/// assert!((e - core::f64::consts::FRAC_PI_2).abs() < 1e-15);
/// ```
pub fn eccentric_from_true<T: Float>(true_anomaly: T, e: T) -> Result<T, Error> {
    check_finite("true_anomaly", true_anomaly)?;
    check_elliptic_e(e)?;
    let (b, one_minus_b) = beta(e);
    let half = (true_anomaly * T::HALF).cos();
    let den = one_minus_b + T::TWO * b * half * half;
    value(true_anomaly - T::TWO * (b * true_anomaly.sin()).atan2(den))
}

/// The mean anomaly of an ellipse from the eccentric anomaly (Kepler's equation).
///
/// `M = E - e sin E` for any finite `E` (no reduction: `M` has the same number of turns as
/// `E`), with the series form of the module doc for `|E| <= 1`. `e` as in
/// [`true_from_eccentric`].
///
/// # Errors
///
/// [`Error::InvalidInput`] `"eccentric_anomaly"` or `"e"` for an input outside its domain.
///
/// # Example
///
/// ```
/// use ricemath_orbit::anomaly::mean_from_eccentric;
/// let m = mean_from_eccentric(core::f64::consts::FRAC_PI_2, 0.6).unwrap();
/// assert!((m - (core::f64::consts::FRAC_PI_2 - 0.6)).abs() < 1e-15);
/// ```
pub fn mean_from_eccentric<T: Float>(eccentric_anomaly: T, e: T) -> Result<T, Error> {
    check_finite("eccentric_anomaly", eccentric_anomaly)?;
    check_elliptic_e(e)?;
    let big_e = eccentric_anomaly;
    if big_e.abs() <= T::ONE {
        value((T::ONE - e) * big_e + e * odd_tail(big_e, -T::ONE))
    } else {
        value(big_e - e * big_e.sin())
    }
}

/// The true anomaly of a hyperbola from the hyperbolic anomaly.
///
/// `hyperbolic_anomaly` is any finite `H` and `e` the eccentricity, finite and greater than 1.
/// The result is `2 atan2(sqrt(e + 1) tanh(H / 2), sqrt(e - 1))`, in the open interval between
/// the two asymptotes `-acos(-1 / e)` and `acos(-1 / e)`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"hyperbolic_anomaly"` or `"e"` for an input outside its domain.
///
/// # Example
///
/// ```
/// use ricemath_orbit::anomaly::true_from_hyperbolic;
/// // e = 2, nu = pi / 2: cosh H = (e + cos nu) / (1 + e cos nu) = 2.
/// let nu = true_from_hyperbolic(1.316_957_896_924_816_6_f64, 2.0).unwrap();
/// assert!((nu - core::f64::consts::FRAC_PI_2).abs() < 1e-15);
/// ```
pub fn true_from_hyperbolic<T: Float>(hyperbolic_anomaly: T, e: T) -> Result<T, Error> {
    check_finite("hyperbolic_anomaly", hyperbolic_anomaly)?;
    check_hyperbolic_e(e)?;
    let y = (e + T::ONE).sqrt() * (hyperbolic_anomaly * T::HALF).tanh();
    value(T::TWO * y.atan2((e - T::ONE).sqrt()))
}

/// The hyperbolic anomaly of a hyperbola from the true anomaly.
///
/// `true_anomaly` is a finite `nu` and `e` as in [`true_from_hyperbolic`]. The result is
/// `2 atanh(sqrt(e - 1) tan(nu / 2) / sqrt(e + 1))`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"true_anomaly"` or `"e"` for an input outside its domain;
/// [`Error::NoValue`] when `|nu|` is at least `pi`, or when the argument of `atanh` is at least
/// 1 in size (`nu` at or beyond an asymptote, `|nu| >= acos(-1 / e)`).
///
/// # Example
///
/// ```
/// use ricemath_orbit::anomaly::hyperbolic_from_true;
/// let h = hyperbolic_from_true(core::f64::consts::FRAC_PI_2, 2.0).unwrap();
/// assert!((h - 1.316_957_896_924_816_6).abs() < 1e-15);
/// assert!(hyperbolic_from_true(2.1_f64, 2.0).is_err()); // beyond acos(-1/2) = 2.094...
/// ```
pub fn hyperbolic_from_true<T: Float>(true_anomaly: T, e: T) -> Result<T, Error> {
    check_finite("true_anomaly", true_anomaly)?;
    check_hyperbolic_e(e)?;
    if true_anomaly.abs() >= T::PI {
        return Err(no_value("the true anomaly is at or beyond an asymptote"));
    }
    let x = (e - T::ONE).sqrt() * (true_anomaly * T::HALF).tan() / (e + T::ONE).sqrt();
    if x.abs() >= T::ONE {
        return Err(no_value("the true anomaly is at or beyond an asymptote"));
    }
    value(T::TWO * x.atanh())
}

/// The mean anomaly of a hyperbola from the hyperbolic anomaly (Kepler's equation of the
/// hyperbola).
///
/// `M = e sinh H - H`, with the series form of the module doc for `|H| <= 1`. Inputs as in
/// [`true_from_hyperbolic`].
///
/// # Errors
///
/// [`Error::InvalidInput`] `"hyperbolic_anomaly"` or `"e"` for an input outside its domain;
/// [`Error::NoValue`] when the result is above the largest value of the type.
///
/// # Example
///
/// ```
/// use ricemath_orbit::anomaly::mean_from_hyperbolic;
/// // e = 2, cosh H = 2: M = 2 sqrt(3) - H.
/// let m = mean_from_hyperbolic(1.316_957_896_924_816_6_f64, 2.0).unwrap();
/// assert!((m - 2.147_143_718_212_937_8).abs() < 1e-15);
/// ```
pub fn mean_from_hyperbolic<T: Float>(hyperbolic_anomaly: T, e: T) -> Result<T, Error> {
    check_finite("hyperbolic_anomaly", hyperbolic_anomaly)?;
    check_hyperbolic_e(e)?;
    let h = hyperbolic_anomaly;
    if h.abs() <= T::ONE {
        value((e - T::ONE) * h + e * odd_tail(h, T::ONE))
    } else {
        value(e * h.sinh() - h)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        eccentric_from_true, hyperbolic_from_true, mean_from_eccentric, mean_from_hyperbolic,
        odd_tail, true_from_eccentric, true_from_hyperbolic,
    };
    use crate::error::Error;
    use crate::float::Float;

    fn near(a: f64, b: f64, k: f64) -> bool {
        Float::abs(a - b) <= k * f64::EPSILON * Float::abs(b).max(1.0)
    }

    #[test]
    fn circle_is_the_identity() {
        for x in [-7.0_f64, -1.0, 0.0, 0.5, 3.0, 100.0] {
            assert_eq!(
                true_from_eccentric(x, 0.0).map(f64::to_bits),
                Ok(x.to_bits())
            );
            assert_eq!(
                eccentric_from_true(x, 0.0).map(f64::to_bits),
                Ok(x.to_bits())
            );
            assert_eq!(
                mean_from_eccentric(x, 0.0).map(f64::to_bits),
                Ok(x.to_bits())
            );
        }
    }

    #[test]
    fn round_trips_keep_the_turns() {
        for e in [0.1_f64, 0.5, 0.9, 0.999_999] {
            for x in [-20.0_f64, -3.0, -0.25, 0.0, 1e-9, 2.0, 3.1, 13.0] {
                let nu = true_from_eccentric(x, e).unwrap();
                assert!(Float::abs(nu - x) < core::f64::consts::PI);
                let back = eccentric_from_true(nu, e).unwrap();
                assert!(near(back, x, 1e6), "e={e} x={x} back={back}");
            }
        }
        for e in [1.000_001_f64, 1.5, 4.0] {
            for h in [-5.0_f64, -0.5, 0.0, 1e-8, 0.75, 3.0] {
                let nu = true_from_hyperbolic(h, e).unwrap();
                let back = hyperbolic_from_true(nu, e).unwrap();
                assert!(near(back, h, 1e8), "e={e} h={h} back={back}");
            }
        }
    }

    #[test]
    fn series_join_the_closed_forms() {
        let x = 1.0_f64;
        assert!(near(odd_tail(x, -1.0), x - Float::sin(x), 8.0));
        assert!(near(odd_tail(x, 1.0), Float::sinh(x) - x, 8.0));
        let below = mean_from_eccentric(1.0_f64, 0.7).unwrap();
        let above = mean_from_eccentric(1.0_f64 + f64::EPSILON, 0.7).unwrap();
        assert!(near(above, below, 8.0));
        let below = mean_from_hyperbolic(1.0_f64, 1.7).unwrap();
        let above = mean_from_hyperbolic(1.0_f64 + f64::EPSILON, 1.7).unwrap();
        assert!(near(above, below, 8.0));
    }

    #[test]
    fn relative_accuracy_near_the_parabola() {
        // e = 1 - 2^-30 is exact; every term of the reference is positive, so it has a small
        // relative error. The textbook form `E - e sin E` is off by about 4e-8 relative here.
        let e = 1.0_f64 - 1.0 / 1_073_741_824.0;
        let x = 1e-4_f64;
        let x3 = x * x * x;
        let tail = x3 / 6.0 - x3 * x * x / 120.0 + x3 * x3 * x / 5040.0;
        let reference = (1.0 - e) * x + e * tail;
        assert!(near(mean_from_eccentric(x, e).unwrap(), reference, 8.0));
        let eh = 1.0_f64 + 1.0 / 1_073_741_824.0;
        let tail_h = x3 / 6.0 + x3 * x * x / 120.0 + x3 * x3 * x / 5040.0;
        let reference_h = (eh - 1.0) * x + eh * tail_h;
        assert!(near(mean_from_hyperbolic(x, eh).unwrap(), reference_h, 8.0));
    }

    #[test]
    fn domains() {
        assert!(matches!(
            true_from_eccentric(1.0_f64, 1.0),
            Err(Error::InvalidInput { name: "e", .. })
        ));
        assert!(matches!(
            mean_from_eccentric(f32::NAN, 0.5),
            Err(Error::InvalidInput {
                name: "eccentric_anomaly",
                ..
            })
        ));
        assert!(matches!(
            true_from_hyperbolic(1.0_f64, 1.0),
            Err(Error::InvalidInput { name: "e", .. })
        ));
        assert!(matches!(
            hyperbolic_from_true(3.2_f64, 1.5),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            hyperbolic_from_true(2.31_f64, 1.5),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            mean_from_hyperbolic(800.0_f64, 1.5),
            Err(Error::NoValue { .. })
        ));
    }
}
