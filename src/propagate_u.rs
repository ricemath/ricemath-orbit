//! The uncertain forms (`_u` and `_propagate`) of [`crate::propagate::universal_anomaly`] and
//! [`crate::propagate::propagate_j2_secular`].
//!
//! The value is the plain result, bit for bit. The universal anomaly comes from a root search, so
//! its derivative is the implicit derivative of the universal Kepler equation, never the
//! derivative of the loop. `propagate` has array fields in its input and is outside this part.

use crate::classical::{ClassicalPropagated, ClassicalU};
use crate::conic_u::to_field;
use crate::dual::{D, PropField, finish};
use crate::float::Float;
use crate::j2_u::rates_gradients;
use crate::kepler_u::{mean_slopes, true_slopes};
use crate::propagate::{propagate_j2_secular, universal_anomaly};
use crate::stumpff::{stumpff_c2, stumpff_c3};
use crate::stumpff_u::{stumpff_c2_propagate, stumpff_c3_propagate};
use crate::types::Classical;
use crate::uncertain::{
    Measured, Propagated, Unavailable, Uncertain, UncertainError, Warning, check_correlation,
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

fn universal_core<T: Float>(
    values: [T; 5],
    std_dev: [T; 5],
    correlation: Option<&[[T; 5]; 5]>,
    mask: bool,
) -> Result<Propagated<T, 5>, UncertainError> {
    let names = ["r0", "rv0", "alpha", "dt", "mu"];
    prep(&std_dev, &names, correlation)?;
    let [r0, rv0, alpha, dt, mu] = values;
    let chi = universal_anomaly(r0, rv0, alpha, dt, mu)?;
    let (dr, dv, da, dd, dm) = (
        D::<T, 5>::var(r0, 0),
        D::var(rv0, 1),
        D::var(alpha, 2),
        D::var(dt, 3),
        D::var(mu, 4),
    );
    // The universal Kepler equation F(chi; r0, rv0, alpha, dt, mu) = 0 at the solved chi.
    let psi = alpha * chi * chi;
    let (c2, c3) = (stumpff_c2(psi)?, stumpff_c3(psi)?);
    let zero = [T::ZERO];
    let c2p = stumpff_c2_propagate([psi], zero, None)?.gradient[0];
    let c3p = stumpff_c3_propagate([psi], zero, None)?.gradient[0];
    let dpsi = da * D::c(chi * chi);
    let scale = |v: T, slope: T| D {
        v,
        g: dpsi.g.map(|x| x * slope),
    };
    let (dc2, dc3) = (scale(c2, c2p), scale(c3, c3p));
    let sqrt_mu = dm.sqrt();
    let chi2 = chi * chi;
    let f = (dv / sqrt_mu) * D::c(chi2) * dc2
        + (D::c(T::ONE) - da * dr) * D::c(chi2 * chi) * dc3
        + dr * D::c(chi)
        - sqrt_mu * dd;
    let fp = chi2 * c2 + (rv0 / mu.sqrt()) * chi * (T::ONE - psi * c3) + r0 * (T::ONE - psi * c2);
    let out = D {
        v: chi,
        g: f.g.map(|x| -x / fp),
    };
    let warning = near("r0", r0, std_dev[0], Some(T::ZERO), None).or(near(
        "mu",
        mu,
        std_dev[4],
        Some(T::ZERO),
        None,
    ));
    finish(chi, out.g, &std_dev, &names, correlation, mask, warning)
        .map_err(UncertainError::Unavailable)
}

/// [`universal_anomaly`] with a gradient and a standard deviation. Use it when you need the gradient too.
///
/// # Usage
///
/// Pass values and standard deviations in the order `r0`, `rv0`, `alpha`, `dt`, `mu`. The
/// gradient is the implicit derivative of the universal Kepler equation.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], [`UncertainError::Unavailable`]
/// and [`UncertainError::Plain`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::propagate::universal_anomaly_propagate;
/// let v = [1.0_f64, 0.1, 1.0, 0.5, 1.0];
/// let s = [0.0, 0.0, 0.0, 0.01, 0.0];
/// let p = universal_anomaly_propagate(v, s, None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`universal_anomaly`] is the plain call.
///
/// # References
///
/// - Same method as [`universal_anomaly`]; see its references.
/// - Status: complete.
pub fn universal_anomaly_propagate<T: Float>(
    values: [T; 5],
    std_dev: [T; 5],
    correlation: Option<&[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    universal_core(values, std_dev, correlation, false)
}

/// [`universal_anomaly`] for numbers with an uncertainty. Use it to carry the uncertainty of the step to the universal anomaly.
///
/// # Usage
///
/// Wrap each real input in `Measured`, in the order of [`universal_anomaly`].
///
/// # Errors
///
/// As [`universal_anomaly_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::propagate::universal_anomaly_u;
/// use ricemath_orbit::uncertain::Measured;
/// let x = Measured::exact;
/// let r = universal_anomaly_u(x(1.0_f64), x(0.1), x(1.0), Measured::new(0.5, 0.01).unwrap(), x(1.0))
///     .unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`universal_anomaly`] is the plain call.
///
/// # References
///
/// - Same method as [`universal_anomaly`]; see its references.
/// - Status: complete.
pub fn universal_anomaly_u<T: Float>(
    r0: Measured<T>,
    rv0: Measured<T>,
    alpha: Measured<T>,
    dt: Measured<T>,
    mu: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let m = [r0, rv0, alpha, dt, mu];
    universal_core(m.map(|x| x.value()), m.map(|x| x.std_dev()), None, true).map(|p| p.output)
}

const J2_NAMES: [&str; 10] = [
    "p", "e", "i", "raan", "argp", "nu", "dt", "mu", "j2", "r_eq",
];

fn wrap_field<T: Float>(
    plain: T,
    d: D<T, 10>,
    distance: T,
    std_dev: &[T; 10],
    correlation: Option<&[[T; 10]; 10]>,
    mask: bool,
    warning: Option<Warning>,
) -> PropField<T, 10> {
    let sd = std_dev_of(&d.g, std_dev, correlation);
    if sd > T::ZERO && distance <= T::TWO * sd {
        return Err(Unavailable {
            reason: "the output jumps by a whole turn within 2 standard deviations of the nominal point",
        });
    }
    finish(plain, d.g, std_dev, &J2_NAMES, correlation, mask, warning)
}

/// The near-limit warning of the inputs of `propagate_j2_secular`.
fn j2_warning<T: Float>(v: &[T; 10], s: &[T; 10]) -> Option<Warning> {
    let [p, e, i, _, _, _, _, mu, _, r_eq] = *v;
    near("e", e, s[1], Some(T::ZERO), Some(T::ONE))
        .or(near("i", i, s[2], Some(T::ZERO), None))
        .or(warn_if(i + T::TWO * s[2] > T::PI, "i"))
        .or(near("p", p, s[0], Some(T::ZERO), None))
        .or(near("mu", mu, s[7], Some(T::ZERO), None))
        .or(near("r_eq", r_eq, s[9], Some(T::ZERO), None))
}

fn j2_core<T: Float>(
    values: [T; 10],
    std_dev: [T; 10],
    correlation: Option<&[[T; 10]; 10]>,
    mask: bool,
) -> Result<ClassicalPropagated<T, 10>, UncertainError> {
    prep(&std_dev, &J2_NAMES, correlation)?;
    let [p, e, i, raan, argp, nu, dt, mu, j2, r_eq] = values;
    let plain = propagate_j2_secular(
        Classical {
            p,
            e,
            i,
            raan,
            argp,
            nu,
        },
        dt,
        mu,
        j2,
        r_eq,
    )?;
    let v: [D<T, 10>; 10] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9].map(|k| {
        D::var(
            [p, e, i, raan, argp, nu, dt, mu, j2, r_eq]
                .get(k)
                .copied()
                .unwrap_or(T::ZERO),
            k,
        )
    });
    let [dp, de, di, draan, dargp, dnu, ddt, dm, dj2, dreq] = v;
    let one = D::c(T::ONE);
    let a_val = p / ((T::ONE - e) * (T::ONE + e));
    let a = dp / ((one - de) * (one + de));
    let vars = [a, de, di, dm, dj2, dreq];
    let (gr, ga, gm) = rates_gradients(&[a_val, e, i, mu, j2, r_eq]);
    let rates = crate::j2::j2_rates(a_val, e, i, mu, j2, r_eq)?;
    // A rate with its value and its gradient with respect to the ten inputs.
    let lin = |g: [T; 6], rate: T| {
        let mut s = D::c(rate);
        for (c, x) in g.iter().zip(vars.iter()) {
            for (o, q) in s.g.iter_mut().zip(x.g.iter()) {
                *o = *o + *c * *q;
            }
        }
        s
    };
    let raan1 = draan + lin(gr, rates.raan_dot) * ddt;
    let argp1 = dargp + lin(ga, rates.argp_dot) * ddt;
    let (_, gn, ge) = mean_slopes(nu, e)?;
    let mean1 = D::c(gn) * dnu + D::c(ge) * de + lin(gm, rates.mean_anomaly_dot) * ddt;
    // The wrapped mean anomaly after the step, found from the plain true anomaly.
    let m1 = mean_slopes(plain.nu, e)?.0;
    let (gl, ge2) = true_slopes(m1, e)?;
    let nu1 = D::c(gl) * mean1 + D::c(ge2) * de;
    let warning = j2_warning(&values, &std_dev);
    let plain_field =
        |x: T, d: D<T, 10>| finish(x, d.g, &std_dev, &J2_NAMES, correlation, mask, warning);
    let positive = |x: T| x.min(T::TAU - x);
    let wrap =
        |x: T, d: D<T, 10>, dist: T| wrap_field(x, d, dist, &std_dev, correlation, mask, warning);
    Ok(ClassicalPropagated {
        p: plain_field(plain.p, dp),
        e: plain_field(plain.e, de),
        i: plain_field(plain.i, di),
        raan: wrap(plain.raan, raan1, positive(plain.raan)),
        argp: wrap(plain.argp, argp1, positive(plain.argp)),
        nu: wrap(plain.nu, nu1, T::PI - plain.nu.abs()),
    })
}

/// [`propagate_j2_secular`] with a gradient and a standard deviation for each element. Use it when you need the gradient too.
///
/// # Usage
///
/// Pass values and standard deviations in the order `p`, `e`, `i`, `raan`, `argp`, `nu`, `dt`,
/// `mu`, `j2`, `r_eq`. An element that lies within 2 standard deviations of its wrap is
/// unavailable.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] and [`UncertainError::Plain`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::propagate::propagate_j2_secular_propagate;
/// let v = [1.2e7_f64, 0.1, 0.9, 0.5, 0.3, 0.4, 3600.0, 3.986e14, 1.08e-3, 6.378e6];
/// let mut s = [0.0; 10];
/// s[6] = 1.0;
/// let p = propagate_j2_secular_propagate(v, s, None).unwrap();
/// assert!(p.raan.unwrap().output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`propagate_j2_secular`] is the plain call.
///
/// # References
///
/// - Same method as [`propagate_j2_secular`]; see its references.
/// - Status: complete.
pub fn propagate_j2_secular_propagate<T: Float>(
    values: [T; 10],
    std_dev: [T; 10],
    correlation: Option<&[[T; 10]; 10]>,
) -> Result<ClassicalPropagated<T, 10>, UncertainError> {
    j2_core(values, std_dev, correlation, false)
}

/// [`propagate_j2_secular`] for numbers with an uncertainty. Use it to carry the uncertainty of the elements and the step to the new elements.
///
/// # Usage
///
/// Wrap each real input in `Measured`, in the order of [`propagate_j2_secular`]: the fields of
/// the elements, then `dt`, `mu`, `j2` and `r_eq`.
///
/// # Errors
///
/// As [`propagate_j2_secular_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::propagate::propagate_j2_secular_u;
/// use ricemath_orbit::uncertain::Measured;
/// let x = Measured::exact;
/// let r = propagate_j2_secular_u(
///     x(1.2e7_f64), x(0.1), x(0.9), x(0.5), x(0.3), x(0.4),
///     Measured::new(3600.0, 1.0).unwrap(), x(3.986e14), x(1.08e-3), x(6.378e6),
/// ).unwrap();
/// assert!(r.raan.unwrap().std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`propagate_j2_secular`] is the plain call.
///
/// # References
///
/// - Same method as [`propagate_j2_secular`]; see its references.
/// - Status: complete.
#[expect(
    clippy::too_many_arguments,
    reason = "the public signature takes one `Measured` per input of the plain function, and it cannot change"
)]
pub fn propagate_j2_secular_u<T: Float>(
    p: Measured<T>,
    e: Measured<T>,
    i: Measured<T>,
    raan: Measured<T>,
    argp: Measured<T>,
    nu: Measured<T>,
    dt: Measured<T>,
    mu: Measured<T>,
    j2: Measured<T>,
    r_eq: Measured<T>,
) -> Result<ClassicalU<T>, UncertainError> {
    let m = [p, e, i, raan, argp, nu, dt, mu, j2, r_eq];
    let s = j2_core(m.map(|x| x.value()), m.map(|x| x.std_dev()), None, true)?;
    Ok(ClassicalU {
        p: to_field(s.p),
        e: to_field(s.e),
        i: to_field(s.i),
        raan: to_field(s.raan),
        argp: to_field(s.argp),
        nu: to_field(s.nu),
    })
}
