//! The uncertain forms (`_u` and `_propagate`) of the functions of [`crate::maneuver`].
//!
//! The value is the plain result, bit for bit. The derivatives are exact (forward mode, chain
//! rule through the same formulas as the plain code). A result whose derivative is not finite for
//! an input with a standard deviation is unavailable, with a reason that names the input.

use crate::dual::{D, PropField, finish};
use crate::float::Float;
use crate::maneuver::{
    bielliptic, combined_plane_change, departure_delta_v, hohmann, phasing, plane_change,
    rendezvous_phase_angle,
};
use crate::uncertain::{
    Field, Measured, Propagated, Unavailable, Uncertain, UncertainError, Warning,
    check_correlation, check_std_devs, near, seam_gradient, side_combinations, std_dev_of, warn_if,
};

/// The three outputs of [`hohmann_u`] and [`phasing_u`]: each is available or has a reason.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HohmannU<T> {
    /// First burn.
    pub dv1: Field<T>,
    /// Second burn.
    pub dv2: Field<T>,
    /// Time of flight.
    pub tof: Field<T>,
}

/// The outputs of [`bielliptic_u`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BiEllipticU<T> {
    /// First burn.
    pub dv1: Field<T>,
    /// Second burn.
    pub dv2: Field<T>,
    /// Third burn.
    pub dv3: Field<T>,
    /// Time of flight.
    pub tof: Field<T>,
}

/// The outputs of [`hohmann_propagate`] and [`phasing_propagate`], each with its gradient.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HohmannPropagated<T, const N: usize> {
    /// First burn.
    pub dv1: PropField<T, N>,
    /// Second burn.
    pub dv2: PropField<T, N>,
    /// Time of flight.
    pub tof: PropField<T, N>,
}

/// The outputs of [`bielliptic_propagate`], each with its gradient.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BiEllipticPropagated<T, const N: usize> {
    /// First burn.
    pub dv1: PropField<T, N>,
    /// Second burn.
    pub dv2: PropField<T, N>,
    /// Third burn.
    pub dv3: PropField<T, N>,
    /// Time of flight.
    pub tof: PropField<T, N>,
}

const SEAM_JUMP: &str =
    "the output jumps across a formula seam within 2 standard deviations of the nominal point";

type P<T, const N: usize> = Result<Propagated<T, N>, UncertainError>;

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

fn single<T: Float, const N: usize>(f: PropField<T, N>) -> P<T, N> {
    f.map_err(UncertainError::Unavailable)
}

fn lo0<T: Float>(name: &'static str, v: T, s: T) -> Option<Warning> {
    near(name, v, s, Some(T::ZERO), None)
}

fn out<T>(f: &Result<Propagated<T, 3>, Unavailable>) -> Field<T>
where
    T: Float,
{
    f.map(|p| p.output)
}

fn out4<T: Float>(f: &PropField<T, 4>) -> Field<T> {
    f.map(|p| p.output)
}

// ---- hohmann -------------------------------------------------------------------------------

const HOHMANN_NAMES: [&str; 3] = ["r1", "r2", "mu"];

fn hohmann_d<T: Float>(r1: D<T, 3>, r2: D<T, 3>, mu: D<T, 3>) -> [D<T, 3>; 3] {
    let c = D::c;
    let s = r1 + r2;
    let d = (r2 - r1) / s;
    let q_to = (c(T::TWO) * r2 / s).sqrt();
    let q_from = (c(T::TWO) * r1 / s).sqrt();
    let dv1 = (mu / r1).sqrt() * d / (q_to + c(T::ONE));
    let dv2 = (mu / r2).sqrt() * d / (c(T::ONE) + q_from);
    let a = s * c(T::HALF);
    let tof = c(T::PI) * a * (a / mu).sqrt();
    [dv1, dv2, tof]
}

fn hohmann_core<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
    mask: bool,
) -> Result<HohmannPropagated<T, 3>, UncertainError> {
    prepare(&std_dev, &HOHMANN_NAMES, correlation)?;
    let [r1, r2, mu] = values;
    let [s1, s2, s3] = std_dev;
    let p = hohmann(r1, r2, mu)?;
    let [a, b, t] = hohmann_d(D::var(r1, 0), D::var(r2, 1), D::var(mu, 2));
    let w = lo0("r1", r1, s1)
        .or(lo0("r2", r2, s2))
        .or(lo0("mu", mu, s3));
    let f = |v: T, d: D<T, 3>| finish(v, d.g, &std_dev, &["r1", "r2", "mu"], correlation, mask, w);
    Ok(HohmannPropagated {
        dv1: f(p.dv1, a),
        dv2: f(p.dv2, b),
        tof: f(p.tof, t),
    })
}

/// [`hohmann`] with a gradient and a standard deviation for each output. Use it when you need the gradient too.
///
/// # Usage
///
/// Pass values and standard deviations in the order `r1`, `r2`, `mu`. The gradient of each output
/// holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] and [`UncertainError::Plain`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::maneuver::hohmann_propagate;
/// let p = hohmann_propagate([1.0_f64, 2.0, 1.0], [0.01, 0.0, 0.0], None).unwrap();
/// assert!(p.dv1.unwrap().output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`hohmann`] is the plain call.
///
/// # References
///
/// - Same method as [`hohmann`]; see its references.
/// - Status: complete.
pub fn hohmann_propagate<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<HohmannPropagated<T, 3>, UncertainError> {
    hohmann_core(values, std_dev, correlation, false)
}

/// [`hohmann`] for numbers with an uncertainty. Use it with one [`Measured`] for each input.
///
/// # Usage
///
/// Wrap each real input in `Measured`, in the order of [`hohmann`]. Use `Measured::exact` for an exact input.
///
/// # Errors
///
/// As [`hohmann_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::maneuver::hohmann_u;
/// use ricemath_orbit::uncertain::Measured;
/// let r = hohmann_u(Measured::new(1.0_f64, 0.01).unwrap(), Measured::exact(2.0), Measured::exact(1.0)).unwrap();
/// assert!(r.dv1.unwrap().std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`hohmann`] is the plain call; [`hohmann_propagate`] also gives the gradient.
///
/// # References
///
/// - Same method as [`hohmann`]; see its references.
/// - Status: complete.
pub fn hohmann_u<T: Float>(
    r1: Measured<T>,
    r2: Measured<T>,
    mu: Measured<T>,
) -> Result<HohmannU<T>, UncertainError> {
    let p = hohmann_core(
        [r1.value(), r2.value(), mu.value()],
        [r1.std_dev(), r2.std_dev(), mu.std_dev()],
        None,
        true,
    )?;
    Ok(HohmannU {
        dv1: out(&p.dv1),
        dv2: out(&p.dv2),
        tof: out(&p.tof),
    })
}

// ---- bielliptic ----------------------------------------------------------------------------

const BIELLIPTIC_NAMES: [&str; 4] = ["r1", "rb", "r2", "mu"];

fn bielliptic_d<T: Float>(r1: D<T, 4>, rb: D<T, 4>, r2: D<T, 4>, mu: D<T, 4>) -> [D<T, 4>; 4] {
    let c = D::c;
    let s = r1 + rb;
    let d = (rb - r1) / s;
    let q_to = (c(T::TWO) * rb / s).sqrt();
    let dv1 = (mu / r1).sqrt() * d / (q_to + c(T::ONE));
    let x = r2 / (r2 + rb);
    let y = r1 / (r1 + rb);
    let gap = rb * (r2 - r1) / ((r2 + rb) * (r1 + rb));
    let dv2 = (c(T::TWO) * mu / rb).sqrt() * gap / (x.sqrt() + y.sqrt());
    let q_rb = (c(T::TWO) * rb / (r2 + rb)).sqrt();
    let dv3 = -((mu / r2).sqrt() * (rb - r2) / (r2 + rb) / (c(T::ONE) + q_rb));
    let a1 = (r1 + rb) * c(T::HALF);
    let a2 = (r2 + rb) * c(T::HALF);
    let tof = c(T::PI) * (a1 * (a1 / mu).sqrt() + a2 * (a2 / mu).sqrt());
    [dv1, dv2, dv3, tof]
}

fn bielliptic_core<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    correlation: Option<&[[T; 4]; 4]>,
    mask: bool,
) -> Result<BiEllipticPropagated<T, 4>, UncertainError> {
    prepare(&std_dev, &BIELLIPTIC_NAMES, correlation)?;
    let [r1, rb, r2, mu] = values;
    let [s1, sb, s2, sm] = std_dev;
    let p = bielliptic(r1, rb, r2, mu)?;
    let [a, b, c, t] = bielliptic_d(D::var(r1, 0), D::var(rb, 1), D::var(r2, 2), D::var(mu, 3));
    // The domain edge rb = max(r1, r2): near when rb - 2 s_rb or r +/- 2 s reach it.
    let big = r1.max(r2);
    let w = lo0("r1", r1, s1)
        .or(lo0("r2", r2, s2))
        .or(lo0("mu", mu, sm))
        .or(near("rb", rb, sb, Some(big), None))
        .or(warn_if(r1 + T::TWO * s1 >= rb, "r1"))
        .or(warn_if(r2 + T::TWO * s2 >= rb, "r2"));
    let f = |v: T, d: D<T, 4>| {
        finish(
            v,
            d.g,
            &std_dev,
            &["r1", "rb", "r2", "mu"],
            correlation,
            mask,
            w,
        )
    };
    Ok(BiEllipticPropagated {
        dv1: f(p.dv1, a),
        dv2: f(p.dv2, b),
        dv3: f(p.dv3, c),
        tof: f(p.tof, t),
    })
}

/// [`bielliptic`] with a gradient and a standard deviation for each output. Use it when you need the gradient too.
///
/// # Usage
///
/// Pass values and standard deviations in the order `r1`, `rb`, `r2`, `mu`.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] and [`UncertainError::Plain`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::maneuver::bielliptic_propagate;
/// let p = bielliptic_propagate([1.0_f64, 5.0, 3.0, 1.0], [0.01, 0.0, 0.0, 0.0], None).unwrap();
/// assert!(p.dv1.unwrap().output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`bielliptic`] is the plain call.
///
/// # References
///
/// - Same method as [`bielliptic`]; see its references.
/// - Status: complete.
pub fn bielliptic_propagate<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    correlation: Option<&[[T; 4]; 4]>,
) -> Result<BiEllipticPropagated<T, 4>, UncertainError> {
    bielliptic_core(values, std_dev, correlation, false)
}

/// [`bielliptic`] for numbers with an uncertainty. Use it with one [`Measured`] for each input.
///
/// # Usage
///
/// Wrap each real input in `Measured`, in the order of [`bielliptic`]. Use `Measured::exact` for an exact input.
///
/// # Errors
///
/// As [`bielliptic_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::maneuver::bielliptic_u;
/// use ricemath_orbit::uncertain::Measured;
/// let m = |v| Measured::exact(v);
/// let r = bielliptic_u(Measured::new(1.0_f64, 0.01).unwrap(), m(5.0), m(3.0), m(1.0)).unwrap();
/// assert!(r.dv1.unwrap().std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`bielliptic`] is the plain call; [`bielliptic_propagate`] also gives the gradient.
///
/// # References
///
/// - Same method as [`bielliptic`]; see its references.
/// - Status: complete.
pub fn bielliptic_u<T: Float>(
    r1: Measured<T>,
    rb: Measured<T>,
    r2: Measured<T>,
    mu: Measured<T>,
) -> Result<BiEllipticU<T>, UncertainError> {
    let p = bielliptic_core(
        [r1.value(), rb.value(), r2.value(), mu.value()],
        [r1.std_dev(), rb.std_dev(), r2.std_dev(), mu.std_dev()],
        None,
        true,
    )?;
    Ok(BiEllipticU {
        dv1: out4(&p.dv1),
        dv2: out4(&p.dv2),
        dv3: out4(&p.dv3),
        tof: out4(&p.tof),
    })
}

// ---- plane_change --------------------------------------------------------------------------

fn plane_change_core<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
    mask: bool,
) -> P<T, 2> {
    prepare(&std_dev, &["v", "angle"], correlation)?;
    let [v, angle] = values;
    let plain = plane_change(v, angle)?;
    let (dv, da) = (D::<T, 2>::var(v, 0), D::<T, 2>::var(angle, 1));
    let d = D::c(T::TWO) * dv * (da * D::c(T::HALF)).sin();
    let w =
        lo0("v", v, std_dev[0]).or(near("angle", angle, std_dev[1], Some(T::ZERO), Some(T::PI)));
    single(finish(
        plain,
        d.g,
        &std_dev,
        &["v", "angle"],
        correlation,
        mask,
        w,
    ))
}

/// [`plane_change`] with a gradient and a standard deviation. Use it when you need the gradient too.
///
/// # Usage
///
/// Pass values and standard deviations in the order `v`, `angle`.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::maneuver::plane_change_propagate;
/// let p = plane_change_propagate([7.0_f64, 0.5], [0.01, 0.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`plane_change`] is the plain call.
///
/// # References
///
/// - Same method as [`plane_change`]; see its references.
/// - Status: complete.
pub fn plane_change_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> P<T, 2> {
    plane_change_core(values, std_dev, correlation, false)
}

/// [`plane_change`] for numbers with an uncertainty. Use it with one [`Measured`] for each input.
///
/// # Usage
///
/// Wrap each real input in `Measured`, in the order of [`plane_change`]. Use `Measured::exact` for an exact input.
///
/// # Errors
///
/// As [`plane_change_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::maneuver::plane_change_u;
/// use ricemath_orbit::uncertain::Measured;
/// let r = plane_change_u(Measured::new(7.0_f64, 0.01).unwrap(), Measured::exact(0.5)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`plane_change`] is the plain call; [`plane_change_propagate`] also gives the gradient.
///
/// # References
///
/// - Same method as [`plane_change`]; see its references.
/// - Status: complete.
pub fn plane_change_u<T: Float>(
    v: Measured<T>,
    angle: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    plane_change_core(
        [v.value(), angle.value()],
        [v.std_dev(), angle.std_dev()],
        None,
        true,
    )
    .map(|p| p.output)
}

// ---- combined_plane_change -----------------------------------------------------------------

fn combined_core<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
    mask: bool,
) -> P<T, 3> {
    let names = ["v1", "v2", "angle"];
    prepare(&std_dev, &names, correlation)?;
    let [v1, v2, angle] = values;
    let plain = combined_plane_change(v1, v2, angle)?;
    let x1 = D::<T, 3>::var(v1, 0);
    let x2 = D::<T, 3>::var(v2, 1);
    let xa = D::<T, 3>::var(angle, 2);
    let lateral = D::c(T::TWO) * (x1 * x2).sqrt() * (xa * D::c(T::HALF)).sin();
    let diff = x1 - x2;
    let h = diff.hypot(lateral);
    // Corner at v1 = v2 and angle = 0 (the norm of a pair): the sides are the two signs of the
    // difference term. Both sides have value 0 at the seam, so the step is 0.
    let sd =
        std_dev_of(&diff.g, &std_dev, correlation) + std_dev_of(&lateral.g, &std_dev, correlation);
    let gradient = if plain <= T::TWO * sd {
        let [a0, a1, a2] = diff.g;
        let [l0, l1, l2] = lateral.g;
        // Two near seams (the sign of each term of the norm): four combinations of sides.
        let sides = side_combinations(
            &[[a0, a1, a2], [-a0, -a1, -a2]],
            &[[l0, l1, l2], [-l0, -l1, -l2]],
        );
        seam_gradient(&sides, T::ZERO, &std_dev, correlation, SEAM_JUMP)
            .map_err(UncertainError::Unavailable)?
    } else {
        h.g
    };
    let w = lo0("v1", v1, std_dev[0])
        .or(lo0("v2", v2, std_dev[1]))
        .or(near("angle", angle, std_dev[2], Some(T::ZERO), Some(T::PI)));
    single(finish(
        plain,
        gradient,
        &std_dev,
        &names,
        correlation,
        mask,
        w,
    ))
}

/// [`combined_plane_change`] with a gradient and a standard deviation. Use it when you need the gradient too.
///
/// # Usage
///
/// Pass values and standard deviations in the order `v1`, `v2`, `angle`. The result is
/// at and near `v1 = v2` with `angle = 0` (a corner) the larger standard deviation of the two sides is used.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`]
/// and [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::maneuver::combined_plane_change_propagate;
/// let p = combined_plane_change_propagate([7.0_f64, 5.0, 0.5], [0.01, 0.0, 0.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`combined_plane_change`] is the plain call.
///
/// # References
///
/// - Same method as [`combined_plane_change`]; see its references.
/// - Status: complete.
pub fn combined_plane_change_propagate<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> P<T, 3> {
    combined_core(values, std_dev, correlation, false)
}

/// [`combined_plane_change`] for numbers with an uncertainty. Use it with one [`Measured`] for each input.
///
/// # Usage
///
/// Wrap each real input in `Measured`, in the order of [`combined_plane_change`]. Use `Measured::exact` for an exact input.
///
/// # Errors
///
/// As [`combined_plane_change_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::maneuver::combined_plane_change_u;
/// use ricemath_orbit::uncertain::Measured;
/// let r = combined_plane_change_u(Measured::new(7.0_f64, 0.01).unwrap(), Measured::exact(5.0), Measured::exact(0.5)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`combined_plane_change`] is the plain call; [`combined_plane_change_propagate`] also gives the gradient.
///
/// # References
///
/// - Same method as [`combined_plane_change`]; see its references.
/// - Status: complete.
pub fn combined_plane_change_u<T: Float>(
    v1: Measured<T>,
    v2: Measured<T>,
    angle: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    combined_core(
        [v1.value(), v2.value(), angle.value()],
        [v1.std_dev(), v2.std_dev(), angle.std_dev()],
        None,
        true,
    )
    .map(|p| p.output)
}

// ---- departure_delta_v ---------------------------------------------------------------------

fn departure_core<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
    mask: bool,
) -> P<T, 3> {
    let names = ["r", "v_inf", "mu"];
    prepare(&std_dev, &names, correlation)?;
    let [r, v_inf, mu] = values;
    let plain = departure_delta_v(r, v_inf, mu)?;
    let c = D::<T, 3>::c;
    let (xr, xv, xm) = (D::var(r, 0), D::var(v_inf, 1), D::var(mu, 2));
    let circular = (xm / xr).sqrt();
    let hyperbolic = xv.hypot(c(T::TWO).sqrt() * circular);
    let ratio = circular / hyperbolic;
    let d = (xv * (xv / hyperbolic) + circular * ratio) / (c(T::ONE) + ratio);
    let w = lo0("r", r, std_dev[0])
        .or(lo0("v_inf", v_inf, std_dev[1]))
        .or(lo0("mu", mu, std_dev[2]));
    single(finish(plain, d.g, &std_dev, &names, correlation, mask, w))
}

/// [`departure_delta_v`] with a gradient and a standard deviation. Use it when you need the gradient too.
///
/// # Usage
///
/// Pass values and standard deviations in the order `r`, `v_inf`, `mu`.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::maneuver::departure_delta_v_propagate;
/// let p = departure_delta_v_propagate([1.0_f64, 0.5, 1.0], [0.01, 0.0, 0.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`departure_delta_v`] is the plain call.
///
/// # References
///
/// - Same method as [`departure_delta_v`]; see its references.
/// - Status: complete.
pub fn departure_delta_v_propagate<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> P<T, 3> {
    departure_core(values, std_dev, correlation, false)
}

/// [`departure_delta_v`] for numbers with an uncertainty. Use it with one [`Measured`] for each input.
///
/// # Usage
///
/// Wrap each real input in `Measured`, in the order of [`departure_delta_v`]. Use `Measured::exact` for an exact input.
///
/// # Errors
///
/// As [`departure_delta_v_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::maneuver::departure_delta_v_u;
/// use ricemath_orbit::uncertain::Measured;
/// let r = departure_delta_v_u(Measured::new(1.0_f64, 0.01).unwrap(), Measured::exact(0.5), Measured::exact(1.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`departure_delta_v`] is the plain call; [`departure_delta_v_propagate`] also gives the gradient.
///
/// # References
///
/// - Same method as [`departure_delta_v`]; see its references.
/// - Status: complete.
pub fn departure_delta_v_u<T: Float>(
    r: Measured<T>,
    v_inf: Measured<T>,
    mu: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    departure_core(
        [r.value(), v_inf.value(), mu.value()],
        [r.std_dev(), v_inf.std_dev(), mu.std_dev()],
        None,
        true,
    )
    .map(|p| p.output)
}

// ---- phasing -------------------------------------------------------------------------------

fn phasing_core<T: Float>(
    values: [T; 3],
    revs: u32,
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
    mask: bool,
) -> Result<HohmannPropagated<T, 3>, UncertainError> {
    let names = ["r", "phase", "mu"];
    prepare(&std_dev, &names, correlation)?;
    let [r, phase, mu] = values;
    let p = phasing(r, phase, revs, mu)?;
    let [lo1, lo2, hi1, hi2] = revs.to_le_bytes();
    let turns = T::from(u16::from_le_bytes([hi1, hi2])) * T::from(256) * T::from(256)
        + T::from(u16::from_le_bytes([lo1, lo2]));
    let c = D::<T, 3>::c;
    let (xr, xp, xm) = (D::var(r, 0), D::var(phase, 1), D::var(mu, 2));
    let fraction = -xp / c(T::TAU * turns);
    let gap = (-c(T::TWO / T::from(3)) * fraction.ln_1p()).exp_m1();
    let circular = (xm / xr).sqrt();
    let signed = circular * gap / ((c(T::ONE) - gap).sqrt() + c(T::ONE));
    let dv = circular * gap.abs() / ((c(T::ONE) - gap).sqrt() + c(T::ONE));
    let tof = (c(T::TAU * turns) - xp) * xr / circular;
    // Corner at phase = 0 (absolute value of the burn): the sides are the two signs of the signed
    // burn, with step 0. The larger standard deviation of the two sides is used.
    let sp = std_dev[1];
    let mut dv_g = dv.g;
    if sp > T::ZERO && phase.abs() <= T::TWO * sp {
        let [s0, s1, s2] = signed.g;
        let sides = [[s0, s1, s2], [-s0, -s1, -s2]];
        dv_g = seam_gradient(&sides, T::ZERO, &std_dev, correlation, SEAM_JUMP)
            .map_err(UncertainError::Unavailable)?;
    }
    let dv = D { g: dv_g, ..dv };
    let w = lo0("r", r, std_dev[0])
        .or(lo0("mu", mu, std_dev[2]))
        .or(warn_if(
            phase.abs() <= T::TWO * sp || phase.abs() + T::TWO * sp >= T::TAU,
            "phase",
        ));
    let f = |v: T, d: D<T, 3>| finish(v, d.g, &std_dev, &names, correlation, mask, w);
    Ok(HohmannPropagated {
        dv1: f(p.dv1, dv),
        dv2: f(p.dv2, dv),
        tof: f(p.tof, tof),
    })
}

/// [`phasing`] with a gradient and a standard deviation for each output. Use it when you need the gradient too.
///
/// # Usage
///
/// Pass values and standard deviations in the order `r`, `phase`, `mu`; the integer `revs` stays
/// plain and is never differentiated. At `phase = 0` the burn has a corner (an absolute value);
/// the result then has the `near_limit` warning.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::maneuver::phasing_propagate;
/// let p = phasing_propagate([1.0_f64, 0.5, 1.0], 1, [0.01, 0.0, 0.0], None).unwrap();
/// assert!(p.tof.unwrap().output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`phasing`] is the plain call.
///
/// # References
///
/// - Same method as [`phasing`]; see its references.
/// - Status: complete.
pub fn phasing_propagate<T: Float>(
    values: [T; 3],
    revs: u32,
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<HohmannPropagated<T, 3>, UncertainError> {
    phasing_core(values, revs, std_dev, correlation, false)
}

/// [`phasing`] for numbers with an uncertainty. Use it with one [`Measured`] for each input.
///
/// # Usage
///
/// Wrap each real input in `Measured`, in the order of [`phasing`]. Use `Measured::exact` for an exact input.
///
/// # Errors
///
/// As [`phasing_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::maneuver::phasing_u;
/// use ricemath_orbit::uncertain::Measured;
/// let r = phasing_u(Measured::new(1.0_f64, 0.01).unwrap(), Measured::exact(0.5), 1, Measured::exact(1.0)).unwrap();
/// assert!(r.tof.unwrap().std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`phasing`] is the plain call; [`phasing_propagate`] also gives the gradient.
///
/// # References
///
/// - Same method as [`phasing`]; see its references.
/// - Status: complete.
pub fn phasing_u<T: Float>(
    r: Measured<T>,
    phase: Measured<T>,
    revs: u32,
    mu: Measured<T>,
) -> Result<HohmannU<T>, UncertainError> {
    let p = phasing_core(
        [r.value(), phase.value(), mu.value()],
        revs,
        [r.std_dev(), phase.std_dev(), mu.std_dev()],
        None,
        true,
    )?;
    Ok(HohmannU {
        dv1: out(&p.dv1),
        dv2: out(&p.dv2),
        tof: out(&p.tof),
    })
}

// ---- rendezvous_phase_angle ----------------------------------------------------------------

fn rendezvous_core<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
    mask: bool,
) -> P<T, 3> {
    let names = ["r1", "r2", "mu"];
    prepare(&std_dev, &names, correlation)?;
    let [r1, r2, mu] = values;
    let plain = rendezvous_phase_angle(r1, r2, mu)?;
    let c = D::<T, 3>::c;
    let (x1, x2) = (D::var(r1, 0), D::var(r2, 1));
    let offset = ((x1 - x2) / x2) * c(T::HALF);
    let d = -c(T::PI) * ((c(T::ONE) + c(T::HALF)) * offset.ln_1p()).exp_m1();
    let w = lo0("r1", r1, std_dev[0])
        .or(lo0("r2", r2, std_dev[1]))
        .or(lo0("mu", mu, std_dev[2]));
    single(finish(plain, d.g, &std_dev, &names, correlation, mask, w))
}

/// [`rendezvous_phase_angle`] with a gradient and a standard deviation. Use it when you need the gradient too.
///
/// # Usage
///
/// Pass values and standard deviations in the order `r1`, `r2`, `mu`. The gradient for `mu` is 0.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Plain`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::maneuver::rendezvous_phase_angle_propagate;
/// let p = rendezvous_phase_angle_propagate([1.0_f64, 2.0, 1.0], [0.01, 0.0, 0.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`rendezvous_phase_angle`] is the plain call.
///
/// # References
///
/// - Same method as [`rendezvous_phase_angle`]; see its references.
/// - Status: complete.
pub fn rendezvous_phase_angle_propagate<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> P<T, 3> {
    rendezvous_core(values, std_dev, correlation, false)
}

/// [`rendezvous_phase_angle`] for numbers with an uncertainty. Use it with one [`Measured`] for each input.
///
/// # Usage
///
/// Wrap each real input in `Measured`, in the order of [`rendezvous_phase_angle`]. Use `Measured::exact` for an exact input.
///
/// # Errors
///
/// As [`rendezvous_phase_angle_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::maneuver::rendezvous_phase_angle_u;
/// use ricemath_orbit::uncertain::Measured;
/// let r = rendezvous_phase_angle_u(Measured::new(1.0_f64, 0.01).unwrap(), Measured::exact(2.0), Measured::exact(1.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`rendezvous_phase_angle`] is the plain call; [`rendezvous_phase_angle_propagate`] also gives the gradient.
///
/// # References
///
/// - Same method as [`rendezvous_phase_angle`]; see its references.
/// - Status: complete.
pub fn rendezvous_phase_angle_u<T: Float>(
    r1: Measured<T>,
    r2: Measured<T>,
    mu: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    rendezvous_core(
        [r1.value(), r2.value(), mu.value()],
        [r1.std_dev(), r2.std_dev(), mu.std_dev()],
        None,
        true,
    )
    .map(|p| p.output)
}
