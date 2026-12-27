//! The uncertain forms (`_u` and `_propagate`) of [`crate::classical::classical_to_state`].
//!
//! The value is the plain result, bit for bit. The derivatives are exact (forward mode, chain
//! rule through the formulas of the plain code). `state_to_classical` is outside this part.

use crate::classical::classical_to_state;
use crate::dual::{D, PropField, finish};
use crate::float::Float;
use crate::types::Classical;
use crate::uncertain::{
    Field, Measured, Unavailable, Uncertain, UncertainError, check_correlation, check_std_devs,
    near, warn_if,
};

const NAMES: [&str; 7] = ["p", "e", "i", "raan", "argp", "nu", "mu"];

/// The six outputs of [`classical_to_state_u`]: each is available or has a reason.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StateU<T> {
    /// Position `[x, y, z]`.
    pub r: [Field<T>; 3],
    /// Velocity `[vx, vy, vz]`.
    pub v: [Field<T>; 3],
}

/// The six outputs of [`classical_to_state_propagate`], each with its gradient.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StatePropagated<T, const N: usize> {
    /// Position `[x, y, z]`.
    pub r: [PropField<T, N>; 3],
    /// Velocity `[vx, vy, vz]`.
    pub v: [PropField<T, N>; 3],
}

fn core<T: Float>(
    values: [T; 7],
    std_dev: [T; 7],
    correlation: Option<&[[T; 7]; 7]>,
    mask: bool,
) -> Result<StatePropagated<T, 7>, UncertainError> {
    check_std_devs(&std_dev, &NAMES)?;
    if let Some(m) = correlation {
        check_correlation(m)?;
    }
    let [p, e, i, raan, argp, nu, mu] = values;
    let plain = classical_to_state(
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
    let c = D::<T, 7>::c;
    let (dp, de, di, dr, da, dn, dm) = (
        D::var(p, 0),
        D::var(e, 1),
        D::var(i, 2),
        D::var(raan, 3),
        D::var(argp, 4),
        D::var(nu, 5),
        D::var(mu, 6),
    );
    let d = c(T::ONE) + de * dn.cos();
    let u = da + dn;
    let (co, so) = (dr.cos(), dr.sin());
    let (cu, su) = (u.cos(), u.sin());
    let (ci, si) = (di.cos(), di.sin());
    let radial = [co * cu - so * su * ci, so * cu + co * su * ci, su * si];
    let transverse = [
        -(co * su) - so * cu * ci,
        -(so * su) + co * cu * ci,
        cu * si,
    ];
    let k = (dm / dp).sqrt();
    let a = dp / d;
    let b = k * de * dn.sin();
    let w = k * d;
    // Warnings: the conic point `d = 0` (the speed and the position grow without limit), the
    // range of `e` and of `i`.
    let sd_d = (dn.cos().v * std_dev[1]).abs() + (e * nu.sin() * std_dev[5]).abs();
    let wd = warn_if(d.v - T::TWO * sd_d <= T::ZERO, "nu");
    let warning = wd
        .or(near("e", e, std_dev[1], Some(T::ZERO), None))
        .or(near("i", i, std_dev[2], Some(T::ZERO), None))
        .or(warn_if(i + T::TWO * std_dev[2] > T::PI, "i"));
    let f = |v: T, g: [T; 7]| finish(v, g, &std_dev, &NAMES, correlation, mask, warning);
    let mut r = [Err(Unavailable { reason: "" }); 3];
    let mut v = r;
    for (j, (x, y)) in radial.iter().zip(&transverse).enumerate() {
        if let (Some(pr), Some(pv), Some(sr), Some(sv)) =
            (plain.r.get(j), plain.v.get(j), r.get_mut(j), v.get_mut(j))
        {
            *sr = f(*pr, (a * *x).g);
            *sv = f(*pv, (b * *x + w * *y).g);
        }
    }
    Ok(StatePropagated { r, v })
}

/// [`classical_to_state`] with a gradient and a standard deviation for each component. Use it when you need the gradient too.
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
/// use ricemath_orbit::classical::classical_to_state_propagate;
/// let v = [1.0_f64, 0.1, 0.5, 0.3, 0.2, 0.4, 1.0];
/// let s = [0.01, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
/// let p = classical_to_state_propagate(v, s, None).unwrap();
/// assert!(p.r[0].unwrap().output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`classical_to_state`] is the plain call.
///
/// # References
///
/// - Same method as [`classical_to_state`]; see its references.
/// - Status: complete.
pub fn classical_to_state_propagate<T: Float>(
    values: [T; 7],
    std_dev: [T; 7],
    correlation: Option<&[[T; 7]; 7]>,
) -> Result<StatePropagated<T, 7>, UncertainError> {
    core(values, std_dev, correlation, false)
}

/// [`classical_to_state`] for numbers with an uncertainty. Use it to carry the uncertainty of the elements to the state.
///
/// # Usage
///
/// Wrap each real input in `Measured`, in the order of [`classical_to_state`].
///
/// # Errors
///
/// As [`classical_to_state_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_orbit::classical::classical_to_state_u;
/// use ricemath_orbit::uncertain::Measured;
/// let x = Measured::exact;
/// let s = classical_to_state_u(
///     Measured::new(1.0_f64, 0.01).unwrap(), x(0.1), x(0.5), x(0.3), x(0.2), x(0.4), x(1.0),
/// ).unwrap();
/// assert!(s.r[0].unwrap().std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`classical_to_state`] is the plain call.
///
/// # References
///
/// - Same method as [`classical_to_state`]; see its references.
/// - Status: complete.
pub fn classical_to_state_u<T: Float>(
    p: Measured<T>,
    e: Measured<T>,
    i: Measured<T>,
    raan: Measured<T>,
    argp: Measured<T>,
    nu: Measured<T>,
    mu: Measured<T>,
) -> Result<StateU<T>, UncertainError> {
    let m = [p, e, i, raan, argp, nu, mu];
    let s = core(m.map(|x| x.value()), m.map(|x| x.std_dev()), None, true)?;
    let f = |x: PropField<T, 7>| -> Field<T> { x.map(|q| Uncertain { ..q.output }) };
    Ok(StateU {
        r: s.r.map(f),
        v: s.v.map(f),
    })
}
