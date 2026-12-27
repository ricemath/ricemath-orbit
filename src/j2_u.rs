//! The uncertain forms (`_u` and `_propagate`) of the functions of [`crate::j2`].
//!
//! The value is the plain result, bit for bit. The input order of every gradient is the order of
//! the plain call. A rate that is zero within 2 standard deviations makes a period unavailable
//! (a pole: no correct standard deviation exists across it).

use crate::float::Float;
use crate::j2::{
    apsidal_period, factors, j2_rates, nodal_period, sun_synchronous_inclination,
    sun_synchronous_semi_major_axis,
};
use crate::uncertain::{
    Field, Measured, Propagated, Unavailable, Uncertain, UncertainError, Warning, assemble,
    check_correlation, check_std_devs, near, std_dev_of, warn_if,
};

/// Result type of the `_propagate` forms with one output.
type Prop<T> = Result<Propagated<T, 6>, UncertainError>;
/// The names of the inputs of `j2_rates`.
const NAMES: [&str; 6] = ["a", "e", "i", "mu", "j2", "r_eq"];
/// The names of the inputs of `sun_synchronous_inclination`.
const SS_NAMES: [&str; 6] = ["a", "e", "raan_dot", "mu", "j2", "r_eq"];
/// The names of the inputs of `sun_synchronous_semi_major_axis`.
const AXIS_NAMES: [&str; 6] = ["e", "i", "raan_dot", "mu", "j2", "r_eq"];

/// The three rates of [`j2_rates`], each with a gradient.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct J2RatesPropagated<T> {
    /// The rate of the node.
    pub raan_dot: Propagated<T, 6>,
    /// The rate of the periapsis.
    pub argp_dot: Propagated<T, 6>,
    /// The rate of the mean anomaly.
    pub mean_anomaly_dot: Propagated<T, 6>,
}

/// The three rates of [`j2_rates`] with an uncertainty: each field is available or has a reason.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct J2RatesU<T> {
    /// The rate of the node.
    pub raan_dot: Field<T>,
    /// The rate of the periapsis.
    pub argp_dot: Field<T>,
    /// The rate of the mean anomaly.
    pub mean_anomaly_dot: Field<T>,
}

/// Checks the standard deviations and the matrix.
fn prepare<T: Float>(
    std_dev: &[T; 6],
    names: &[&'static str; 6],
    correlation: Option<&[[T; 6]; 6]>,
) -> Result<(), UncertainError> {
    check_std_devs(std_dev, names)?;
    if let Some(r) = correlation {
        check_correlation(r)?;
    }
    Ok(())
}

/// The first warning of a list.
fn first(list: [Option<Warning>; 6]) -> Option<Warning> {
    list.into_iter().flatten().next()
}

/// Warnings for the inputs `a`, `e`, `i`, `mu`, `r_eq` of the `j2_rates` family.
fn input_warning<T: Float>(v: &[T; 6], s: &[T; 6]) -> Option<Warning> {
    first([
        near("a", v[0], s[0], Some(T::ZERO), None),
        near("e", v[1], s[1], Some(T::ZERO), Some(T::ONE)),
        near("i", v[2], s[2], Some(T::ZERO), Some(T::PI)),
        near("mu", v[3], s[3], Some(T::ZERO), None),
        near("r_eq", v[5], s[5], Some(T::ZERO), None),
        None,
    ])
}

/// The derivatives of `K` for the slots `[a, e, ., mu, j2, r_eq]`.
fn k_gradient<T: Float>(a: T, e: T, mu: T, j2: T, r: T) -> [T; 6] {
    let k = factors(a, e, mu, j2, r).1;
    let kj = factors(a, e, mu, T::ONE, r).1;
    [
        -(T::from(7) / T::TWO) * k / a,
        T::from(4) * e * k / ((T::ONE - e) * (T::ONE + e)),
        T::ZERO,
        k / (T::TWO * mu),
        kj,
        T::TWO * k / r,
    ]
}

/// The rates' gradients for the inputs `[a, e, i, mu, j2, r_eq]`.
pub(crate) fn rates_gradients<T: Float>(v: &[T; 6]) -> ([T; 6], [T; 6], [T; 6]) {
    let [a, e, i, mu, j2, r] = *v;
    let (n, k, eta) = factors(a, e, mu, j2, r);
    let (c, s) = (i.cos(), i.sin());
    let dk = k_gradient(a, e, mu, j2, r);
    let dn = [
        -(T::from(3) / T::TWO) * n / a,
        T::ZERO,
        T::ZERO,
        n / (T::TWO * mu),
        T::ZERO,
        T::ZERO,
    ];
    let b5 = (T::from(5) * c * c - T::ONE) / T::TWO;
    let b3 = (T::from(3) * c * c - T::ONE) / T::TWO;
    let mut raan = [T::ZERO; 6];
    let mut argp = [T::ZERO; 6];
    let mut mean = [T::ZERO; 6];
    for ((((r, a), m), d), n) in raan
        .iter_mut()
        .zip(argp.iter_mut())
        .zip(mean.iter_mut())
        .zip(dk.iter())
        .zip(dn.iter())
    {
        *r = -c * *d;
        *a = *d * b5;
        *m = *n + *d * eta * b3;
    }
    mean[1] = mean[1] - k * (e / eta) * b3;
    raan[2] = k * s;
    argp[2] = -T::from(5) * k * c * s;
    mean[2] = -T::from(3) * k * eta * c * s;
    (raan, argp, mean)
}

/// [`j2_rates`] with a gradient and a standard deviation for each rate. Use it when you need the gradients too.
///
/// Gradient order: `a`, `e`, `i`, `mu`, `j2`, `r_eq`.
///
/// # Usage
///
/// Use this when the inputs carry a standard deviation and you need the full gradients.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`]
/// when the plain call fails, and [`UncertainError::Unavailable`] when a derivative is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::j2::j2_rates_propagate;
/// let v = [1.0_f64, 0.1, 0.5, 1.0, 1e-3, 0.5];
/// let p = j2_rates_propagate(v, [0.01, 0.0, 0.0, 0.0, 0.0, 0.0], None).unwrap();
/// assert!(p.raan_dot.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`j2_rates`] is the plain call; [`j2_rates_u`] takes `Measured` arguments.
///
/// # References
///
/// - Same method as [`j2_rates`]; see its references.
/// - Status: complete.
pub fn j2_rates_propagate<T: Float>(
    values: [T; 6],
    std_dev: [T; 6],
    correlation: Option<&[[T; 6]; 6]>,
) -> Result<J2RatesPropagated<T>, UncertainError> {
    prepare(&std_dev, &NAMES, correlation)?;
    let [a, e, i, mu, j2, r] = values;
    let rates = j2_rates(a, e, i, mu, j2, r)?;
    let (g_raan, g_argp, g_mean) = rates_gradients(&values);
    let w = input_warning(&values, &std_dev);
    Ok(J2RatesPropagated {
        raan_dot: assemble(rates.raan_dot, g_raan, &std_dev, correlation, w)?,
        argp_dot: assemble(rates.argp_dot, g_argp, &std_dev, correlation, w)?,
        mean_anomaly_dot: assemble(rates.mean_anomaly_dot, g_mean, &std_dev, correlation, w)?,
    })
}

/// One output of a multi-output call as a field: a non-finite derivative is a reason.
fn field<T: Float>(
    value: T,
    g: [T; 6],
    std_dev: &[T; 6],
    w: Option<Warning>,
) -> Result<Field<T>, UncertainError> {
    match assemble(value, g, std_dev, None, w) {
        Ok(p) => Ok(Ok(p.output)),
        Err(UncertainError::Unavailable(u)) => Ok(Err(u)),
        Err(other) => Err(other),
    }
}

/// [`j2_rates`] for numbers with an uncertainty. Use it with one [`Measured`] for each input.
///
/// # Usage
///
/// Use this when each input is a measured number. Order of inputs: as [`j2_rates`]. An output
/// with no finite slope is an unavailable field.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::j2::j2_rates_u;
/// use ricemath_orbit::uncertain::Measured;
/// let x = Measured::exact;
/// let a = Measured::new(1.0_f64, 0.01).unwrap();
/// let r = j2_rates_u(a, x(0.1), x(0.5), x(1.0), x(1e-3), x(0.5)).unwrap();
/// assert!(r.raan_dot.unwrap().std_dev > 0.0);
/// ```
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call fails.
///
/// # See also
///
/// [`j2_rates`] is the plain call; [`j2_rates_propagate`] gives the gradient too.
///
/// # References
///
/// - Same method as [`j2_rates`]; see its references.
/// - Status: complete.
pub fn j2_rates_u<T: Float>(
    a: Measured<T>,
    e: Measured<T>,
    i: Measured<T>,
    mu: Measured<T>,
    j2: Measured<T>,
    r_eq: Measured<T>,
) -> Result<J2RatesU<T>, UncertainError> {
    let m = [a, e, i, mu, j2, r_eq];
    let v = m.map(|x| x.value());
    let s = m.map(|x| x.std_dev());
    let rates = j2_rates(v[0], v[1], v[2], v[3], v[4], v[5])?;
    let (g_raan, g_argp, g_mean) = rates_gradients(&v);
    let w = input_warning(&v, &s);
    Ok(J2RatesU {
        raan_dot: field(rates.raan_dot, g_raan, &s, w)?,
        argp_dot: field(rates.argp_dot, g_argp, &s, w)?,
        mean_anomaly_dot: field(rates.mean_anomaly_dot, g_mean, &s, w)?,
    })
}

/// A period `2 pi / rate`: the gradient of `rate` times `-period / rate`; a pole at rate 0.
fn period<T: Float>(
    value: T,
    rate: T,
    g_rate: [T; 6],
    std_dev: &[T; 6],
    correlation: Option<&[[T; 6]; 6]>,
    w: Option<Warning>,
) -> Prop<T> {
    let s_rate = std_dev_of(&g_rate, std_dev, correlation);
    if s_rate > T::ZERO && rate.abs() <= T::TWO * s_rate {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the rate is zero within 2 standard deviations: the period has a pole",
        }));
    }
    let f = -value / rate;
    assemble(value, g_rate.map(|g| g * f), std_dev, correlation, w)
}

/// [`nodal_period`] with a gradient and a standard deviation. Use it when you need the gradient too.
///
/// The period is `2 pi / (mean_anomaly_dot + argp_dot)`. When that rate is zero within 2
/// standard deviations the output is unavailable (a pole).
///
/// # Usage
///
/// Use this when the inputs carry a standard deviation and you need the full gradient. Order
/// of inputs: as [`nodal_period`].
///
/// # Errors
///
/// As [`j2_rates_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::j2::nodal_period_propagate;
/// let v = [1.0_f64, 0.1, 0.5, 1.0, 1e-3, 0.5];
/// let p = nodal_period_propagate(v, [0.01, 0.0, 0.0, 0.0, 0.0, 0.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`nodal_period`] is the plain call; the `_u` form takes `Measured` arguments.
///
/// # References
///
/// - Same method as [`nodal_period`]; see its references.
/// - Status: complete.
pub fn nodal_period_propagate<T: Float>(
    values: [T; 6],
    std_dev: [T; 6],
    correlation: Option<&[[T; 6]; 6]>,
) -> Prop<T> {
    prepare(&std_dev, &NAMES, correlation)?;
    let [a, e, i, mu, j2, r] = values;
    let v = nodal_period(a, e, i, mu, j2, r)?;
    let rates = j2_rates(a, e, i, mu, j2, r)?;
    let (_, g_argp, g_mean) = rates_gradients(&values);
    let mut g = g_argp;
    for (x, y) in g.iter_mut().zip(g_mean) {
        *x = *x + y;
    }
    let w = input_warning(&values, &std_dev);
    period(
        v,
        rates.mean_anomaly_dot + rates.argp_dot,
        g,
        &std_dev,
        correlation,
        w,
    )
}

/// [`apsidal_period`] with a gradient and a standard deviation. Use it when you need the gradient too.
///
/// The period is `2 pi / |argp_dot|`. Within 2 standard deviations of the critical inclination
/// (`argp_dot` zero) the output is unavailable (a pole).
///
/// # Usage
///
/// Use this when the inputs carry a standard deviation and you need the full gradient. Order
/// of inputs: as [`apsidal_period`].
///
/// # Errors
///
/// As [`j2_rates_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::j2::apsidal_period_propagate;
/// let v = [1.0_f64, 0.1, 0.5, 1.0, 1e-3, 0.5];
/// let p = apsidal_period_propagate(v, [0.01, 0.0, 0.0, 0.0, 0.0, 0.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`apsidal_period`] is the plain call; the `_u` form takes `Measured` arguments.
///
/// # References
///
/// - Same method as [`apsidal_period`]; see its references.
/// - Status: complete.
pub fn apsidal_period_propagate<T: Float>(
    values: [T; 6],
    std_dev: [T; 6],
    correlation: Option<&[[T; 6]; 6]>,
) -> Prop<T> {
    prepare(&std_dev, &NAMES, correlation)?;
    let [a, e, i, mu, j2, r] = values;
    let v = apsidal_period(a, e, i, mu, j2, r)?;
    let rates = j2_rates(a, e, i, mu, j2, r)?;
    let (_, g_argp, _) = rates_gradients(&values);
    let w = input_warning(&values, &std_dev);
    period(v, rates.argp_dot, g_argp, &std_dev, correlation, w)
}

/// [`sun_synchronous_inclination`] with a gradient and a standard deviation. Use it when you need the gradient too.
///
/// With `c = -raan_dot / K` the inclination is `acos c`. The slope is infinite at `|c| = 1`; a
/// nominal point inside the range near it gives the result with the near-limit warning.
///
/// # Usage
///
/// Use this when the inputs carry a standard deviation and you need the full gradient. Order
/// of inputs: as [`sun_synchronous_inclination`].
///
/// # Errors
///
/// As [`j2_rates_propagate`]; at `|c| = 1` the slope is not finite and the result is
/// [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::j2::sun_synchronous_inclination_propagate;
/// let v = [1.0_f64, 0.1, 1e-4, 1.0, 1e-3, 0.5];
/// let p = sun_synchronous_inclination_propagate(v, [0.01, 0.0, 0.0, 0.0, 0.0, 0.0], None)
///     .unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`sun_synchronous_inclination`] is the plain call; the `_u` form takes `Measured` arguments.
///
/// # References
///
/// - Same method as [`sun_synchronous_inclination`]; see its references.
/// - Status: complete.
pub fn sun_synchronous_inclination_propagate<T: Float>(
    values: [T; 6],
    std_dev: [T; 6],
    correlation: Option<&[[T; 6]; 6]>,
) -> Prop<T> {
    prepare(&std_dev, &SS_NAMES, correlation)?;
    let [a, e, raan, mu, j2, r] = values;
    let v = sun_synchronous_inclination(a, e, raan, mu, j2, r)?;
    let k = factors(a, e, mu, j2, r).1;
    let c = -raan / k;
    let dk = k_gradient(a, e, mu, j2, r);
    let sin_i = ((T::ONE - c) * (T::ONE + c)).sqrt();
    let mut dc = [T::ZERO; 6];
    for (idx, (x, d)) in dc.iter_mut().zip(dk.iter()).enumerate() {
        *x = if idx == 2 { -T::ONE / k } else { -c * *d / k };
    }
    let g = dc.map(|x| -x / sin_i);
    let mut w = first([
        near("a", a, std_dev[0], Some(T::ZERO), None),
        near("e", e, std_dev[1], Some(T::ZERO), Some(T::ONE)),
        near("mu", mu, std_dev[3], Some(T::ZERO), None),
        near("r_eq", r, std_dev[5], Some(T::ZERO), None),
        None,
        None,
    ]);
    if w.is_none() {
        let sc = std_dev_of(&dc, &std_dev, correlation);
        w = warn_if(c.abs() + T::TWO * sc >= T::ONE, "raan_dot");
    }
    assemble(v, g, &std_dev, correlation, w)
}

/// [`sun_synchronous_semi_major_axis`] with a gradient and a standard deviation. Use it when you need the gradient too.
///
/// With `base = -3/2 sqrt(mu) j2 r_eq^2 cos i / ((1 - e^2)^2 raan_dot)` the axis is
/// `base^(2/7)`. The slope is infinite as `base` reaches 0: a nominal point near it
/// (`cos i`, `j2` or `raan_dot` within 2 standard deviations of 0) gives the near-limit warning.
///
/// # Usage
///
/// Use this when the inputs carry a standard deviation and you need the full gradient. Order
/// of inputs: as [`sun_synchronous_semi_major_axis`].
///
/// # Errors
///
/// As [`j2_rates_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::j2::sun_synchronous_semi_major_axis_propagate;
/// let v = [0.1_f64, 2.0, 1e-3, 1.0, 1e-3, 1.0];
/// let p = sun_synchronous_semi_major_axis_propagate(v, [0.0, 0.01, 0.0, 0.0, 0.0, 0.0], None)
///     .unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`sun_synchronous_semi_major_axis`] is the plain call; the `_u` form takes `Measured` arguments.
///
/// # References
///
/// - Same method as [`sun_synchronous_semi_major_axis`]; see its references.
/// - Status: complete.
pub fn sun_synchronous_semi_major_axis_propagate<T: Float>(
    values: [T; 6],
    std_dev: [T; 6],
    correlation: Option<&[[T; 6]; 6]>,
) -> Prop<T> {
    prepare(&std_dev, &AXIS_NAMES, correlation)?;
    let [e, i, raan, mu, j2, r] = values;
    let v = sun_synchronous_semi_major_axis(e, i, raan, mu, j2, r)?;
    let f = v * T::TWO / T::from(7);
    let eta2 = (T::ONE - e) * (T::ONE + e);
    let (c, s) = (i.cos(), i.sin());
    let g = [
        f * T::from(4) * e / eta2,
        -f * s / c,
        -f / raan,
        f / (T::TWO * mu),
        f / j2,
        f * T::TWO / r,
    ];
    let raan_near = raan.abs() <= T::TWO * std_dev[2];
    let w = first([
        near("e", e, std_dev[0], Some(T::ZERO), Some(T::ONE)),
        near("i", i, std_dev[1], Some(T::ZERO), Some(T::PI)),
        near("mu", mu, std_dev[3], Some(T::ZERO), None),
        near("r_eq", r, std_dev[5], Some(T::ZERO), None),
        warn_if(c.abs() <= T::TWO * s.abs() * std_dev[1], "i"),
        warn_if(
            raan_near || j2.abs() <= T::TWO * std_dev[4],
            if raan_near { "raan_dot" } else { "j2" },
        ),
    ]);
    assemble(v, g, &std_dev, correlation, w)
}

macro_rules! uncertain_form6 {
    ($(#[$doc:meta])* $name:ident, $prop:ident, $($arg:ident),+) => {
        $(#[$doc])*
        ///
        /// # Errors
        ///
        /// As the `_propagate` form: [`UncertainError::Plain`] when the plain call fails.
        pub fn $name<T: Float>(
            $($arg: Measured<T>),+
        ) -> Result<Uncertain<T>, UncertainError> {
            let m = [$($arg),+];
            $prop(m.map(|x| x.value()), m.map(|x| x.std_dev()), None).map(|p| p.output)
        }
    };
}

uncertain_form6!(
    /// [`nodal_period`] for numbers with an uncertainty.
    ///
    /// ```
    /// use ricemath_orbit::j2::nodal_period_u;
    /// use ricemath_orbit::uncertain::Measured;
    /// let x = Measured::exact;
    /// let a = Measured::new(1.0_f64, 0.01).unwrap();
    /// let t = nodal_period_u(a, x(0.1), x(0.5), x(1.0), x(1e-3), x(0.5)).unwrap();
    /// assert!(t.std_dev > 0.0);
    /// ```
    nodal_period_u,
    nodal_period_propagate,
    a,
    e,
    i,
    mu,
    j2,
    r_eq
);
uncertain_form6!(
    /// [`apsidal_period`] for numbers with an uncertainty.
    ///
    /// ```
    /// use ricemath_orbit::j2::apsidal_period_u;
    /// use ricemath_orbit::uncertain::Measured;
    /// let x = Measured::exact;
    /// let a = Measured::new(1.0_f64, 0.01).unwrap();
    /// let t = apsidal_period_u(a, x(0.1), x(0.5), x(1.0), x(1e-3), x(0.5)).unwrap();
    /// assert!(t.std_dev > 0.0);
    /// ```
    apsidal_period_u,
    apsidal_period_propagate,
    a,
    e,
    i,
    mu,
    j2,
    r_eq
);
uncertain_form6!(
    /// [`sun_synchronous_inclination`] for numbers with an uncertainty.
    ///
    /// ```
    /// use ricemath_orbit::j2::sun_synchronous_inclination_u;
    /// use ricemath_orbit::uncertain::Measured;
    /// let x = Measured::exact;
    /// let a = Measured::new(1.0_f64, 0.01).unwrap();
    /// let i = sun_synchronous_inclination_u(a, x(0.1), x(1e-4), x(1.0), x(1e-3), x(0.5))
    ///     .unwrap();
    /// assert!(i.std_dev > 0.0);
    /// ```
    sun_synchronous_inclination_u,
    sun_synchronous_inclination_propagate,
    a,
    e,
    raan_dot,
    mu,
    j2,
    r_eq
);
uncertain_form6!(
    /// [`sun_synchronous_semi_major_axis`] for numbers with an uncertainty.
    ///
    /// ```
    /// use ricemath_orbit::j2::sun_synchronous_semi_major_axis_u;
    /// use ricemath_orbit::uncertain::Measured;
    /// let x = Measured::exact;
    /// let i = Measured::new(2.0_f64, 0.01).unwrap();
    /// let a = sun_synchronous_semi_major_axis_u(x(0.1), i, x(1e-3), x(1.0), x(1e-3), x(1.0))
    ///     .unwrap();
    /// assert!(a.std_dev > 0.0);
    /// ```
    sun_synchronous_semi_major_axis_u,
    sun_synchronous_semi_major_axis_propagate,
    e,
    i,
    raan_dot,
    mu,
    j2,
    r_eq
);
