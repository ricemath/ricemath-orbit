//! The uncertain forms (`_u` and `_propagate`) of the conic functions and the Delaunay
//! conversions of [`crate::classical`].
//!
//! The value is the plain result, bit for bit. The derivatives are exact (forward mode, chain
//! rule through the formulas of the plain code; the anomaly conversions use the implicit
//! derivative of the Kepler equation).

use crate::classical::Delaunay;
use crate::classical::{
    classical_to_delaunay, delaunay_to_classical, flight_path_angle, radius_at_true, speed_at_true,
    true_at_radius,
};
use crate::dual::{D, PropField, finish};
use crate::float::Float;
use crate::kepler_u::{mean_slopes, true_slopes};
use crate::types::Classical;
use crate::uncertain::{
    Field, Measured, Propagated, Uncertain, UncertainError, Warning, check_correlation,
    check_std_devs, near, std_dev_of, warn_if,
};

fn prep<T: Float, const N: usize>(
    std_dev: &[T; N],
    names: &[&'static str; N],
    correlation: Option<&[[T; N]; N]>,
) -> Result<(), UncertainError> {
    check_std_devs(std_dev, names)?;
    if let Some(m) = correlation {
        check_correlation(m)?;
    }
    Ok(())
}

fn one<T: Float, const N: usize>(
    plain: T,
    d: D<T, N>,
    std_dev: &[T; N],
    names: &[&'static str; N],
    correlation: Option<&[[T; N]; N]>,
    mask: bool,
    warning: Option<Warning>,
) -> Result<Propagated<T, N>, UncertainError> {
    finish(plain, d.g, std_dev, names, correlation, mask, warning)
        .map_err(UncertainError::Unavailable)
}

/// The warning for the conic point `1 + e cos(nu) = 0` and for `e` below 0.
fn conic_warning<T: Float, const N: usize>(
    d: &D<T, N>,
    e: T,
    se: T,
    std_dev: &[T; N],
    correlation: Option<&[[T; N]; N]>,
) -> Option<Warning> {
    let sd = std_dev_of(&d.g, std_dev, correlation);
    warn_if(d.v - T::TWO * sd <= T::ZERO, "nu").or(near("e", e, se, Some(T::ZERO), None))
}

fn flight_path_angle_core<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
    mask: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let names = ["e", "nu"];
    prep(&std_dev, &names, correlation)?;
    let [e, nu] = values;
    let plain = flight_path_angle(e, nu)?;
    let (de, dn) = (D::var(e, 0), D::var(nu, 1));
    let d = D::c(T::ONE) + de * dn.cos();
    let out = (de * dn.sin()).atan2(d);
    let w = conic_warning(&d, e, std_dev[0], &std_dev, correlation);
    one(plain, out, &std_dev, &names, correlation, mask, w)
}

fn radius_at_true_core<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
    mask: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let names = ["p", "e", "nu"];
    prep(&std_dev, &names, correlation)?;
    let [p, e, nu] = values;
    let plain = radius_at_true(p, e, nu)?;
    let (dp, de, dn) = (D::var(p, 0), D::var(e, 1), D::var(nu, 2));
    let d = D::c(T::ONE) + de * dn.cos();
    let w = conic_warning(&d, e, std_dev[1], &std_dev, correlation);
    one(plain, dp / d, &std_dev, &names, correlation, mask, w)
}

fn speed_at_true_core<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    correlation: Option<&[[T; 4]; 4]>,
    mask: bool,
) -> Result<Propagated<T, 4>, UncertainError> {
    let names = ["p", "e", "nu", "mu"];
    prep(&std_dev, &names, correlation)?;
    let [p, e, nu, mu] = values;
    let plain = speed_at_true(p, e, nu, mu)?;
    let (dp, de, dn, dm) = (D::var(p, 0), D::var(e, 1), D::var(nu, 2), D::var(mu, 3));
    let d = D::c(T::ONE) + de * dn.cos();
    let out = (dm / dp).sqrt() * d.hypot(de * dn.sin());
    let w = conic_warning(&d, e, std_dev[1], &std_dev, correlation);
    one(plain, out, &std_dev, &names, correlation, mask, w)
}

fn true_at_radius_core<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
    mask: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let names = ["p", "e", "r"];
    prep(&std_dev, &names, correlation)?;
    let [p, e, r] = values;
    let plain = true_at_radius(p, e, r)?;
    let (dp, de, dr) = (D::var(p, 0), D::var(e, 1), D::var(r, 2));
    let cosine = (dp / dr - D::c(T::ONE)) / de;
    let sd = std_dev_of(&cosine.g, &std_dev, correlation);
    // The slope of acos is infinite at cosine = +/-1: the edge of the reachable radii.
    let w = warn_if(cosine.v.abs() + T::TWO * sd >= T::ONE, "r").or(near(
        "e",
        e,
        std_dev[1],
        Some(T::ZERO),
        None,
    ));
    one(plain, cosine.acos(), &std_dev, &names, correlation, mask, w)
}

/// [`flight_path_angle`] with a gradient and a standard deviation. Use it when you need the gradient too.
///
/// # Usage
///
/// Pass values and standard deviations in the order `e, nu`. The gradient holds the
/// partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Unavailable`]
/// and [`UncertainError::Plain`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::classical::flight_path_angle_propagate;
/// let p = flight_path_angle_propagate([0.3_f64, 0.4], [0.01, 0.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`flight_path_angle`] is the plain call.
///
/// # References
///
/// - Same method as [`flight_path_angle`]; see its references.
/// - Status: complete.
pub fn flight_path_angle_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    flight_path_angle_core(values, std_dev, correlation, false)
}

/// [`flight_path_angle`] for numbers with an uncertainty. Use it to carry the uncertainty of the inputs to the flight path angle.
///
/// # Usage
///
/// Wrap each real input in `Measured`, in the order of [`flight_path_angle`].
///
/// # Errors
///
/// As [`flight_path_angle_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::classical::flight_path_angle_u;
/// use ricemath_orbit::uncertain::Measured;
/// let r = flight_path_angle_u(Measured::new(0.3_f64, 0.01).unwrap(), Measured::exact(0.4)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`flight_path_angle`] is the plain call.
///
/// # References
///
/// - Same method as [`flight_path_angle`]; see its references.
/// - Status: complete.
pub fn flight_path_angle_u<T: Float>(
    e: Measured<T>,
    nu: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m = [e, nu];
    flight_path_angle_core(m.map(|x| x.value()), m.map(|x| x.std_dev()), None, true)
        .map(|p| p.output)
}

/// [`radius_at_true`] with a gradient and a standard deviation. Use it when you need the gradient too.
///
/// # Usage
///
/// Pass values and standard deviations in the order `p, e, nu`. The gradient holds the
/// partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Unavailable`]
/// and [`UncertainError::Plain`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::classical::radius_at_true_propagate;
/// let p = radius_at_true_propagate([1.0_f64, 0.3, 0.4], [0.01, 0.0, 0.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`radius_at_true`] is the plain call.
///
/// # References
///
/// - Same method as [`radius_at_true`]; see its references.
/// - Status: complete.
pub fn radius_at_true_propagate<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    radius_at_true_core(values, std_dev, correlation, false)
}

/// [`radius_at_true`] for numbers with an uncertainty. Use it to carry the uncertainty of the inputs to the radius.
///
/// # Usage
///
/// Wrap each real input in `Measured`, in the order of [`radius_at_true`].
///
/// # Errors
///
/// As [`radius_at_true_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::classical::radius_at_true_u;
/// use ricemath_orbit::uncertain::Measured;
/// let r = radius_at_true_u(Measured::new(1.0_f64, 0.01).unwrap(), Measured::exact(0.3), Measured::exact(0.4)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`radius_at_true`] is the plain call.
///
/// # References
///
/// - Same method as [`radius_at_true`]; see its references.
/// - Status: complete.
pub fn radius_at_true_u<T: Float>(
    p: Measured<T>,
    e: Measured<T>,
    nu: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m = [p, e, nu];
    radius_at_true_core(m.map(|x| x.value()), m.map(|x| x.std_dev()), None, true).map(|p| p.output)
}

/// [`speed_at_true`] with a gradient and a standard deviation. Use it when you need the gradient too.
///
/// # Usage
///
/// Pass values and standard deviations in the order `p, e, nu, mu`. The gradient holds the
/// partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Unavailable`]
/// and [`UncertainError::Plain`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::classical::speed_at_true_propagate;
/// let p = speed_at_true_propagate([1.0_f64, 0.3, 0.4, 1.0], [0.01, 0.0, 0.0, 0.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`speed_at_true`] is the plain call.
///
/// # References
///
/// - Same method as [`speed_at_true`]; see its references.
/// - Status: complete.
pub fn speed_at_true_propagate<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    correlation: Option<&[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    speed_at_true_core(values, std_dev, correlation, false)
}

/// [`speed_at_true`] for numbers with an uncertainty. Use it to carry the uncertainty of the inputs to the speed.
///
/// # Usage
///
/// Wrap each real input in `Measured`, in the order of [`speed_at_true`].
///
/// # Errors
///
/// As [`speed_at_true_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::classical::speed_at_true_u;
/// use ricemath_orbit::uncertain::Measured;
/// let r = speed_at_true_u(Measured::new(1.0_f64, 0.01).unwrap(), Measured::exact(0.3), Measured::exact(0.4), Measured::exact(1.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`speed_at_true`] is the plain call.
///
/// # References
///
/// - Same method as [`speed_at_true`]; see its references.
/// - Status: complete.
pub fn speed_at_true_u<T: Float>(
    p: Measured<T>,
    e: Measured<T>,
    nu: Measured<T>,
    mu: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m = [p, e, nu, mu];
    speed_at_true_core(m.map(|x| x.value()), m.map(|x| x.std_dev()), None, true).map(|p| p.output)
}

/// [`true_at_radius`] with a gradient and a standard deviation. Use it when you need the gradient too.
///
/// # Usage
///
/// Pass values and standard deviations in the order `p, e, r`. The gradient holds the
/// partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Unavailable`]
/// and [`UncertainError::Plain`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::classical::true_at_radius_propagate;
/// let p = true_at_radius_propagate([1.0_f64, 0.5, 1.2], [0.01, 0.0, 0.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`true_at_radius`] is the plain call.
///
/// # References
///
/// - Same method as [`true_at_radius`]; see its references.
/// - Status: complete.
pub fn true_at_radius_propagate<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    true_at_radius_core(values, std_dev, correlation, false)
}

/// [`true_at_radius`] for numbers with an uncertainty. Use it to carry the uncertainty of the inputs to the true anomaly.
///
/// # Usage
///
/// Wrap each real input in `Measured`, in the order of [`true_at_radius`].
///
/// # Errors
///
/// As [`true_at_radius_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::classical::true_at_radius_u;
/// use ricemath_orbit::uncertain::Measured;
/// let r = true_at_radius_u(Measured::new(1.0_f64, 0.01).unwrap(), Measured::exact(0.5), Measured::exact(1.2)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`true_at_radius`] is the plain call.
///
/// # References
///
/// - Same method as [`true_at_radius`]; see its references.
/// - Status: complete.
pub fn true_at_radius_u<T: Float>(
    p: Measured<T>,
    e: Measured<T>,
    r: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m = [p, e, r];
    true_at_radius_core(m.map(|x| x.value()), m.map(|x| x.std_dev()), None, true).map(|p| p.output)
}

/// The six outputs of [`classical_to_delaunay_u`]: each is available or has a reason.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DelaunayU<T> {
    /// Action `L`.
    pub big_l: Field<T>,
    /// Action `G`.
    pub big_g: Field<T>,
    /// Action `H`.
    pub big_h: Field<T>,
    /// Mean anomaly `l`.
    pub l: Field<T>,
    /// Angle `g` (argument of periapsis).
    pub g: Field<T>,
    /// Angle `h` (right ascension of the node).
    pub h: Field<T>,
}

/// The six outputs of [`classical_to_delaunay_propagate`], each with its gradient.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DelaunayPropagated<T, const N: usize> {
    /// Action `L`.
    pub big_l: PropField<T, N>,
    /// Action `G`.
    pub big_g: PropField<T, N>,
    /// Action `H`.
    pub big_h: PropField<T, N>,
    /// Mean anomaly `l`.
    pub l: PropField<T, N>,
    /// Angle `g`.
    pub g: PropField<T, N>,
    /// Angle `h`.
    pub h: PropField<T, N>,
}

/// The six outputs of [`delaunay_to_classical_u`]: each is available or has a reason.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClassicalU<T> {
    /// Semi-latus rectum.
    pub p: Field<T>,
    /// Eccentricity.
    pub e: Field<T>,
    /// Inclination.
    pub i: Field<T>,
    /// Right ascension of the node.
    pub raan: Field<T>,
    /// Argument of periapsis.
    pub argp: Field<T>,
    /// True anomaly.
    pub nu: Field<T>,
}

/// The six outputs of [`delaunay_to_classical_propagate`], each with its gradient.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClassicalPropagated<T, const N: usize> {
    /// Semi-latus rectum.
    pub p: PropField<T, N>,
    /// Eccentricity.
    pub e: PropField<T, N>,
    /// Inclination.
    pub i: PropField<T, N>,
    /// Right ascension of the node.
    pub raan: PropField<T, N>,
    /// Argument of periapsis.
    pub argp: PropField<T, N>,
    /// True anomaly.
    pub nu: PropField<T, N>,
}

pub(crate) fn to_field<T: Float, const N: usize>(x: PropField<T, N>) -> Field<T> {
    x.map(|q| Uncertain { ..q.output })
}

fn delaunay_core<T: Float>(
    values: [T; 7],
    std_dev: [T; 7],
    correlation: Option<&[[T; 7]; 7]>,
    mask: bool,
) -> Result<DelaunayPropagated<T, 7>, UncertainError> {
    let names = ["p", "e", "i", "raan", "argp", "nu", "mu"];
    prep(&std_dev, &names, correlation)?;
    let [p, e, i, raan, argp, nu, mu] = values;
    let plain = classical_to_delaunay(
        Classical {
            p,
            e,
            i,
            raan,
            argp,
            nu,
        },
        mu,
    )?;
    let (dp, de, di, dn, dm) = (
        D::<T, 7>::var(p, 0),
        D::var(e, 1),
        D::var(i, 2),
        D::var(nu, 5),
        D::var(mu, 6),
    );
    let big_g = dm.sqrt() * dp.sqrt();
    let big_l = big_g / ((D::c(T::ONE) - de) * (D::c(T::ONE) + de)).sqrt();
    let big_h = big_g * di.cos();
    let (_, gn, ge) = mean_slopes(nu, e)?;
    let l = D {
        v: plain.l,
        g: (D::c(gn) * dn + D::c(ge) * de).g,
    };
    let warning = near("e", e, std_dev[1], Some(T::ZERO), Some(T::ONE))
        .or(near("i", i, std_dev[2], Some(T::ZERO), None))
        .or(warn_if(i + T::TWO * std_dev[2] > T::PI, "i"));
    let f = |v: T, d: D<T, 7>| finish(v, d.g, &std_dev, &names, correlation, mask, warning);
    Ok(DelaunayPropagated {
        big_l: f(plain.big_l, big_l),
        big_g: f(plain.big_g, big_g),
        big_h: f(plain.big_h, big_h),
        l: f(plain.l, l),
        g: f(plain.g, D::var(argp, 4)),
        h: f(plain.h, D::var(raan, 3)),
    })
}

/// [`classical_to_delaunay`] with a gradient and a standard deviation for each output. Use it when you need the gradient too.
///
/// # Usage
///
/// Pass values and standard deviations in the order `p`, `e`, `i`, `raan`, `argp`, `nu`, `mu`.
/// Each gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] and [`UncertainError::Plain`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::classical::classical_to_delaunay_propagate;
/// let v = [1.0_f64, 0.1, 0.5, 0.3, 0.2, 0.4, 1.0];
/// let s = [0.01, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
/// let d = classical_to_delaunay_propagate(v, s, None).unwrap();
/// assert!(d.big_g.unwrap().output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`classical_to_delaunay`] is the plain call.
///
/// # References
///
/// - Same method as [`classical_to_delaunay`]; see its references.
/// - Status: complete.
pub fn classical_to_delaunay_propagate<T: Float>(
    values: [T; 7],
    std_dev: [T; 7],
    correlation: Option<&[[T; 7]; 7]>,
) -> Result<DelaunayPropagated<T, 7>, UncertainError> {
    delaunay_core(values, std_dev, correlation, false)
}

/// [`classical_to_delaunay`] for numbers with an uncertainty. Use it to carry the uncertainty of the elements to the Delaunay variables.
///
/// # Usage
///
/// Wrap each real input in `Measured`, in the order of [`classical_to_delaunay`] (the fields of
/// the elements, then `mu`).
///
/// # Errors
///
/// As [`classical_to_delaunay_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::classical::classical_to_delaunay_u;
/// use ricemath_orbit::uncertain::Measured;
/// let x = Measured::exact;
/// let d = classical_to_delaunay_u(
///     Measured::new(1.0_f64, 0.01).unwrap(), x(0.1), x(0.5), x(0.3), x(0.2), x(0.4), x(1.0),
/// ).unwrap();
/// assert!(d.big_g.unwrap().std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`classical_to_delaunay`] is the plain call.
///
/// # References
///
/// - Same method as [`classical_to_delaunay`]; see its references.
/// - Status: complete.
pub fn classical_to_delaunay_u<T: Float>(
    p: Measured<T>,
    e: Measured<T>,
    i: Measured<T>,
    raan: Measured<T>,
    argp: Measured<T>,
    nu: Measured<T>,
    mu: Measured<T>,
) -> Result<DelaunayU<T>, UncertainError> {
    let m = [p, e, i, raan, argp, nu, mu];
    let s = delaunay_core(m.map(|x| x.value()), m.map(|x| x.std_dev()), None, true)?;
    Ok(DelaunayU {
        big_l: to_field(s.big_l),
        big_g: to_field(s.big_g),
        big_h: to_field(s.big_h),
        l: to_field(s.l),
        g: to_field(s.g),
        h: to_field(s.h),
    })
}

fn delaunay_inverse_core<T: Float>(
    values: [T; 7],
    std_dev: [T; 7],
    correlation: Option<&[[T; 7]; 7]>,
    mask: bool,
) -> Result<ClassicalPropagated<T, 7>, UncertainError> {
    let names = ["big_l", "big_g", "big_h", "l", "g", "h", "mu"];
    prep(&std_dev, &names, correlation)?;
    let [big_l, big_g, big_h, l, g, h, mu] = values;
    let plain = delaunay_to_classical(
        Delaunay {
            big_l,
            big_g,
            big_h,
            l,
            g,
            h,
        },
        mu,
    )?;
    let (dl, dg, dh, dm) = (
        D::<T, 7>::var(big_l, 0),
        D::var(big_g, 1),
        D::var(big_h, 2),
        D::var(mu, 6),
    );
    let ratio = dg / dl;
    let one_d = D::c(T::ONE);
    let e = ((dl - dg) / dl).sqrt() * (one_d + ratio).sqrt();
    let root_p = dg / dm.sqrt();
    let p = root_p * root_p;
    let cosine = dh / dg;
    let sine = ((dg - dh.abs()) / dg).sqrt() * (one_d + cosine.abs()).sqrt();
    let incl = sine.atan2(cosine);
    let (gl, ge) = true_slopes(l, plain.e)?;
    let nu = D {
        v: plain.nu,
        g: (D::c(gl) * D::var(l, 3) + D::c(ge) * e).g,
    };
    let sd_ratio = std_dev_of(&ratio.g, &std_dev, correlation);
    let sd_cos = std_dev_of(&cosine.g, &std_dev, correlation);
    let warning = warn_if(ratio.v + T::TWO * sd_ratio >= T::ONE, "big_g")
        .or(warn_if(cosine.v.abs() + T::TWO * sd_cos >= T::ONE, "big_h"))
        .or(near("big_l", big_l, std_dev[0], Some(T::ZERO), None))
        .or(near("big_g", big_g, std_dev[1], Some(T::ZERO), None));
    let f = |v: T, d: D<T, 7>| finish(v, d.g, &std_dev, &names, correlation, mask, warning);
    Ok(ClassicalPropagated {
        p: f(plain.p, p),
        e: f(plain.e, e),
        i: f(plain.i, incl),
        raan: f(plain.raan, D::var(h, 5)),
        argp: f(plain.argp, D::var(g, 4)),
        nu: f(plain.nu, nu),
    })
}

/// [`delaunay_to_classical`] with a gradient and a standard deviation for each output. Use it when you need the gradient too.
///
/// # Usage
///
/// Pass values and standard deviations in the order `big_l`, `big_g`, `big_h`, `l`, `g`, `h`, `mu`.
/// Each gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] and [`UncertainError::Plain`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::classical::delaunay_to_classical_propagate;
/// let v = [1.0_f64, 0.9, 0.5, 0.4, 0.2, 0.3, 1.0];
/// let s = [0.0, 0.01, 0.0, 0.0, 0.0, 0.0, 0.0];
/// let c = delaunay_to_classical_propagate(v, s, None).unwrap();
/// assert!(c.p.unwrap().output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`delaunay_to_classical`] is the plain call.
///
/// # References
///
/// - Same method as [`delaunay_to_classical`]; see its references.
/// - Status: complete.
pub fn delaunay_to_classical_propagate<T: Float>(
    values: [T; 7],
    std_dev: [T; 7],
    correlation: Option<&[[T; 7]; 7]>,
) -> Result<ClassicalPropagated<T, 7>, UncertainError> {
    delaunay_inverse_core(values, std_dev, correlation, false)
}

/// [`delaunay_to_classical`] for numbers with an uncertainty. Use it to carry the uncertainty of the Delaunay variables to the elements.
///
/// # Usage
///
/// Wrap each real input in `Measured`, in the order of [`delaunay_to_classical`] (the fields of
/// the Delaunay variables, then `mu`).
///
/// # Errors
///
/// As [`delaunay_to_classical_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::classical::delaunay_to_classical_u;
/// use ricemath_orbit::uncertain::Measured;
/// let x = Measured::exact;
/// let c = delaunay_to_classical_u(
///     x(1.0_f64), Measured::new(0.9, 0.01).unwrap(), x(0.5), x(0.4), x(0.2), x(0.3), x(1.0),
/// ).unwrap();
/// assert!(c.p.unwrap().std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`delaunay_to_classical`] is the plain call.
///
/// # References
///
/// - Same method as [`delaunay_to_classical`]; see its references.
/// - Status: complete.
pub fn delaunay_to_classical_u<T: Float>(
    big_l: Measured<T>,
    big_g: Measured<T>,
    big_h: Measured<T>,
    l: Measured<T>,
    g: Measured<T>,
    h: Measured<T>,
    mu: Measured<T>,
) -> Result<ClassicalU<T>, UncertainError> {
    let m = [big_l, big_g, big_h, l, g, h, mu];
    let s = delaunay_inverse_core(m.map(|x| x.value()), m.map(|x| x.std_dev()), None, true)?;
    Ok(ClassicalU {
        p: to_field(s.p),
        e: to_field(s.e),
        i: to_field(s.i),
        raan: to_field(s.raan),
        argp: to_field(s.argp),
        nu: to_field(s.nu),
    })
}
