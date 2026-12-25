//! The uncertain forms (`_u` and `_propagate`) of the functions of [`crate::equinoctial`].
//!
//! The value is the plain result, bit for bit. The derivatives are exact. The Kepler equation in
//! equinoctial longitudes uses its implicit derivative, never the derivative of the loop. The
//! plain functions wrap an angle into `[0, 2 pi)`: within 2 standard deviations of the wrap
//! the output jumps by a whole turn, so the output is unavailable there.

use crate::classical_u::{StatePropagated, StateU};
use crate::dual::{D, finish};
use crate::equinoctial::{
    eccentric_longitude_from_mean, equinoctial_to_state, mean_longitude_from_true,
    true_longitude_from_mean,
};
use crate::float::Float;
use crate::types::Equinoctial;
use crate::uncertain::{
    Measured, Propagated, Unavailable, Uncertain, UncertainError, Warning, check_correlation,
    check_std_devs, near, seam_gradient, std_dev_of, warn_if,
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

/// The warning for an eccentricity `hypot(f, g)` that reaches 1 within 2 standard deviations.
fn ecc_warning<T: Float>(f: T, g: T, sf: T, sg: T) -> Option<Warning> {
    let e = f.hypot(g);
    let s = if e > T::ZERO {
        // Uncorrelated bound of the standard deviation of hypot(f, g).
        ((f * sf) * (f * sf) + (g * sg) * (g * sg)).sqrt() / e
    } else {
        sf.hypot(sg)
    };
    warn_if(e + T::TWO * s >= T::ONE, "f")
}

/// The output jumps by a whole turn when it lies within 2 standard deviations of the wrap.
fn wrap_jump<T: Float>(
    out: T,
    g: [T; 3],
    std_dev: &[T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<[T; 3], UncertainError> {
    let sd = std_dev_of(&g, std_dev, correlation);
    let edge = out.min(T::TAU - out);
    if sd > T::ZERO && edge <= T::TWO * sd {
        // The step of the wrap is a whole turn: the seam rule decides (a jump unless u is huge).
        return seam_gradient(
            &[g],
            T::TAU,
            std_dev,
            correlation,
            "the output jumps by a whole turn within 2 standard deviations of the nominal point",
        )
        .map_err(UncertainError::Unavailable);
    }
    Ok(g)
}

fn longitude_result<T: Float>(
    plain: T,
    d: D<T, 3>,
    std_dev: &[T; 3],
    names: &[&'static str; 3],
    correlation: Option<&[[T; 3]; 3]>,
    mask: bool,
    warning: Option<Warning>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let g = wrap_jump(plain, d.g, std_dev, correlation)?;
    finish(plain, g, std_dev, names, correlation, mask, warning)
        .map_err(UncertainError::Unavailable)
}

/// `sqrt(1 - f^2 - g^2)` with its derivatives.
fn root<T: Float>(df: D<T, 3>, dg: D<T, 3>) -> D<T, 3> {
    (D::c(T::ONE) - df * df - dg * dg).sqrt()
}

/// The eccentric longitude `F` with its implicit derivative: `F - f sin F + g cos F = l`.
fn eccentric_d<T: Float>(f: T, g: T, big_f: T, l: D<T, 3>, df: D<T, 3>, dg: D<T, 3>) -> D<T, 3> {
    let den = T::ONE - f * big_f.cos() - g * big_f.sin();
    let sum = l + D::c(big_f.sin()) * df - D::c(big_f.cos()) * dg;
    let d = D::c(T::ONE / den) * sum;
    // The value part is the solved longitude itself.
    D { v: big_f, g: d.g }
}

fn mean_core<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
    mask: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let names = ["f", "g", "true_longitude"];
    prep(&std_dev, &names, correlation)?;
    let [f, g, lt] = values;
    let plain = mean_longitude_from_true(f, g, lt)?;
    let (df, dg, dl) = (D::var(f, 0), D::var(g, 1), D::var(lt, 2));
    let s = root(df, dg);
    let (sl, cl) = (dl.sin(), dl.cos());
    let big_f = dl + D::c(T::TWO) * (dg * cl - df * sl).atan2(D::c(T::ONE) + s + df * cl + dg * sl);
    let out = big_f - df * big_f.sin() + dg * big_f.cos();
    let w = ecc_warning(f, g, std_dev[0], std_dev[1]);
    longitude_result(plain, out, &std_dev, &names, correlation, mask, w)
}

fn eccentric_core<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
    mask: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let names = ["f", "g", "mean_longitude"];
    prep(&std_dev, &names, correlation)?;
    let [f, g, lm] = values;
    let plain = eccentric_longitude_from_mean(f, g, lm)?;
    let (df, dg, dl) = (D::var(f, 0), D::var(g, 1), D::var(lm, 2));
    let out = eccentric_d(f, g, plain, dl, df, dg);
    let w = ecc_warning(f, g, std_dev[0], std_dev[1]);
    longitude_result(plain, out, &std_dev, &names, correlation, mask, w)
}

fn true_core<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
    mask: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let names = ["f", "g", "mean_longitude"];
    prep(&std_dev, &names, correlation)?;
    let [f, g, lm] = values;
    let plain = true_longitude_from_mean(f, g, lm)?;
    let big_f = eccentric_longitude_from_mean(f, g, lm)?;
    let (df, dg, dl) = (D::var(f, 0), D::var(g, 1), D::var(lm, 2));
    let fd = eccentric_d(f, g, big_f, dl, df, dg);
    let s = root(df, dg);
    let (sf, cf) = (fd.sin(), fd.cos());
    let y = df * sf - dg * cf;
    let x = D::c(T::ONE) + s - df * cf - dg * sf;
    let out = fd + D::c(T::TWO) * y.atan2(x);
    let w = ecc_warning(f, g, std_dev[0], std_dev[1]);
    longitude_result(plain, out, &std_dev, &names, correlation, mask, w)
}

/// [`mean_longitude_from_true`] with a gradient and a standard deviation. Use it when you need the gradient too.
///
/// # Usage
///
/// Pass values and standard deviations in the order `f, g, true_longitude`. The gradient holds the
/// partial derivative of every input, also of an exact input. Within 2 standard deviations of
/// the wrap at 0 and 2 pi the output is unavailable.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Unavailable`]
/// and [`UncertainError::Plain`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::equinoctial::mean_longitude_from_true_propagate;
/// let p = mean_longitude_from_true_propagate([0.1_f64, 0.2, 1.0], [0.01, 0.0, 0.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`mean_longitude_from_true`] is the plain call.
pub fn mean_longitude_from_true_propagate<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    mean_core(values, std_dev, correlation, false)
}

/// [`mean_longitude_from_true`] for numbers with an uncertainty. Use it to carry the uncertainty of the inputs to the mean longitude.
///
/// # Usage
///
/// Wrap each real input in `Measured`, in the order of [`mean_longitude_from_true`].
///
/// # Errors
///
/// As [`mean_longitude_from_true_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::equinoctial::mean_longitude_from_true_u;
/// use ricemath_orbit::uncertain::Measured;
/// let r = mean_longitude_from_true_u(Measured::new(0.1_f64, 0.01).unwrap(), Measured::exact(0.2), Measured::exact(1.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`mean_longitude_from_true`] is the plain call.
pub fn mean_longitude_from_true_u<T: Float>(
    f: Measured<T>,
    g: Measured<T>,
    true_longitude: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m = [f, g, true_longitude];
    mean_core(m.map(|x| x.value()), m.map(|x| x.std_dev()), None, true).map(|p| p.output)
}

/// [`eccentric_longitude_from_mean`] with a gradient and a standard deviation. Use it when you need the gradient too.
///
/// # Usage
///
/// Pass values and standard deviations in the order `f, g, mean_longitude`. The gradient holds the
/// partial derivative of every input, also of an exact input. Within 2 standard deviations of
/// the wrap at 0 and 2 pi the output is unavailable.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Unavailable`]
/// and [`UncertainError::Plain`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::equinoctial::eccentric_longitude_from_mean_propagate;
/// let p = eccentric_longitude_from_mean_propagate([0.1_f64, 0.2, 1.0], [0.01, 0.0, 0.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`eccentric_longitude_from_mean`] is the plain call.
pub fn eccentric_longitude_from_mean_propagate<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    eccentric_core(values, std_dev, correlation, false)
}

/// [`eccentric_longitude_from_mean`] for numbers with an uncertainty. Use it to carry the uncertainty of the inputs to the eccentric longitude.
///
/// # Usage
///
/// Wrap each real input in `Measured`, in the order of [`eccentric_longitude_from_mean`].
///
/// # Errors
///
/// As [`eccentric_longitude_from_mean_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::equinoctial::eccentric_longitude_from_mean_u;
/// use ricemath_orbit::uncertain::Measured;
/// let r = eccentric_longitude_from_mean_u(Measured::new(0.1_f64, 0.01).unwrap(), Measured::exact(0.2), Measured::exact(1.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`eccentric_longitude_from_mean`] is the plain call.
pub fn eccentric_longitude_from_mean_u<T: Float>(
    f: Measured<T>,
    g: Measured<T>,
    mean_longitude: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m = [f, g, mean_longitude];
    eccentric_core(m.map(|x| x.value()), m.map(|x| x.std_dev()), None, true).map(|p| p.output)
}

/// [`true_longitude_from_mean`] with a gradient and a standard deviation. Use it when you need the gradient too.
///
/// # Usage
///
/// Pass values and standard deviations in the order `f, g, mean_longitude`. The gradient holds the
/// partial derivative of every input, also of an exact input. Within 2 standard deviations of
/// the wrap at 0 and 2 pi the output is unavailable.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Unavailable`]
/// and [`UncertainError::Plain`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::equinoctial::true_longitude_from_mean_propagate;
/// let p = true_longitude_from_mean_propagate([0.1_f64, 0.2, 1.0], [0.01, 0.0, 0.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`true_longitude_from_mean`] is the plain call.
pub fn true_longitude_from_mean_propagate<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    true_core(values, std_dev, correlation, false)
}

/// [`true_longitude_from_mean`] for numbers with an uncertainty. Use it to carry the uncertainty of the inputs to the true longitude.
///
/// # Usage
///
/// Wrap each real input in `Measured`, in the order of [`true_longitude_from_mean`].
///
/// # Errors
///
/// As [`true_longitude_from_mean_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::equinoctial::true_longitude_from_mean_u;
/// use ricemath_orbit::uncertain::Measured;
/// let r = true_longitude_from_mean_u(Measured::new(0.1_f64, 0.01).unwrap(), Measured::exact(0.2), Measured::exact(1.0)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`true_longitude_from_mean`] is the plain call.
pub fn true_longitude_from_mean_u<T: Float>(
    f: Measured<T>,
    g: Measured<T>,
    mean_longitude: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m = [f, g, mean_longitude];
    true_core(m.map(|x| x.value()), m.map(|x| x.std_dev()), None, true).map(|p| p.output)
}

const STATE_NAMES: [&str; 7] = ["p", "f", "g", "h", "k", "l", "mu"];

fn state_core<T: Float>(
    values: [T; 7],
    std_dev: [T; 7],
    correlation: Option<&[[T; 7]; 7]>,
    mask: bool,
) -> Result<StatePropagated<T, 7>, UncertainError> {
    prep(&std_dev, &STATE_NAMES, correlation)?;
    let [p, f, g, h, k, l, mu] = values;
    let plain = equinoctial_to_state(Equinoctial { p, f, g, h, k, l }, mu)?;
    let (dp, df, dg, dh, dk, dl, dm) = (
        D::<T, 7>::var(p, 0),
        D::var(f, 1),
        D::var(g, 2),
        D::var(h, 3),
        D::var(k, 4),
        D::var(l, 5),
        D::var(mu, 6),
    );
    let one = D::c(T::ONE);
    let two = D::c(T::TWO);
    let (cl, sl) = (dl.cos(), dl.sin());
    let w = one + df * cl + dg * sl;
    let inverse = one / (one + dh * dh + dk * dk);
    let fhat = [one - dk * dk + dh * dh, two * dh * dk, -(two * dk)];
    let ghat = [two * dh * dk, one + dk * dk - dh * dh, two * dh];
    let sd_w = std_dev_of(&w.g, &std_dev, correlation);
    let warning = warn_if(w.v - T::TWO * sd_w <= T::ZERO, "l").or(near(
        "p",
        p,
        std_dev[0],
        Some(T::ZERO),
        None,
    ));
    let a = dp / w;
    let b = (dm / dp).sqrt();
    let out = |v: T, d: D<T, 7>| finish(v, d.g, &std_dev, &STATE_NAMES, correlation, mask, warning);
    let mut r = [Err(Unavailable { reason: "" }); 3];
    let mut v = r;
    for j in 0..3 {
        if let (Some(fj), Some(gj), Some(pr), Some(pv), Some(sr), Some(sv)) = (
            fhat.get(j),
            ghat.get(j),
            plain.r.get(j),
            plain.v.get(j),
            r.get_mut(j),
            v.get_mut(j),
        ) {
            let (fj, gj) = (*fj * inverse, *gj * inverse);
            *sr = out(*pr, a * (cl * fj + sl * gj));
            *sv = out(*pv, b * (-(dg + sl) * fj + (df + cl) * gj));
        }
    }
    Ok(StatePropagated { r, v })
}

/// [`equinoctial_to_state`] with a gradient and a standard deviation for each component. Use it when you need the gradient too.
///
/// # Usage
///
/// Pass values and standard deviations in the order `p`, `f`, `g`, `h`, `k`, `l`, `mu`.
/// Each gradient holds the partial derivative of every input, also of an exact input.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] and [`UncertainError::Plain`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::equinoctial::equinoctial_to_state_propagate;
/// let v = [1.0_f64, 0.1, 0.2, 0.05, 0.03, 0.7, 1.0];
/// let s = [0.01, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
/// let p = equinoctial_to_state_propagate(v, s, None).unwrap();
/// assert!(p.r[0].unwrap().output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`equinoctial_to_state`] is the plain call.
pub fn equinoctial_to_state_propagate<T: Float>(
    values: [T; 7],
    std_dev: [T; 7],
    correlation: Option<&[[T; 7]; 7]>,
) -> Result<StatePropagated<T, 7>, UncertainError> {
    state_core(values, std_dev, correlation, false)
}

/// [`equinoctial_to_state`] for numbers with an uncertainty. Use it to carry the uncertainty of the elements to the state.
///
/// # Usage
///
/// Wrap each real input in `Measured`, in the order of [`equinoctial_to_state`] (the fields of
/// the elements, then `mu`).
///
/// # Errors
///
/// As [`equinoctial_to_state_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::equinoctial::equinoctial_to_state_u;
/// use ricemath_orbit::uncertain::Measured;
/// let x = Measured::exact;
/// let s = equinoctial_to_state_u(
///     Measured::new(1.0_f64, 0.01).unwrap(), x(0.1), x(0.2), x(0.05), x(0.03), x(0.7), x(1.0),
/// ).unwrap();
/// assert!(s.r[0].unwrap().std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`equinoctial_to_state`] is the plain call.
pub fn equinoctial_to_state_u<T: Float>(
    p: Measured<T>,
    f: Measured<T>,
    g: Measured<T>,
    h: Measured<T>,
    k: Measured<T>,
    l: Measured<T>,
    mu: Measured<T>,
) -> Result<StateU<T>, UncertainError> {
    let m = [p, f, g, h, k, l, mu];
    let s = state_core(m.map(|x| x.value()), m.map(|x| x.std_dev()), None, true)?;
    let c = |x: crate::dual::PropField<T, 7>| -> crate::uncertain::Field<T> {
        x.map(|q| Uncertain { ..q.output })
    };
    Ok(StateU {
        r: s.r.map(c),
        v: s.v.map(c),
    })
}
