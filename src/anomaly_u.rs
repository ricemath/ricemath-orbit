//! The uncertain forms (`_u` and `_propagate`) of the functions of [`crate::anomaly`].
//!
//! The value is the plain result, bit for bit. The gradient is the exact derivative of the
//! relation, written with the result of the plain call; no formula of a plain function changes.

use crate::anomaly::{
    eccentric_from_true, hyperbolic_from_true, mean_from_eccentric, mean_from_hyperbolic,
    true_from_eccentric, true_from_hyperbolic,
};
use crate::float::Float;
use crate::uncertain::{
    Measured, Propagated, Uncertain, UncertainError, Warning, assemble, check_correlation,
    check_std_devs, near, warn_if,
};

/// `sqrt(1 - e^2)` for an elliptic `e`.
fn q_ell<T: Float>(e: T) -> T {
    ((T::ONE - e) * (T::ONE + e)).sqrt()
}

/// `sqrt(e^2 - 1)` for a hyperbolic `e`.
fn q_hyp<T: Float>(e: T) -> T {
    ((e - T::ONE) * (e + T::ONE)).sqrt()
}

/// The warning for the elliptic `e` in `[0, 1)`.
fn ell_warning<T: Float>(e: T, s: T) -> Option<Warning> {
    near("e", e, s, Some(T::ZERO), Some(T::ONE))
}

/// The warning for the hyperbolic `e` in `(1, inf)`.
fn hyp_warning<T: Float>(e: T, s: T) -> Option<Warning> {
    warn_if(e - T::TWO * s <= T::ONE, "e")
}

/// Checks the standard deviations and the correlation matrix.
fn prepare<T: Float>(
    std_dev: &[T; 2],
    names: &[&'static str; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<(), UncertainError> {
    check_std_devs(std_dev, names)?;
    if let Some(r) = correlation {
        check_correlation(r)?;
    }
    Ok(())
}

/// Result type of the `_propagate` forms of this module.
type Prop<T> = Result<Propagated<T, 2>, UncertainError>;

/// [`true_from_eccentric`] with a gradient and a standard deviation. Use it when you need the gradient too.
///
/// `values` and `std_dev` are in the order of the plain call: `eccentric_anomaly`, `e`.
/// The gradient holds the partial derivative of each input, also of an exact one.
///
/// # Usage
///
/// Use this when the inputs carry a standard deviation and you need the full
/// gradient. Pass values and standard deviations in the order of [`true_from_eccentric`].
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] for a bad matrix, and
/// [`UncertainError::Plain`] when the plain call fails.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::anomaly::true_from_eccentric_propagate;
/// let p = true_from_eccentric_propagate([0.5_f64, 0.3], [0.01, 0.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`true_from_eccentric`] is the plain call; the `_u` form takes [`Measured`] arguments.
///
/// # References
///
/// - Same method as [`true_from_eccentric`]; see its references.
/// - Status: complete.
pub fn true_from_eccentric_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Prop<T> {
    prepare(&std_dev, &["eccentric_anomaly", "e"], correlation)?;
    let [x, e] = values;
    let [_, se] = std_dev;
    let v = true_from_eccentric(x, e)?;
    let (q, k) = (q_ell(e), T::ONE - e * x.cos());
    assemble(
        v,
        [q / k, x.sin() / (q * k)],
        &std_dev,
        correlation,
        ell_warning(e, se),
    )
}

/// [`eccentric_from_true`] with a gradient and a standard deviation. Use it when you need the gradient too.
///
/// # Usage
///
/// Use this when the inputs carry a standard deviation and you need the full
/// gradient. Pass values and standard deviations in the order of [`eccentric_from_true`].
///
/// # Errors
///
/// As [`true_from_eccentric_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::anomaly::eccentric_from_true_propagate;
/// let p = eccentric_from_true_propagate([0.5_f64, 0.3], [0.01, 0.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`eccentric_from_true`] is the plain call; the `_u` form takes [`Measured`] arguments.
///
/// # References
///
/// - Same method as [`eccentric_from_true`]; see its references.
/// - Status: complete.
pub fn eccentric_from_true_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Prop<T> {
    prepare(&std_dev, &["true_anomaly", "e"], correlation)?;
    let [nu, e] = values;
    let [_, se] = std_dev;
    let v = eccentric_from_true(nu, e)?;
    let q = q_ell(e);
    let k = T::ONE - e * v.cos();
    assemble(
        v,
        [k / q, -v.sin() / (q * q)],
        &std_dev,
        correlation,
        ell_warning(e, se),
    )
}

/// [`mean_from_eccentric`] with a gradient and a standard deviation. Use it when you need the gradient too.
///
/// # Usage
///
/// Use this when the inputs carry a standard deviation and you need the full
/// gradient. Pass values and standard deviations in the order of [`mean_from_eccentric`].
///
/// # Errors
///
/// As [`true_from_eccentric_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::anomaly::mean_from_eccentric_propagate;
/// let p = mean_from_eccentric_propagate([0.5_f64, 0.3], [0.01, 0.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`mean_from_eccentric`] is the plain call; the `_u` form takes [`Measured`] arguments.
///
/// # References
///
/// - Same method as [`mean_from_eccentric`]; see its references.
/// - Status: complete.
pub fn mean_from_eccentric_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Prop<T> {
    prepare(&std_dev, &["eccentric_anomaly", "e"], correlation)?;
    let [x, e] = values;
    let [_, se] = std_dev;
    let v = mean_from_eccentric(x, e)?;
    assemble(
        v,
        [T::ONE - e * x.cos(), -x.sin()],
        &std_dev,
        correlation,
        ell_warning(e, se),
    )
}

/// [`true_from_hyperbolic`] with a gradient and a standard deviation. Use it when you need the gradient too.
///
/// # Usage
///
/// Use this when the inputs carry a standard deviation and you need the full
/// gradient. Pass values and standard deviations in the order of [`true_from_hyperbolic`].
///
/// # Errors
///
/// As [`true_from_eccentric_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::anomaly::true_from_hyperbolic_propagate;
/// let p = true_from_hyperbolic_propagate([0.5_f64, 1.6], [0.01, 0.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`true_from_hyperbolic`] is the plain call; the `_u` form takes [`Measured`] arguments.
///
/// # References
///
/// - Same method as [`true_from_hyperbolic`]; see its references.
/// - Status: complete.
pub fn true_from_hyperbolic_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Prop<T> {
    prepare(&std_dev, &["hyperbolic_anomaly", "e"], correlation)?;
    let [h, e] = values;
    let [_, se] = std_dev;
    let v = true_from_hyperbolic(h, e)?;
    let (q, k) = (q_hyp(e), e * h.cosh() - T::ONE);
    assemble(
        v,
        [q / k, -h.sinh() / (q * k)],
        &std_dev,
        correlation,
        hyp_warning(e, se),
    )
}

/// [`hyperbolic_from_true`] with a gradient and a standard deviation. Use it when you need the gradient too.
///
/// The slope is infinite at the edge of the domain (the asymptote); a nominal point inside it
/// gives the result with the near-limit warning for `true_anomaly`.
///
/// # Usage
///
/// Use this when the inputs carry a standard deviation and you need the full
/// gradient. Pass values and standard deviations in the order of [`hyperbolic_from_true`].
///
/// # Errors
///
/// As [`true_from_eccentric_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::anomaly::hyperbolic_from_true_propagate;
/// let p = hyperbolic_from_true_propagate([0.5_f64, 1.6], [0.01, 0.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`hyperbolic_from_true`] is the plain call; the `_u` form takes [`Measured`] arguments.
///
/// # References
///
/// - Same method as [`hyperbolic_from_true`]; see its references.
/// - Status: complete.
pub fn hyperbolic_from_true_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Prop<T> {
    prepare(&std_dev, &["true_anomaly", "e"], correlation)?;
    let [nu, e] = values;
    let [snu, se] = std_dev;
    let v = hyperbolic_from_true(nu, e)?;
    let q = q_hyp(e);
    let k = e * v.cosh() - T::ONE;
    let edge = (-T::ONE / e).acos();
    let warning =
        warn_if(nu.abs() + T::TWO * snu >= edge, "true_anomaly").or_else(|| hyp_warning(e, se));
    assemble(
        v,
        [k / q, v.sinh() / (q * q)],
        &std_dev,
        correlation,
        warning,
    )
}

/// [`mean_from_hyperbolic`] with a gradient and a standard deviation. Use it when you need the gradient too.
///
/// # Usage
///
/// Use this when the inputs carry a standard deviation and you need the full
/// gradient. Pass values and standard deviations in the order of [`mean_from_hyperbolic`].
///
/// # Errors
///
/// As [`true_from_eccentric_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::anomaly::mean_from_hyperbolic_propagate;
/// let p = mean_from_hyperbolic_propagate([0.5_f64, 1.6], [0.01, 0.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`mean_from_hyperbolic`] is the plain call; the `_u` form takes [`Measured`] arguments.
///
/// # References
///
/// - Same method as [`mean_from_hyperbolic`]; see its references.
/// - Status: complete.
pub fn mean_from_hyperbolic_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Prop<T> {
    prepare(&std_dev, &["hyperbolic_anomaly", "e"], correlation)?;
    let [h, e] = values;
    let [_, se] = std_dev;
    let v = mean_from_hyperbolic(h, e)?;
    assemble(
        v,
        [e * h.cosh() - T::ONE, h.sinh()],
        &std_dev,
        correlation,
        hyp_warning(e, se),
    )
}

macro_rules! uncertain_form {
    ($(#[$doc:meta])* $name:ident, $prop:ident) => {
        $(#[$doc])*
        ///
        /// # Errors
        ///
        /// As the `_propagate` form: [`UncertainError::Plain`] when the plain call fails.
        pub fn $name<T: Float>(
            a: Measured<T>,
            e: Measured<T>,
        ) -> Result<Uncertain<T>, UncertainError> {
            $prop([a.value(), e.value()], [a.std_dev(), e.std_dev()], None).map(|p| p.output)
        }
    };
}

uncertain_form!(
    /// [`true_from_eccentric`] for numbers with an uncertainty.
    ///
    /// ```
    /// use ricemath_orbit::anomaly::true_from_eccentric_u;
    /// use ricemath_orbit::uncertain::Measured;
    /// let x = Measured::new(0.5_f64, 0.01).unwrap();
    /// let e = Measured::exact(0.3_f64);
    /// let nu = true_from_eccentric_u(x, e).unwrap();
    /// assert!(nu.std_dev > 0.0);
    /// ```
    true_from_eccentric_u,
    true_from_eccentric_propagate
);
uncertain_form!(
    /// [`eccentric_from_true`] for numbers with an uncertainty.
    ///
    /// ```
    /// use ricemath_orbit::anomaly::eccentric_from_true_u;
    /// use ricemath_orbit::uncertain::Measured;
    /// let nu = Measured::new(0.5_f64, 0.01).unwrap();
    /// let r = eccentric_from_true_u(nu, Measured::exact(0.3)).unwrap();
    /// assert!(r.std_dev > 0.0);
    /// ```
    eccentric_from_true_u,
    eccentric_from_true_propagate
);
uncertain_form!(
    /// [`mean_from_eccentric`] for numbers with an uncertainty.
    ///
    /// ```
    /// use ricemath_orbit::anomaly::mean_from_eccentric_u;
    /// use ricemath_orbit::uncertain::Measured;
    /// let x = Measured::new(0.5_f64, 0.01).unwrap();
    /// let r = mean_from_eccentric_u(x, Measured::exact(0.3)).unwrap();
    /// assert!(r.std_dev > 0.0);
    /// ```
    mean_from_eccentric_u,
    mean_from_eccentric_propagate
);
uncertain_form!(
    /// [`true_from_hyperbolic`] for numbers with an uncertainty.
    ///
    /// ```
    /// use ricemath_orbit::anomaly::true_from_hyperbolic_u;
    /// use ricemath_orbit::uncertain::Measured;
    /// let h = Measured::new(0.5_f64, 0.01).unwrap();
    /// let r = true_from_hyperbolic_u(h, Measured::exact(1.6)).unwrap();
    /// assert!(r.std_dev > 0.0);
    /// ```
    true_from_hyperbolic_u,
    true_from_hyperbolic_propagate
);
uncertain_form!(
    /// [`hyperbolic_from_true`] for numbers with an uncertainty.
    ///
    /// ```
    /// use ricemath_orbit::anomaly::hyperbolic_from_true_u;
    /// use ricemath_orbit::uncertain::Measured;
    /// let nu = Measured::new(0.5_f64, 0.01).unwrap();
    /// let r = hyperbolic_from_true_u(nu, Measured::exact(1.6)).unwrap();
    /// assert!(r.std_dev > 0.0);
    /// ```
    hyperbolic_from_true_u,
    hyperbolic_from_true_propagate
);
uncertain_form!(
    /// [`mean_from_hyperbolic`] for numbers with an uncertainty.
    ///
    /// ```
    /// use ricemath_orbit::anomaly::mean_from_hyperbolic_u;
    /// use ricemath_orbit::uncertain::Measured;
    /// let h = Measured::new(0.5_f64, 0.01).unwrap();
    /// let r = mean_from_hyperbolic_u(h, Measured::exact(1.6)).unwrap();
    /// assert!(r.std_dev > 0.0);
    /// ```
    mean_from_hyperbolic_u,
    mean_from_hyperbolic_propagate
);
