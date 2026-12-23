//! The uncertain forms (`_u` and `_propagate`) of the solvers of [`crate::kepler`].
//!
//! The value is the plain result, bit for bit. A solved root uses the implicit derivative of
//! the equation that is solved (never a derivative of the iteration loop).

use crate::float::Float;
use crate::kepler::{
    eccentric_from_mean, hyperbolic_from_mean, parabolic_mean_from_true, true_from_parabolic_mean,
};
use crate::uncertain::{
    Measured, Propagated, Uncertain, UncertainError, assemble, check_correlation, check_std_devs,
    near, warn_if,
};

/// Result type of the two-input `_propagate` forms.
type Prop2<T> = Result<Propagated<T, 2>, UncertainError>;
/// Result type of the one-input `_propagate` forms.
type Prop1<T> = Result<Propagated<T, 1>, UncertainError>;

/// Checks the standard deviations and the matrix of a `_propagate` call.
fn prepare<T: Float, const N: usize>(
    std_dev: &[T; N],
    names: &[&'static str; N],
    correlation: Option<&[[T; N]; N]>,
) -> Result<(), UncertainError> {
    check_std_devs(std_dev, names)?;
    if let Some(r) = correlation {
        check_correlation(r)?;
    }
    Ok(())
}

/// [`eccentric_from_mean`] with a gradient and a standard deviation. Use it when you need the gradient too.
///
/// The root of `M = E - e sin E` has the implicit derivatives `1 / (1 - e cos E)` and
/// `sin E / (1 - e cos E)`. The gradient holds the partial derivative of each input.
///
/// # Usage
///
/// Use this when the inputs carry a standard deviation and you need the full gradient. Pass
/// values and standard deviations in the order of [`eccentric_from_mean`].
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] for a bad matrix, and
/// [`UncertainError::Plain`] when the plain call fails.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::kepler::eccentric_from_mean_propagate;
/// let p = eccentric_from_mean_propagate([1.0_f64, 0.5], [0.01, 0.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`eccentric_from_mean`] is the plain call; the `_u` form takes `Measured` arguments.
pub fn eccentric_from_mean_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Prop2<T> {
    prepare(&std_dev, &["mean_anomaly", "e"], correlation)?;
    let [m, e] = values;
    let v = eccentric_from_mean(m, e)?;
    let k = T::ONE - e * v.cos();
    let warning = near("e", e, std_dev[1], Some(T::ZERO), Some(T::ONE));
    assemble(v, [T::ONE / k, v.sin() / k], &std_dev, correlation, warning)
}

/// [`hyperbolic_from_mean`] with a gradient and a standard deviation. Use it when you need the gradient too.
///
/// The root of `M = e sinh H - H` has the implicit derivatives `1 / (e cosh H - 1)` and
/// `-sinh H / (e cosh H - 1)`.
///
/// # Usage
///
/// Use this when the inputs carry a standard deviation and you need the full gradient. Pass
/// values and standard deviations in the order of [`hyperbolic_from_mean`].
///
/// # Errors
///
/// As [`eccentric_from_mean_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::kepler::hyperbolic_from_mean_propagate;
/// let p = hyperbolic_from_mean_propagate([1.0_f64, 2.0], [0.01, 0.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`hyperbolic_from_mean`] is the plain call; the `_u` form takes `Measured` arguments.
pub fn hyperbolic_from_mean_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Prop2<T> {
    prepare(&std_dev, &["mean_anomaly", "e"], correlation)?;
    let [m, e] = values;
    let v = hyperbolic_from_mean(m, e)?;
    let k = e * v.cosh() - T::ONE;
    let warning = warn_if(e - T::TWO * std_dev[1] <= T::ONE, "e");
    assemble(
        v,
        [T::ONE / k, -v.sinh() / k],
        &std_dev,
        correlation,
        warning,
    )
}

/// [`true_from_parabolic_mean`] with a gradient and a standard deviation. Use it when you need the gradient too.
///
/// With `D = tan(nu / 2)` and `M = D + D^3 / 3` the derivative is `2 / (1 + D^2)^2`.
///
/// # Usage
///
/// Use this when the input carries a standard deviation and you need the gradient.
///
/// # Errors
///
/// As [`eccentric_from_mean_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::kepler::true_from_parabolic_mean_propagate;
/// let p = true_from_parabolic_mean_propagate([1.0_f64], [0.01], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`true_from_parabolic_mean`] is the plain call; the `_u` form takes a `Measured` argument.
pub fn true_from_parabolic_mean_propagate<T: Float>(
    values: [T; 1],
    std_dev: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
) -> Prop1<T> {
    prepare(&std_dev, &["mean_anomaly"], correlation)?;
    let v = true_from_parabolic_mean(values[0])?;
    let d = (v.abs() * T::HALF).tan();
    let k = T::ONE + d * d;
    assemble(v, [T::TWO / (k * k)], &std_dev, correlation, None)
}

/// [`parabolic_mean_from_true`] with a gradient and a standard deviation. Use it when you need the gradient too.
///
/// The slope is infinite as `|nu|` reaches pi; a nominal point inside the range near it gives
/// the result with the near-limit warning.
///
/// # Usage
///
/// Use this when the input carries a standard deviation and you need the gradient.
///
/// # Errors
///
/// As [`eccentric_from_mean_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::kepler::parabolic_mean_from_true_propagate;
/// let p = parabolic_mean_from_true_propagate([1.0_f64], [0.01], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`parabolic_mean_from_true`] is the plain call; the `_u` form takes a `Measured` argument.
pub fn parabolic_mean_from_true_propagate<T: Float>(
    values: [T; 1],
    std_dev: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
) -> Prop1<T> {
    prepare(&std_dev, &["true_anomaly"], correlation)?;
    let nu = values[0];
    let v = parabolic_mean_from_true(nu)?;
    let d = (nu.abs() * T::HALF).tan();
    let k = T::ONE + d * d;
    let warning = warn_if(nu.abs() + T::TWO * std_dev[0] >= T::PI, "true_anomaly");
    assemble(v, [k * k * T::HALF], &std_dev, correlation, warning)
}

macro_rules! uncertain_form2 {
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

macro_rules! uncertain_form1 {
    ($(#[$doc:meta])* $name:ident, $prop:ident) => {
        $(#[$doc])*
        ///
        /// # Errors
        ///
        /// As the `_propagate` form: [`UncertainError::Plain`] when the plain call fails.
        pub fn $name<T: Float>(a: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
            $prop([a.value()], [a.std_dev()], None).map(|p| p.output)
        }
    };
}

uncertain_form2!(
    /// [`eccentric_from_mean`] for numbers with an uncertainty.
    ///
    /// ```
    /// use ricemath_orbit::kepler::eccentric_from_mean_u;
    /// use ricemath_orbit::uncertain::Measured;
    /// let m = Measured::new(1.0_f64, 0.01).unwrap();
    /// let r = eccentric_from_mean_u(m, Measured::exact(0.5)).unwrap();
    /// assert!(r.std_dev > 0.0);
    /// ```
    eccentric_from_mean_u,
    eccentric_from_mean_propagate
);
uncertain_form2!(
    /// [`hyperbolic_from_mean`] for numbers with an uncertainty.
    ///
    /// ```
    /// use ricemath_orbit::kepler::hyperbolic_from_mean_u;
    /// use ricemath_orbit::uncertain::Measured;
    /// let m = Measured::new(1.0_f64, 0.01).unwrap();
    /// let r = hyperbolic_from_mean_u(m, Measured::exact(2.0)).unwrap();
    /// assert!(r.std_dev > 0.0);
    /// ```
    hyperbolic_from_mean_u,
    hyperbolic_from_mean_propagate
);
uncertain_form1!(
    /// [`true_from_parabolic_mean`] for a number with an uncertainty.
    ///
    /// ```
    /// use ricemath_orbit::kepler::true_from_parabolic_mean_u;
    /// use ricemath_orbit::uncertain::Measured;
    /// let r = true_from_parabolic_mean_u(Measured::new(1.0_f64, 0.01).unwrap()).unwrap();
    /// assert!(r.std_dev > 0.0);
    /// ```
    true_from_parabolic_mean_u,
    true_from_parabolic_mean_propagate
);
uncertain_form1!(
    /// [`parabolic_mean_from_true`] for a number with an uncertainty.
    ///
    /// ```
    /// use ricemath_orbit::kepler::parabolic_mean_from_true_u;
    /// use ricemath_orbit::uncertain::Measured;
    /// let r = parabolic_mean_from_true_u(Measured::new(1.0_f64, 0.01).unwrap()).unwrap();
    /// assert!(r.std_dev > 0.0);
    /// ```
    parabolic_mean_from_true_u,
    parabolic_mean_from_true_propagate
);
