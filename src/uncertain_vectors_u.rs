//! Forms with uncertainty for functions that take or give 3-vectors.
//!
//! Each `_u` form takes one [`Measured`] for each real input and gives one [`Uncertain`] for each real
//! output. The inputs are independent. The value is the plain result, bit for bit. The standard
//! deviation is the first-order rule with slopes by central differences that are checked from both sides
//! (see `numeric_slope`); the elementary vector forms use analytic derivatives.

use crate::Direction;
use crate::lambert::lambert_parabolic_time;
use crate::numeric_slope::std_devs;
use crate::relative::{cw_propagate, cw_two_impulse};
use crate::three_body::{cr3bp_acceleration, jacobi_constant};
use crate::uncertain::{Measured, Uncertain, UncertainError};
use crate::vector::{add, cross, dot, norm, scale, sub};

/// Splits 3-vectors of measured values into values and standard deviations.
fn split<const N: usize>(parts: [Measured<f64>; N]) -> ([f64; N], [f64; N]) {
    (parts.map(|p| p.value()), parts.map(|p| p.std_dev()))
}

/// Joins values and standard deviations, with the warning on the first output only.
fn join<const M: usize>(
    value: [f64; M],
    spread: [f64; M],
    warning: Option<crate::uncertain::Warning>,
) -> [Uncertain<f64>; M] {
    let mut out = [Uncertain {
        value: 0.0,
        std_dev: 0.0,
        warning,
    }; M];
    for ((o, v), d) in out.iter_mut().zip(value).zip(spread) {
        o.value = v;
        o.std_dev = d;
    }
    out
}

/// [`scale`] for measured inputs: `s a`, with `u_i^2 = (a_i u_s)^2 + (s u_a)^2`. Use it to scale an uncertain vector.
///
/// The value is the plain result, bit for bit.
///
/// # See also
/// [`scale`] computes the value without uncertainty.
///
/// # Errors
/// None in practice; the type keeps the shape of the other `_u` forms.
///
/// # Usage
/// Pass independent measured inputs in the units of the plain function.
///
/// # Examples
/// ```
/// use ricemath_orbit::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let a = [m(0.0, 0.0), m(7.5, 0.01), m(-0.5, 0.01)];
/// let r = ricemath_orbit::uncertain_vectors::scale_u(m(10.0, 0.1), a).unwrap();
/// assert!(r[1].std_dev > 0.0);
/// ```
///
/// # References
///
/// - Same method as [`scale`]; see its references.
/// - Status: complete.
pub fn scale_u(
    s: Measured<f64>,
    a: [Measured<f64>; 3],
) -> Result<[Uncertain<f64>; 3], UncertainError> {
    let plain = scale(s.value(), a.map(|p| p.value()));
    let mut out = [Uncertain {
        value: 0.0,
        std_dev: 0.0,
        warning: None,
    }; 3];
    for ((o, v), p) in out.iter_mut().zip(plain).zip(a) {
        o.value = v;
        o.std_dev = libm::hypot(p.value() * s.std_dev(), s.value() * p.std_dev());
    }
    Ok(out)
}

/// [`jacobi_constant`] for measured inputs. Use it to estimate uncertainty in the Jacobi constant.
///
/// # See also
/// [`jacobi_constant`] computes the value without uncertainty.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the two sides.
///
/// # Usage
/// Pass independent measured inputs in the units of the plain function.
///
/// # Examples
/// ```
/// use ricemath_orbit::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = [m(0.5, 0.001), m(0.1, 0.001), m(0.0, 0.0)];
/// let v = [m(0.0, 0.001), m(0.5, 0.001), m(0.0, 0.0)];
/// let c = ricemath_orbit::uncertain_vectors::jacobi_constant_u(r, v, m(0.01215, 1e-5)).unwrap();
/// assert!(c.std_dev > 0.0);
/// ```
///
/// # References
///
/// - Same method as [`jacobi_constant`]; see its references.
/// - Status: complete.
pub fn jacobi_constant_u(
    r: [Measured<f64>; 3],
    v: [Measured<f64>; 3],
    m: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let (rv, rs) = split(r);
    let (vv, vs) = split(v);
    let plain = jacobi_constant(rv, vv, m.value())?;
    let x = [rv[0], rv[1], rv[2], vv[0], vv[1], vv[2], m.value()];
    let u = [rs[0], rs[1], rs[2], vs[0], vs[1], vs[2], m.std_dev()];
    let names = ["r", "r", "r", "v", "v", "v", "m"];
    let f = |y: &[f64; 7]| {
        jacobi_constant([y[0], y[1], y[2]], [y[3], y[4], y[5]], y[6])
            .ok()
            .map(|c| [c])
    };
    let (spread, warning) = std_devs(f, &names, &x, &u)?;
    Ok(Uncertain {
        value: plain,
        std_dev: spread[0],
        warning,
    })
}

/// [`cr3bp_acceleration`] for measured inputs. Use it to estimate acceleration uncertainty.
///
/// # See also
/// [`cr3bp_acceleration`] computes the value without uncertainty.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the two sides.
///
/// # Usage
/// Pass independent measured inputs in the units of the plain function.
///
/// # Examples
/// ```
/// use ricemath_orbit::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = [m(0.5, 0.001), m(0.1, 0.001), m(0.0, 0.0)];
/// let v = [m(0.0, 0.001), m(0.5, 0.001), m(0.0, 0.0)];
/// let a = ricemath_orbit::uncertain_vectors::cr3bp_acceleration_u(r, v, m(0.01215, 1e-5)).unwrap();
/// assert!(a[0].std_dev > 0.0);
/// ```
///
/// # References
///
/// - Same method as [`cr3bp_acceleration`]; see its references.
/// - Status: complete.
pub fn cr3bp_acceleration_u(
    r: [Measured<f64>; 3],
    v: [Measured<f64>; 3],
    m: Measured<f64>,
) -> Result<[Uncertain<f64>; 3], UncertainError> {
    let (rv, rs) = split(r);
    let (vv, vs) = split(v);
    let plain = cr3bp_acceleration(rv, vv, m.value())?;
    let x = [rv[0], rv[1], rv[2], vv[0], vv[1], vv[2], m.value()];
    let u = [rs[0], rs[1], rs[2], vs[0], vs[1], vs[2], m.std_dev()];
    let names = ["r", "r", "r", "v", "v", "v", "m"];
    let f = |y: &[f64; 7]| cr3bp_acceleration([y[0], y[1], y[2]], [y[3], y[4], y[5]], y[6]).ok();
    let (spread, warning) = std_devs(f, &names, &x, &u)?;
    Ok(join(plain, spread, warning))
}

/// Shared body of the two Clohessy-Wiltshire forms: the result is two 3-vectors.
fn relative_pair(
    plain: ([f64; 3], [f64; 3]),
    r0: [Measured<f64>; 3],
    v0: [Measured<f64>; 3],
    n: Measured<f64>,
    t: Measured<f64>,
    g: impl Fn(&[f64; 8]) -> Option<([f64; 3], [f64; 3])>,
) -> Result<[Uncertain<f64>; 6], UncertainError> {
    let (rv, rs) = split(r0);
    let (vv, vs) = split(v0);
    let x = [
        rv[0],
        rv[1],
        rv[2],
        vv[0],
        vv[1],
        vv[2],
        n.value(),
        t.value(),
    ];
    let u = [
        rs[0],
        rs[1],
        rs[2],
        vs[0],
        vs[1],
        vs[2],
        n.std_dev(),
        t.std_dev(),
    ];
    let names = ["r0", "r0", "r0", "v0", "v0", "v0", "n", "t"];
    let f = |y: &[f64; 8]| g(y).map(|(a, b)| [a[0], a[1], a[2], b[0], b[1], b[2]]);
    let (spread, warning) = std_devs(f, &names, &x, &u)?;
    let value = [
        plain.0[0], plain.0[1], plain.0[2], plain.1[0], plain.1[1], plain.1[2],
    ];
    Ok(join(value, spread, warning))
}

/// [`cw_propagate`] for measured inputs: position then velocity. Use it to estimate relative-state uncertainty.
///
/// # See also
/// [`cw_propagate`] computes the value without uncertainty.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the two sides.
///
/// # Usage
/// Pass independent measured inputs in the units of the plain function.
///
/// # Examples
/// ```
/// use ricemath_orbit::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r0 = [m(100.0, 0.1), m(-250.0, 0.1), m(40.0, 0.1)];
/// let v0 = [m(0.2, 0.001), m(-0.1, 0.001), m(0.05, 0.001)];
/// let s = ricemath_orbit::uncertain_vectors::cw_propagate_u(r0, v0, m(0.00113, 1e-6), m(1700.0, 1.0)).unwrap();
/// assert!(s[0].std_dev > 0.0);
/// ```
///
/// # References
///
/// - Same method as [`cw_propagate`]; see its references.
/// - Status: complete.
pub fn cw_propagate_u(
    r0: [Measured<f64>; 3],
    v0: [Measured<f64>; 3],
    n: Measured<f64>,
    t: Measured<f64>,
) -> Result<[Uncertain<f64>; 6], UncertainError> {
    let plain = cw_propagate(
        r0.map(|p| p.value()),
        v0.map(|p| p.value()),
        n.value(),
        t.value(),
    )?;
    relative_pair(plain, r0, v0, n, t, |y| {
        cw_propagate([y[0], y[1], y[2]], [y[3], y[4], y[5]], y[6], y[7]).ok()
    })
}

/// [`cw_two_impulse`] for measured inputs: the two velocity changes. Use it to estimate burn uncertainty.
///
/// # See also
/// [`cw_two_impulse`] computes the value without uncertainty.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the two sides.
///
/// # Usage
/// Pass independent measured inputs in the units of the plain function.
///
/// # Examples
/// ```
/// use ricemath_orbit::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r0 = [m(100.0, 0.1), m(0.0, 0.1), m(0.0, 0.0)];
/// let v0 = [m(0.0, 0.001), m(0.0, 0.001), m(0.0, 0.0)];
/// let s = ricemath_orbit::uncertain_vectors::cw_two_impulse_u(r0, v0, m(0.0011, 1e-6), m(2000.0, 1.0)).unwrap();
/// assert!(s[0].std_dev >= 0.0);
/// ```
///
/// # References
///
/// - Same method as [`cw_two_impulse`]; see its references.
/// - Status: complete.
pub fn cw_two_impulse_u(
    r0: [Measured<f64>; 3],
    v0: [Measured<f64>; 3],
    n: Measured<f64>,
    tof: Measured<f64>,
) -> Result<[Uncertain<f64>; 6], UncertainError> {
    let plain = cw_two_impulse(
        r0.map(|p| p.value()),
        v0.map(|p| p.value()),
        n.value(),
        tof.value(),
    )?;
    relative_pair(plain, r0, v0, n, tof, |y| {
        cw_two_impulse([y[0], y[1], y[2]], [y[3], y[4], y[5]], y[6], y[7]).ok()
    })
}

/// [`lambert_parabolic_time`] for measured endpoints and gravity. Use it to estimate transfer-time uncertainty.
///
/// Independent inputs use checked central differences. The value is the plain result, bit for bit.
///
/// # Usage
/// Pass measured endpoint components and gravity, and choose the transfer direction.
///
/// # Errors
/// Returns the plain error, or an error when a varied input has no single finite slope.
///
/// # Examples
/// ```
/// use ricemath_orbit::{Direction, uncertain::Measured, uncertain_vectors::lambert_parabolic_time_u};
/// let m = |v, s| Measured::new(v, s).unwrap();
/// let r1 = [m(7000.0, 7.0), m(0.0, 0.0), m(0.0, 0.0)];
/// let r2 = [m(0.0, 0.0), m(7000.0, 7.0), m(0.0, 0.0)];
/// let time = lambert_parabolic_time_u(r1, r2, m(398_600.441_8, 400.0), Direction::Prograde).unwrap();
/// assert!(time.std_dev > 0.0);
/// ```
///
/// # See also
/// [`lambert_parabolic_time`] computes the value without uncertainty.
///
/// # References
///
/// - Same method as [`lambert_parabolic_time`]; see its references.
/// - Status: complete.
pub fn lambert_parabolic_time_u(
    r1: [Measured<f64>; 3],
    r2: [Measured<f64>; 3],
    mu: Measured<f64>,
    direction: Direction,
) -> Result<Uncertain<f64>, UncertainError> {
    let (a, sa) = split(r1);
    let (b, sb) = split(r2);
    let value = lambert_parabolic_time(a, b, mu.value(), direction)?;
    let x = [a[0], a[1], a[2], b[0], b[1], b[2], mu.value()];
    let u = [sa[0], sa[1], sa[2], sb[0], sb[1], sb[2], mu.std_dev()];
    let (spread, warning) = std_devs(
        |y: &[f64; 7]| {
            lambert_parabolic_time([y[0], y[1], y[2]], [y[3], y[4], y[5]], y[6], direction)
                .ok()
                .map(|t| [t])
        },
        &["r1", "r1", "r1", "r2", "r2", "r2", "mu"],
        &x,
        &u,
    )?;
    let [std_dev] = spread;
    Ok(Uncertain {
        value,
        std_dev,
        warning,
    })
}

/// [`add`] for independent measured vector components. Use it to estimate uncertainty in `add`.
///
/// Each component has variance `u_ai^2 + u_bi^2`.
/// The value is the plain result, bit for bit. Units and frame are those of [`add`].
/// The outputs are marginal standard deviations; their correlations are not returned.
///
/// # Usage
/// Use independent component measurements; do not reuse an output as independent inputs without correlations.
///
/// # Precision and provenance
/// Precision: `f64` analytic first-order propagation, with `libm::hypot` to accumulate standard deviations.
/// Same elementary vector identity as [`add`]; no additional source text was read.
///
/// # Errors
/// A value or standard deviation is not finite.
///
/// # Examples
/// ```
/// use ricemath_orbit::{uncertain::Measured, uncertain_vectors::add_u};
/// let m = |v| Measured::new(v, 0.01).unwrap();
/// let a = [m(3.0), m(4.0), m(1.0)];
/// let r = add_u(a, [m(2.0), m(-1.0), m(5.0)]).unwrap();
/// assert!(r[0].std_dev > 0.0);
/// ```
///
/// # See also
/// [`add`] gives the value without uncertainty.
///
/// # References
///
/// - Same method as [`add`]; see its references.
/// - Status: complete.
pub fn add_u(
    a: [Measured<f64>; 3],
    b: [Measured<f64>; 3],
) -> Result<[Uncertain<f64>; 3], UncertainError> {
    let value = add(a.map(|p| p.value()), b.map(|p| p.value()));
    let spread = core::array::from_fn(|i| {
        let sa = a.get(i).map_or(0.0, Measured::std_dev);
        let sb = b.get(i).map_or(0.0, Measured::std_dev);
        libm::hypot(sa, sb)
    });
    finite_vector(value, spread)
}

/// [`sub`] for independent measured vector components. Use it to estimate uncertainty in `sub`.
///
/// Each component has variance `u_ai^2 + u_bi^2`.
/// The value is the plain result, bit for bit. Units and frame are those of [`sub`].
/// The outputs are marginal standard deviations; their correlations are not returned.
///
/// # Usage
/// Use independent component measurements; do not reuse an output as independent inputs without correlations.
///
/// # Precision and provenance
/// Precision: `f64` analytic first-order propagation, with `libm::hypot` to accumulate standard deviations.
/// Same elementary vector identity as [`sub`]; no additional source text was read.
///
/// # Errors
/// A value or standard deviation is not finite.
///
/// # Examples
/// ```
/// use ricemath_orbit::{uncertain::Measured, uncertain_vectors::sub_u};
/// let m = |v| Measured::new(v, 0.01).unwrap();
/// let a = [m(3.0), m(4.0), m(1.0)];
/// let r = sub_u(a, [m(2.0), m(-1.0), m(5.0)]).unwrap();
/// assert!(r[0].std_dev > 0.0);
/// ```
///
/// # See also
/// [`sub`] gives the value without uncertainty.
///
/// # References
///
/// - Same method as [`sub`]; see its references.
/// - Status: complete.
pub fn sub_u(
    a: [Measured<f64>; 3],
    b: [Measured<f64>; 3],
) -> Result<[Uncertain<f64>; 3], UncertainError> {
    let value = sub(a.map(|p| p.value()), b.map(|p| p.value()));
    let spread = core::array::from_fn(|i| {
        let sa = a.get(i).map_or(0.0, Measured::std_dev);
        let sb = b.get(i).map_or(0.0, Measured::std_dev);
        libm::hypot(sa, sb)
    });
    finite_vector(value, spread)
}

/// [`dot`] for independent measured vector components. Use it to estimate uncertainty in `dot`.
///
/// The derivatives are `b_i` with respect to `a_i` and `a_i` with respect to `b_i`.
/// The value is the plain result, bit for bit. Units and frame are those of [`dot`].
/// The result has the units of the plain function.
///
/// # Usage
/// Use independent component measurements; do not reuse an output as independent inputs without correlations.
///
/// # Precision and provenance
/// Precision: `f64` analytic first-order propagation, with `libm::hypot` to accumulate standard deviations.
/// Same elementary vector identity as [`dot`]; no additional source text was read.
///
/// # Errors
/// A value or standard deviation is not finite.
///
/// # Examples
/// ```
/// use ricemath_orbit::{uncertain::Measured, uncertain_vectors::dot_u};
/// let m = |v| Measured::new(v, 0.01).unwrap();
/// let a = [m(3.0), m(4.0), m(1.0)];
/// let r = dot_u(a, [m(2.0), m(-1.0), m(5.0)]).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
/// [`dot`] gives the value without uncertainty.
///
/// # References
///
/// - Same method as [`dot`]; see its references.
/// - Status: complete.
pub fn dot_u(
    a: [Measured<f64>; 3],
    b: [Measured<f64>; 3],
) -> Result<Uncertain<f64>, UncertainError> {
    let value = dot(a.map(|p| p.value()), b.map(|p| p.value()));
    let mut spread = 0.0;
    for (ai, bi) in a.iter().zip(b) {
        spread = libm::hypot(spread, bi.value() * ai.std_dev());
        spread = libm::hypot(spread, ai.value() * bi.std_dev());
    }
    let [result] = finite_vector([value], [spread])?;
    Ok(result)
}

/// [`cross`] for independent measured vector components. Use it to estimate uncertainty in `cross`.
///
/// For component `a_j b_k - a_k b_j`, the derivatives are `b_k`, `-b_j`, `-a_k`, `a_j`.
/// The value is the plain result, bit for bit. Units and frame are those of [`cross`].
/// The outputs are marginal standard deviations; their correlations are not returned.
///
/// # Usage
/// Use independent component measurements; do not reuse an output as independent inputs without correlations.
///
/// # Precision and provenance
/// Precision: `f64` analytic first-order propagation, with `libm::hypot` to accumulate standard deviations.
/// Same elementary vector identity as [`cross`]; no additional source text was read.
///
/// # Errors
/// A value or standard deviation is not finite.
///
/// # Examples
/// ```
/// use ricemath_orbit::{uncertain::Measured, uncertain_vectors::cross_u};
/// let m = |v| Measured::new(v, 0.01).unwrap();
/// let a = [m(3.0), m(4.0), m(1.0)];
/// let r = cross_u(a, [m(2.0), m(-1.0), m(5.0)]).unwrap();
/// assert!(r[0].std_dev > 0.0);
/// ```
///
/// # See also
/// [`cross`] gives the value without uncertainty.
///
/// # References
///
/// - Same method as [`cross`]; see its references.
/// - Status: complete.
pub fn cross_u(
    a: [Measured<f64>; 3],
    b: [Measured<f64>; 3],
) -> Result<[Uncertain<f64>; 3], UncertainError> {
    let value = cross(a.map(|p| p.value()), b.map(|p| p.value()));
    let [ax, ay, az] = a;
    let [bx, by, bz] = b;
    let component = |aj: Measured<f64>, ak: Measured<f64>, bj: Measured<f64>, bk: Measured<f64>| {
        libm::hypot(
            libm::hypot(bk.value() * aj.std_dev(), bj.value() * ak.std_dev()),
            libm::hypot(ak.value() * bj.std_dev(), aj.value() * bk.std_dev()),
        )
    };
    let spread = [
        component(ay, az, by, bz),
        component(az, ax, bz, bx),
        component(ax, ay, bx, by),
    ];
    finite_vector(value, spread)
}

/// [`norm`] for independent measured vector components. Use it to estimate uncertainty in `norm`.
///
/// Away from zero the derivative with respect to `a_i` is `a_i / norm(a)`.
/// The value is the plain result, bit for bit. Units and frame are those of [`norm`].
/// The result has the units of the plain function.
///
/// # Usage
/// Use independent component measurements; do not reuse an output as independent inputs without correlations.
///
/// # Precision and provenance
/// Precision: `f64` analytic first-order propagation, with `libm::hypot` to accumulate standard deviations.
/// Same elementary vector identity as [`norm`]; no additional source text was read.
///
/// # Errors
/// A value or standard deviation is not finite. At zero norm, a nonzero input standard deviation has no single derivative.
///
/// # Examples
/// ```
/// use ricemath_orbit::{uncertain::Measured, uncertain_vectors::norm_u};
/// let m = |v| Measured::new(v, 0.01).unwrap();
/// let a = [m(3.0), m(4.0), m(1.0)];
/// let r = norm_u(a).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
/// [`norm`] gives the value without uncertainty.
///
/// # References
///
/// - Same method as [`norm`]; see its references.
/// - Status: complete.
pub fn norm_u(a: [Measured<f64>; 3]) -> Result<Uncertain<f64>, UncertainError> {
    let value = norm(a.map(|p| p.value()));
    let mut spread = 0.0;
    for p in a {
        if p.std_dev() > 0.0 {
            if value == 0.0 {
                return Err(vector_unavailable());
            }
            spread = libm::hypot(spread, (p.value() / value) * p.std_dev());
        }
    }
    let [result] = finite_vector([value], [spread])?;
    Ok(result)
}

/// Error for a non-finite result or an undefined vector derivative.
fn vector_unavailable() -> UncertainError {
    UncertainError::Unavailable(crate::uncertain::Unavailable {
        reason: "no finite value or single finite vector derivative at this input",
    })
}

/// Check all components before returning marginal uncertainties.
fn finite_vector<const N: usize>(
    value: [f64; N],
    spread: [f64; N],
) -> Result<[Uncertain<f64>; N], UncertainError> {
    if value.iter().chain(spread.iter()).all(|v| v.is_finite()) {
        Ok(join(value, spread, None))
    } else {
        Err(vector_unavailable())
    }
}
