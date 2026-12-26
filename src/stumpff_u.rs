//! The uncertain forms (`_u` and `_propagate`) of [`crate::stumpff`].
//!
//! The value is the plain result, bit for bit. For `|psi| <= 1` the derivative is the derivative of
//! the same 13-term series as the plain code; elsewhere it is `(c(n-1) - n c(n)) / (2 psi)` with
//! `c1 = sin(s) / s` (or `sinh(s) / s` for a negative argument) and `s = sqrt(|psi|)`.

use crate::dual::finish;
use crate::float::Float;
use crate::stumpff::{stumpff_c2, stumpff_c3};
use crate::uncertain::{
    Measured, Propagated, Uncertain, UncertainError, check_correlation, check_std_devs, near,
    warn_if,
};

/// Derivative of the series `sum_k (-psi)^k / (n + 2k)!` through `k = 12`, for `n` = 2 or 3.
fn series_derivative<T: Float>(psi: T, n: u16) -> T {
    let mut fact = if n == 2 { T::TWO } else { T::from(6) };
    let mut m = T::from(n);
    let mut power = T::ONE;
    let mut k = T::ZERO;
    let mut sign = T::ONE;
    let mut sum = T::ZERO;
    for _ in 0..12 {
        m = m + T::ONE;
        fact = fact * m;
        m = m + T::ONE;
        fact = fact * m;
        k = k + T::ONE;
        sign = -sign;
        sum = sum + sign * k * power / fact;
        power = power * psi;
    }
    sum
}

/// `c1 = sin(s)/s` or `sinh(s)/s`.
fn c1<T: Float>(psi: T) -> T {
    let s = psi.abs().sqrt();
    if psi > T::ZERO {
        s.sin() / s
    } else {
        s.sinh() / s
    }
}

fn slope<T: Float>(psi: T, n: u16, plain: T, lower: T) -> T {
    if psi.abs() <= T::ONE {
        series_derivative(psi, n)
    } else {
        (lower - T::from(n) * plain) / (T::TWO * psi)
    }
}

fn limit<T: Float>(c3: bool) -> T {
    let f32_like = T::MANTISSA_DIGITS < 30;
    match (f32_like, c3) {
        (true, false) => -T::from(9700),
        (true, true) => -T::from(10700),
        (false, false) => -(T::from(5240) * T::from(100)),
        (false, true) => -(T::from(5330) * T::from(100)),
    }
}

fn core<T: Float>(
    psi: T,
    std: T,
    correlation: Option<&[[T; 1]; 1]>,
    mask: bool,
    c3: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    check_std_devs(&[std], &["psi"])?;
    if let Some(r) = correlation {
        check_correlation(r)?;
    }
    let plain = if c3 {
        stumpff_c3(psi)?
    } else {
        stumpff_c2(psi)?
    };
    let g = if c3 {
        slope(psi, 3, plain, stumpff_c2(psi)?)
    } else {
        slope(psi, 2, plain, c1(psi))
    };
    // Seam at |psi| = 1 (series / closed form): both sides agree to rounding, so the step is
    // below 1e-16 of the value and the result carries the warning only. Range: overflow limit.
    let w = near("psi", psi, std, Some(limit(c3)), None)
        .or(warn_if((psi.abs() - T::ONE).abs() <= T::TWO * std, "psi"));
    finish(plain, [g], &[std], &["psi"], correlation, mask, w).map_err(UncertainError::Unavailable)
}

/// [`stumpff_c2`] with a gradient and a standard deviation. Use it when you need the gradient too.
///
/// # Usage
///
/// Pass the value and the standard deviation of `psi`.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::stumpff::stumpff_c2_propagate;
/// let p = stumpff_c2_propagate([0.5_f64], [0.01], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`stumpff_c2`] is the plain call.
///
/// # References
///
/// - Same method as [`stumpff_c2`]; see its references.
/// - Status: complete.
pub fn stumpff_c2_propagate<T: Float>(
    values: [T; 1],
    std_dev: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [psi] = values;
    let [s] = std_dev;
    core(psi, s, correlation, false, false)
}

/// [`stumpff_c3`] with a gradient and a standard deviation. Use it when you need the gradient too.
///
/// # Usage
///
/// Pass the value and the standard deviation of `psi`.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::stumpff::stumpff_c3_propagate;
/// let p = stumpff_c3_propagate([2.5_f64], [0.01], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`stumpff_c3`] is the plain call.
///
/// # References
///
/// - Same method as [`stumpff_c3`]; see its references.
/// - Status: complete.
pub fn stumpff_c3_propagate<T: Float>(
    values: [T; 1],
    std_dev: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [psi] = values;
    let [s] = std_dev;
    core(psi, s, correlation, false, true)
}

/// [`stumpff_c2`] for a number with an uncertainty. Use it with one [`Measured`] input.
///
/// # Usage
///
/// Wrap each real input in `Measured`, in the order of [`stumpff_c2`]. Use `Measured::exact` for an exact input.
///
/// # Errors
///
/// As [`stumpff_c2_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::stumpff::stumpff_c2_u;
/// use ricemath_orbit::uncertain::Measured;
/// let r = stumpff_c2_u(Measured::new(0.5_f64, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`stumpff_c2`] is the plain call; [`stumpff_c2_propagate`] also gives the gradient.
///
/// # References
///
/// - Same method as [`stumpff_c2`]; see its references.
/// - Status: complete.
pub fn stumpff_c2_u<T: Float>(psi: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    core(psi.value(), psi.std_dev(), None, true, false).map(|p| p.output)
}

/// [`stumpff_c3`] for a number with an uncertainty. Use it with one [`Measured`] input.
///
/// # Usage
///
/// Wrap each real input in `Measured`, in the order of [`stumpff_c3`]. Use `Measured::exact` for an exact input.
///
/// # Errors
///
/// As [`stumpff_c3_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::stumpff::stumpff_c3_u;
/// use ricemath_orbit::uncertain::Measured;
/// let r = stumpff_c3_u(Measured::new(2.5_f64, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`stumpff_c3`] is the plain call; [`stumpff_c3_propagate`] also gives the gradient.
///
/// # References
///
/// - Same method as [`stumpff_c3`]; see its references.
/// - Status: complete.
pub fn stumpff_c3_u<T: Float>(psi: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    core(psi.value(), psi.std_dev(), None, true, true).map(|p| p.output)
}
