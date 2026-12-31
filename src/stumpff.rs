//! The [Stumpff functions](https://en.wikipedia.org/wiki/Stumpff_function) `c2` and `c3` of the universal-variable formulation of two-body motion.
//!
//! Row: seed. Spec: `spec/stumpff.yaml`. Fixture rows: `tests/fixtures/values.tsv` (and the
//! `_f32` twin), functions `stumpff_c2` and `stumpff_c3`.
//!
//! ```text
//! c2(psi) = sum_{k>=0} (-psi)^k / (2k + 2)!        c3(psi) = sum_{k>=0} (-psi)^k / (2k + 3)!
//! psi > 1,  s = sqrt(psi):   c2 = 2 (sin(s / 2) / s)^2          c3 = (s - sin s) / (psi s)
//! psi < -1, s = sqrt(-psi):  c2 = 2 (sinh(s / 2) / s)^2         c3 = (sinh s - s) / (-psi s)
//! |psi| <= 1:                the two series to k = 12, summed from k = 0
//! ```
//!
//! The textbook forms `(1 - cos s) / psi` and `(cosh s - 1) / (-psi)` cancel at a small `psi`;
//! the half-angle forms do not, and the series is exact near 0 (design point C8 of `PLAN.md`).
//! For `psi < -1`, when `sinh s` is not finite (`s` above about 710 in `f64`, 89 in `f32`),
//! `c3 = exp(s) / (2 s^3)` (the omitted part `s + exp(-s) / 2` is far below the rounding). This is
//! evaluated as `e * (e / (-psi s) / 2)` with `e = exp(s / 2)`, so no intermediate overflows while
//! the result is finite. The rounding error `d` of `s = sqrt(-psi)` is found exactly with a Dekker
//! product (`-psi - s^2` has no rounding) and the result is multiplied by `1 + d - d / s`.
//! A result above the largest value of the type is [`Error::NoValue`].

use crate::error::{Error, check_finite, value};
use crate::float::Float;

pub use crate::stumpff_u::{
    stumpff_c2_propagate, stumpff_c2_u, stumpff_c3_propagate, stumpff_c3_u,
};

/// `sum_{k=0..12} (-psi)^k / (2k + first)!` for `first` 2 or 3.
fn series<T: Float>(psi: T, first: u16) -> T {
    let mut fact = T::ONE;
    for j in 2..=first {
        fact = fact * T::from(j);
    }
    let mut term = T::ONE / fact;
    let mut sum = term;
    for k in 1_u16..=12 {
        let n = 2 * k + first;
        term = term * (-psi) / T::from((n - 1) * n);
        sum = sum + term;
    }
    sum
}

/// The [Stumpff function](https://en.wikipedia.org/wiki/Stumpff_function) `c2(psi) = (1 - cos(sqrt(psi))) / psi`, continued to `psi <= 0`
/// (`c2(0) = 1 / 2`, `(cosh(sqrt(-psi)) - 1) / (-psi)` for `psi < 0`).
/// Use it when you implement a universal-variable calculation.
///
/// `psi` is any finite value. Method in the module doc.
///
/// # Usage
///
/// Evaluate the dimensionless universal-variable coefficient `c2`; use
/// [`propagate`](crate::propagate()) when you need a complete propagated state.
/// `psi = alpha chi^2` is dimensionless and may be any finite value, including zero.
/// Do not replace the value at zero by a division by zero in the closed form.
/// Large negative inputs overflow: below about `-5.24e5` for `f64` or `-9.7e3`
/// for `f32`. Prefer `f64` when that larger negative range is needed.
///
/// # Precision and provenance
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/stumpff.yaml`; no text source read); locator: missing.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"psi"` when `psi` is not finite; [`Error::NoValue`] when the result
/// is above the largest value of the type (`psi` below about `-5.24e5` in `f64`, `-9.7e3` in
/// `f32`).
///
/// # Examples
///
/// ```
/// use ricemath_orbit::stumpff_c2;
/// // The parabolic universal-variable argument is zero.
/// assert_eq!(stumpff_c2(0.0_f64).unwrap(), 0.5);
/// ```
///
/// # See also
///
/// [`stumpff_c3`] is the companion coefficient; [`crate::universal_anomaly`] solves
/// for `chi`; [`propagate`](crate::propagate()) returns the propagated state.
///
/// # References
///
/// - Vallado (2013), Fundamentals of Astrodynamics and Applications, locator missing; role: see-also; read: none.
/// - Method: `docs/methods/stumpff.md#stumpff_c2`.
/// - Status: complete.
pub fn stumpff_c2<T: Float>(psi: T) -> Result<T, Error> {
    check_finite("psi", psi)?;
    if psi.abs() <= T::ONE {
        return value(series(psi, 2));
    }
    let s = psi.abs().sqrt();
    let h = if psi > T::ZERO {
        (s * T::HALF).sin() / s
    } else {
        (s * T::HALF).sinh() / s
    };
    value(T::TWO * h * h)
}

/// The [Stumpff function](https://en.wikipedia.org/wiki/Stumpff_function) `c3(psi) = (sqrt(psi) - sin(sqrt(psi))) / sqrt(psi)^3`, continued to
/// `psi <= 0` (`c3(0) = 1 / 6`, `(sinh(s) - s) / s^3` with `s = sqrt(-psi)` for `psi < 0`).
/// Use it when you implement a universal-variable calculation.
///
/// `psi` is any finite value. Method in the module doc.
///
/// # Usage
///
/// Evaluate the dimensionless universal-variable coefficient `c3`; use
/// [`propagate`](crate::propagate()) when you need a complete propagated state.
/// `psi = alpha chi^2` is dimensionless and may be any finite value, including zero.
/// Do not evaluate the closed form by division at zero; the function uses its limit.
/// Large negative inputs overflow sooner with `f32` than with `f64`;
/// prefer `f64` for a wider negative range, and handle overflow in either type.
///
/// # Precision and provenance
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/stumpff.yaml`; no text source read); locator: missing.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"psi"` when `psi` is not finite; [`Error::NoValue`] when the result
/// is above the largest value of the type (`psi` below about `-5.33e5` in `f64`, `-1.07e4` in
/// `f32`).
///
/// # Examples
///
/// ```
/// use ricemath_orbit::stumpff_c3;
/// // The parabolic universal-variable argument is zero.
/// assert_eq!(stumpff_c3(0.0_f64).unwrap(), 1.0 / 6.0);
/// ```
///
/// # See also
///
/// [`stumpff_c2`] is the companion coefficient; [`crate::universal_anomaly`] solves
/// for `chi`; [`propagate`](crate::propagate()) returns the propagated state.
///
/// # References
///
/// - Vallado (2013), Fundamentals of Astrodynamics and Applications, locator missing; role: see-also; read: none.
/// - Method: `docs/methods/stumpff.md#stumpff_c3`.
/// - Status: complete.
pub fn stumpff_c3<T: Float>(psi: T) -> Result<T, Error> {
    check_finite("psi", psi)?;
    if psi.abs() <= T::ONE {
        return value(series(psi, 3));
    }
    let s = psi.abs().sqrt();
    if psi > T::ZERO {
        return value((s - s.sin()) / (psi * s));
    }
    let sh = s.sinh();
    if sh.is_finite() {
        value((sh - s) / (-psi * s))
    } else {
        value(c3_large(-psi, s))
    }
}

/// `c3 = exp(s) / (2 s^3)` for `x = -psi` with `exp(s)` above the largest value of the type and
/// `s = sqrt(x)` rounded. Method in the module doc.
fn c3_large<T: Float>(x: T, s: T) -> T {
    // Veltkamp split constant 2^ceil(p / 2) + 1 for p mantissa digits.
    let mut split = T::ONE;
    for _ in 0..T::MANTISSA_DIGITS.div_ceil(2) {
        split = split * T::TWO;
    }
    split = split + T::ONE;
    let c = split * s;
    let hi = c - (c - s);
    let lo = s - hi;
    // Dekker: s * s = p + q exactly.
    let p = s * s;
    let q = ((hi * hi - p) + T::TWO * hi * lo) + lo * lo;
    // x - p is exact (Sterbenz), so d = sqrt(x) - s to first order.
    let d = ((x - p) - q) / (T::TWO * s);
    let e = (s * T::HALF).exp();
    let r = e * (e / (x * s) * T::HALF);
    r + r * (d - d / s)
}

#[rustfmt::skip]
#[path = "generated/stumpff.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{c3_large, series, stumpff_c2, stumpff_c3};
    use crate::error::Error;
    use crate::float::Float;

    #[test]
    fn c3_large_is_within_a_few_ulps_of_the_oracle() {
        // The oracle rows of the fixture file where sinh(s) overflows: sqrt(-psi) is not exact,
        // so the Dekker product s * s has a low part that the Veltkamp split must keep.
        let text = include_str!("../tests/fixtures/values.tsv");
        let mut rows = 0;
        for line in text.lines() {
            // No Vec: this module also builds in no_std mode, so read fields by index.
            let field = |i: usize| line.split('\t').nth(i);
            if field(0) != Some("stumpff_c3") || field(11).is_none_or(|v| v == "-") {
                continue;
            }
            let psi: f64 = field(2).unwrap().parse().unwrap();
            if psi >= 0.0 || Float::sinh(Float::sqrt(-psi)).is_finite() {
                continue;
            }
            let want: f64 = field(11).unwrap().parse().unwrap();
            let got = c3_large(-psi, Float::sqrt(-psi));
            assert!(near(got, want, 4.0), "psi {psi}: {got} vs {want}");
            rows += 1;
        }
        assert!(rows > 0, "no overflow row in the fixture");
    }

    fn near(a: f64, b: f64, k: f64) -> bool {
        Float::abs(a - b) <= k * f64::EPSILON * Float::abs(b)
    }

    #[test]
    fn values_at_zero_and_series_join() {
        assert_eq!(stumpff_c2(0.0_f64).map(f64::to_bits), Ok(0.5_f64.to_bits()));
        assert_eq!(stumpff_c2(0.0_f32).map(f32::to_bits), Ok(0.5_f32.to_bits()));
        assert!(near(stumpff_c3(0.0_f64).unwrap(), 1.0 / 6.0, 1.0));
        for psi in [1.0_f64, -1.0] {
            let s = Float::sqrt(Float::abs(psi));
            let (c2, c3) = if psi > 0.0 {
                ((1.0 - Float::cos(s)) / psi, (s - Float::sin(s)) / (psi * s))
            } else {
                (
                    (Float::cosh(s) - 1.0) / -psi,
                    (Float::sinh(s) - s) / (-psi * s),
                )
            };
            assert!(near(series(psi, 2), c2, 8.0), "{psi}");
            assert!(near(series(psi, 3), c3, 16.0), "{psi}");
        }
    }

    #[test]
    fn identity_and_large_negative_psi() {
        let (c2, c3) = (stumpff_c2(9.0_f64).unwrap(), stumpff_c3(9.0_f64).unwrap());
        assert!(near(c2, (1.0 - Float::cos(3.0_f64)) / 9.0, 8.0));
        assert!(near(c3, (3.0 - Float::sin(3.0_f64)) / 27.0, 8.0));
        let big = stumpff_c3(-715.0_f64 * 715.0).unwrap();
        assert!(big.is_finite() && big > 1e300);
        assert!(matches!(stumpff_c2(-1e7_f64), Err(Error::NoValue { .. })));
        assert!(matches!(stumpff_c3(-1e7_f32), Err(Error::NoValue { .. })));
        assert!(matches!(
            stumpff_c2(f64::INFINITY),
            Err(Error::InvalidInput { name: "psi", .. })
        ));
    }

    /// Above the `sinh` range `c3(-x) = exp(t) / (2 x t)` with `t = sqrt(x)`, so two values
    /// have the ratio `exp(t1 - t2) (x2 / x1)^(3/2)`, with `t1 - t2 = (x1 - x2) / (t1 + t2)`.
    #[test]
    fn c3_large_neighbours_have_the_exp_ratio() {
        let mut worst = 0.0_f64;
        for k in 0..40_u32 {
            let x2 = 506_000.0 + 613.37 * f64::from(k);
            let x1 = x2 + 517.0 + 0.193 * f64::from(k);
            let (t1, t2) = (Float::sqrt(x1), Float::sqrt(x2));
            let ratio = Float::exp((x1 - x2) / (t1 + t2)) * {
                let q = x2 / x1;
                q * Float::sqrt(q)
            };
            let got = stumpff_c3(-x1).unwrap() / stumpff_c3(-x2).unwrap();
            worst = Float::max(worst, Float::abs(got / ratio - 1.0) / f64::EPSILON);
        }
        assert!(worst <= 24.0, "{worst}");
    }

    /// `s` one step of `2^-10` away from `sqrt(x)`: the first-order correction keeps the value
    /// within `d^2` of the value with the rounded root.
    #[test]
    fn c3_large_corrects_a_shifted_root() {
        for x in [510_000.0_f64, 520_000.0, 530_000.0] {
            let s = Float::sqrt(x);
            let good = c3_large(x, s);
            for d in [1.0 / 1024.0, -1.0 / 1024.0] {
                let shifted = c3_large(x, s + d);
                assert!(Float::abs(shifted / good - 1.0) <= 1.2e-6, "{x} {d}");
            }
        }
    }
}
