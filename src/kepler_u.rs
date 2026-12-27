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
///
/// # References
///
/// - Same method as [`eccentric_from_mean`]; see its references.
/// - Status: complete.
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
///
/// # References
///
/// - Same method as [`hyperbolic_from_mean`]; see its references.
/// - Status: complete.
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
///
/// # References
///
/// - Same method as [`true_from_parabolic_mean`]; see its references.
/// - Status: complete.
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
///
/// # References
///
/// - Same method as [`parabolic_mean_from_true`]; see its references.
/// - Status: complete.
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

// ---- true_from_mean, time_of_flight, true_at_time --------------------------------------------

use crate::anomaly::{
    eccentric_from_true, eccentric_from_true_propagate, hyperbolic_from_true,
    hyperbolic_from_true_propagate, mean_from_eccentric, mean_from_eccentric_propagate,
    mean_from_hyperbolic, mean_from_hyperbolic_propagate, true_from_eccentric_propagate,
    true_from_hyperbolic_propagate,
};
use crate::kepler::{time_of_flight, true_at_time, true_from_mean};
use crate::uncertain::{Unavailable, Warning};

type Prop5<T> = Result<Propagated<T, 5>, UncertainError>;

/// The error for the derivative with respect to `e` at `e = 1` (the formulas of the two regimes
/// meet there and this code has no single derivative formula for the point).
fn e_one<T: Float>(e: T, se: T, strict: bool) -> Result<(), UncertainError> {
    if e == T::ONE && (strict || se > T::ZERO) {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the derivative with respect to e at e = 1 is not available",
        }));
    }
    Ok(())
}

/// A near-limit warning for `e` within 2 standard deviations of 0 or of 1.
fn e_warning<T: Float>(e: T, se: T) -> Option<Warning> {
    near("e", e, se, Some(T::ZERO), None).or(warn_if(
        se > T::ZERO && (e - T::ONE).abs() <= T::TWO * se,
        "e",
    ))
}

/// The true anomaly of the mean anomaly `m`: `d nu / d m` and `d nu / d e`.
pub(crate) fn true_slopes<T: Float>(m: T, e: T) -> Result<(T, T), UncertainError> {
    let zero2 = [T::ZERO; 2];
    if e < T::ONE {
        let x = eccentric_from_mean(m, e)?;
        let a = eccentric_from_mean_propagate([m, e], zero2, None)?.gradient;
        let b = true_from_eccentric_propagate([x, e], zero2, None)?.gradient;
        Ok((b[0] * a[0], b[1] + b[0] * a[1]))
    } else if e == T::ONE {
        let g = true_from_parabolic_mean_propagate([m], [T::ZERO], None)?.gradient;
        Ok((g[0], T::ZERO))
    } else {
        let x = hyperbolic_from_mean(m, e)?;
        let a = hyperbolic_from_mean_propagate([m, e], zero2, None)?.gradient;
        let b = true_from_hyperbolic_propagate([x, e], zero2, None)?.gradient;
        Ok((b[0] * a[0], b[1] + b[0] * a[1]))
    }
}

/// The mean anomaly of the true anomaly `nu` with `d M / d nu` and `d M / d e`.
pub(crate) fn mean_slopes<T: Float>(nu: T, e: T) -> Result<(T, T, T), UncertainError> {
    let zero2 = [T::ZERO; 2];
    if e < T::ONE {
        let x = eccentric_from_true(nu, e)?;
        let a = eccentric_from_true_propagate([nu, e], zero2, None)?.gradient;
        let b = mean_from_eccentric_propagate([x, e], zero2, None)?.gradient;
        Ok((mean_from_eccentric(x, e)?, b[0] * a[0], b[1] + b[0] * a[1]))
    } else if e == T::ONE {
        let g = parabolic_mean_from_true_propagate([nu], [T::ZERO], None)?.gradient;
        Ok((parabolic_mean_from_true(nu)?, g[0], T::ZERO))
    } else {
        let x = hyperbolic_from_true(nu, e)?;
        let a = hyperbolic_from_true_propagate([nu, e], zero2, None)?.gradient;
        let b = mean_from_hyperbolic_propagate([x, e], zero2, None)?.gradient;
        Ok((mean_from_hyperbolic(x, e)?, b[0] * a[0], b[1] + b[0] * a[1]))
    }
}

/// The mean motion `n` and `d ln n / d(p, e, mu)`.
fn motion<T: Float>(p: T, e: T, mu: T) -> (T, [T; 3]) {
    let p3 = p * p * p;
    let h = T::HALF;
    let d_p = -(T::ONE + h) / p;
    let d_mu = h / mu;
    let three = T::TWO + T::ONE;
    if e < T::ONE {
        let q = (T::ONE - e) * (T::ONE + e);
        let n = (mu * q * q * q / p3).sqrt();
        (n, [d_p, -three * e / q, d_mu])
    } else if e == T::ONE {
        (T::TWO * (mu / p3).sqrt(), [d_p, T::ZERO, d_mu])
    } else {
        let q = (e - T::ONE) * (e + T::ONE);
        let n = (mu * q * q * q / p3).sqrt();
        (n, [d_p, three * e / q, d_mu])
    }
}

/// A near-limit warning for an angle within 2 standard deviations of an asymptote.
fn asymptote<T: Float>(nu: T, s: T, e: T, name: &'static str) -> Option<Warning> {
    if e < T::ONE {
        return None;
    }
    let limit = if e == T::ONE {
        T::PI
    } else {
        (-T::ONE / e).acos()
    };
    warn_if(nu.abs() + T::TWO * s >= limit, name)
}

/// The jump error: the output changes by a whole period or turn across the seam.
fn jump<T>() -> Result<T, UncertainError> {
    Err(UncertainError::Unavailable(Unavailable {
        reason: "the output jumps by a whole period within 2 standard deviations of the nominal point",
    }))
}

fn true_from_mean_core<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
    strict: bool,
) -> Prop2<T> {
    prepare(&std_dev, &["mean_anomaly", "e"], correlation)?;
    let [m, e] = values;
    let v = true_from_mean(m, e)?;
    e_one(e, std_dev[1], strict)?;
    let (gm, ge) = true_slopes(m, e)?;
    assemble(v, [gm, ge], &std_dev, correlation, e_warning(e, std_dev[1]))
}

/// [`true_from_mean`] with a gradient and a standard deviation. Use it when you need the gradient too.
///
/// The root of Kepler's equation has the implicit derivative of the equation that is solved; the
/// true anomaly of the root follows by the chain rule. At `e = 1` the derivative with respect to
/// `e` is not available here: the result is an error (a `_u` call with exact `e` is fine).
///
/// # Usage
///
/// Pass values and standard deviations in the order `mean_anomaly`, `e`.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`]
/// and [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::kepler::true_from_mean_propagate;
/// let p = true_from_mean_propagate([1.0_f64, 0.5], [0.01, 0.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`true_from_mean`] is the plain call.
///
/// # References
///
/// - Same method as [`true_from_mean`]; see its references.
/// - Status: complete.
pub fn true_from_mean_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Prop2<T> {
    true_from_mean_core(values, std_dev, correlation, true)
}

/// [`true_from_mean`] for numbers with an uncertainty. Use it with one [`Measured`] for each input.
///
/// # Usage
///
/// Wrap each real input in `Measured`, in the order of [`true_from_mean`]. Use `Measured::exact` for an exact input.
///
/// # Errors
///
/// As [`true_from_mean_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::kepler::true_from_mean_u;
/// use ricemath_orbit::uncertain::Measured;
/// let r = true_from_mean_u(Measured::new(1.0_f64, 0.01).unwrap(), Measured::exact(0.5)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`true_from_mean`] is the plain call; [`true_from_mean_propagate`] also gives the gradient.
///
/// # References
///
/// - Same method as [`true_from_mean`]; see its references.
/// - Status: complete.
pub fn true_from_mean_u<T: Float>(
    mean_anomaly: Measured<T>,
    e: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    true_from_mean_core(
        [mean_anomaly.value(), e.value()],
        [mean_anomaly.std_dev(), e.std_dev()],
        None,
        false,
    )
    .map(|p| p.output)
}

fn time_of_flight_core<T: Float>(
    values: [T; 5],
    std_dev: [T; 5],
    correlation: Option<&[[T; 5]; 5]>,
    strict: bool,
) -> Prop5<T> {
    prepare(&std_dev, &["p", "e", "nu1", "nu2", "mu"], correlation)?;
    let [p, e, nu1, nu2, mu] = values;
    let t = time_of_flight(p, e, nu1, nu2, mu)?;
    e_one(e, std_dev[1], strict)?;
    let (_, d1n, d1e) = mean_slopes(nu1, e)?;
    let (_, d2n, d2e) = mean_slopes(nu2, e)?;
    let (n, dl) = motion(p, e, mu);
    let g = [
        -t * dl[0],
        (d2e - d1e) / n - t * dl[1],
        -d1n / n,
        d2n / n,
        -t * dl[2],
    ];
    let warning = near("p", p, std_dev[0], Some(T::ZERO), None)
        .or(near("mu", mu, std_dev[4], Some(T::ZERO), None))
        .or(e_warning(e, std_dev[1]))
        .or(asymptote(nu1, std_dev[2], e, "nu1"))
        .or(asymptote(nu2, std_dev[3], e, "nu2"));
    let out = assemble(t, g, &std_dev, correlation, warning)?;
    if e < T::ONE {
        let period = T::TAU / n;
        let s = out.output.std_dev;
        if t - T::TWO * s < T::ZERO || t + T::TWO * s >= period {
            return jump();
        }
    }
    Ok(out)
}

/// [`time_of_flight`] with a gradient and a standard deviation. Use it when you need the gradient too.
///
/// The time is `(M2 - M1 - 2 pi k) / n`; the derivatives come from the anomaly conversions. For
/// an ellipse the time wraps at a whole period: within 2 standard deviations of the wrap the
/// output is unavailable (a jump). At `e = 1` the derivative with respect to `e` is not available.
///
/// # Usage
///
/// Pass values and standard deviations in the order `p`, `e`, `nu1`, `nu2`, `mu`.
///
/// # Errors
///
/// As [`true_from_mean_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::kepler::time_of_flight_propagate;
/// let v = [1.0_f64, 0.3, 0.2, 1.0, 1.0];
/// let p = time_of_flight_propagate(v, [0.01, 0.0, 0.0, 0.0, 0.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`time_of_flight`] is the plain call.
///
/// # References
///
/// - Same method as [`time_of_flight`]; see its references.
/// - Status: complete.
pub fn time_of_flight_propagate<T: Float>(
    values: [T; 5],
    std_dev: [T; 5],
    correlation: Option<&[[T; 5]; 5]>,
) -> Prop5<T> {
    time_of_flight_core(values, std_dev, correlation, true)
}

/// [`time_of_flight`] for numbers with an uncertainty. Use it with one [`Measured`] for each input.
///
/// # Usage
///
/// Wrap each real input in `Measured`, in the order of [`time_of_flight`]. Use `Measured::exact` for an exact input.
///
/// # Errors
///
/// As [`time_of_flight_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::kepler::time_of_flight_u;
/// use ricemath_orbit::uncertain::Measured;
/// let x = Measured::exact;
/// let r = time_of_flight_u(Measured::new(1.0_f64, 0.01).unwrap(), x(0.3), x(0.2), x(1.0), x(1.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`time_of_flight`] is the plain call; [`time_of_flight_propagate`] also gives the gradient.
///
/// # References
///
/// - Same method as [`time_of_flight`]; see its references.
/// - Status: complete.
pub fn time_of_flight_u<T: Float>(
    p: Measured<T>,
    e: Measured<T>,
    nu1: Measured<T>,
    nu2: Measured<T>,
    mu: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m = [p, e, nu1, nu2, mu];
    time_of_flight_core(m.map(|x| x.value()), m.map(|x| x.std_dev()), None, false).map(|q| q.output)
}

fn true_at_time_core<T: Float>(
    values: [T; 5],
    std_dev: [T; 5],
    correlation: Option<&[[T; 5]; 5]>,
    strict: bool,
) -> Prop5<T> {
    prepare(&std_dev, &["p", "e", "nu0", "dt", "mu"], correlation)?;
    let [p, e, nu0, dt, mu] = values;
    let v = true_at_time(p, e, nu0, dt, mu)?;
    e_one(e, std_dev[1], strict)?;
    let (m0, d0n, d0e) = mean_slopes(nu0, e)?;
    let (n, dl) = motion(p, e, mu);
    let (gm, ge) = true_slopes(m0 + n * dt, e)?;
    let dm = [n * dl[0] * dt, d0e + n * dl[1] * dt, d0n, n, n * dl[2] * dt];
    let mut g = dm.map(|x| gm * x);
    g[1] = g[1] + ge;
    let warning = near("p", p, std_dev[0], Some(T::ZERO), None)
        .or(near("mu", mu, std_dev[4], Some(T::ZERO), None))
        .or(e_warning(e, std_dev[1]))
        .or(asymptote(nu0, std_dev[2], e, "nu0"));
    let out = assemble(v, g, &std_dev, correlation, warning)?;
    if e < T::ONE && v.abs() + T::TWO * out.output.std_dev >= T::PI {
        return jump();
    }
    Ok(out)
}

/// [`true_at_time`] with a gradient and a standard deviation. Use it when you need the gradient too.
///
/// With `M = M0 + n dt` the true anomaly is that of [`true_from_mean_propagate`]; the chain rule
/// gives the derivative of each input. The result wraps at plus and minus pi: within 2 standard
/// deviations of the wrap on an ellipse the output is unavailable (a jump).
///
/// # Usage
///
/// Pass values and standard deviations in the order `p`, `e`, `nu0`, `dt`, `mu`.
///
/// # Errors
///
/// As [`true_from_mean_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::kepler::true_at_time_propagate;
/// let v = [1.0_f64, 0.3, 0.2, 0.5, 1.0];
/// let p = true_at_time_propagate(v, [0.01, 0.0, 0.0, 0.0, 0.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`true_at_time`] is the plain call.
///
/// # References
///
/// - Same method as [`true_at_time`]; see its references.
/// - Status: complete.
pub fn true_at_time_propagate<T: Float>(
    values: [T; 5],
    std_dev: [T; 5],
    correlation: Option<&[[T; 5]; 5]>,
) -> Prop5<T> {
    true_at_time_core(values, std_dev, correlation, true)
}

/// [`true_at_time`] for numbers with an uncertainty. Use it with one [`Measured`] for each input.
///
/// # Usage
///
/// Wrap each real input in `Measured`, in the order of [`true_at_time`]. Use `Measured::exact` for an exact input.
///
/// # Errors
///
/// As [`true_at_time_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::kepler::true_at_time_u;
/// use ricemath_orbit::uncertain::Measured;
/// let x = Measured::exact;
/// let r = true_at_time_u(Measured::new(1.0_f64, 0.01).unwrap(), x(0.3), x(0.2), x(0.5), x(1.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`true_at_time`] is the plain call; [`true_at_time_propagate`] also gives the gradient.
///
/// # References
///
/// - Same method as [`true_at_time`]; see its references.
/// - Status: complete.
pub fn true_at_time_u<T: Float>(
    p: Measured<T>,
    e: Measured<T>,
    nu0: Measured<T>,
    dt: Measured<T>,
    mu: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m = [p, e, nu0, dt, mu];
    true_at_time_core(m.map(|x| x.value()), m.map(|x| x.std_dev()), None, false).map(|q| q.output)
}
