//! Izzo Lambert transfers with zero or more full revolutions (PLAN "Later": [Izzo method](https://en.wikipedia.org/wiki/Lambert%27s_problem)).
//!
//! Method (Izzo, 2015, Celestial Mechanics and Dynamical Astronomy 121, 1-15): with chord
//! `c=|r2-r1|`, `s=(n1+n2+c)/2`, `lambda=sqrt(1-c/s)` (negative for a transfer angle above pi)
//! and `T=sqrt(2 mu/s^3) tof`, the Lagrange time equation is solved for the free variable `x`
//! in `(-1, inf)`. Zero revolutions: one root, bracketed and bisected. `N` revolutions: two
//! roots on either side of the time minimum (`x` in `(-1, 1)`), found by a [golden-section](https://en.wikipedia.org/wiki/Golden-section_search)
//! search for the minimum and then [bisection](https://en.wikipedia.org/wiki/Bisection_method). Velocities are the radial and transverse parts
//! of the paper. Near `x=1` the elliptic time terms cancel, so accuracy there is reduced.
//! No source text was read here; the method is written from the mathematics only.

use crate::error::{invalid, no_value};
use crate::vector::{add, cross, norm, scale, sub};
use crate::{Direction, Error, Float, Lambert};

/// Dimensionless time of flight for the free variable `x`; `T::MAX` outside the domain.
fn time_of_x<T: Float>(x: T, lambda: T, revs: u16) -> T {
    let one = T::ONE;
    let two = T::TWO;
    if x <= -one || (revs > 0 && x >= one) {
        return T::MAX;
    }
    let l2 = lambda * lambda;
    let d = one - x * x;
    if x == one {
        return two / T::from(3_u16) * (one - l2 * lambda);
    }
    if x < one {
        let a = one / d;
        let alpha = two * x.acos();
        let beta = two.copysign(lambda) * (l2 * d).sqrt().asin();
        let rev = T::TAU * T::from(revs);
        a * a.sqrt() * T::HALF * (alpha - alpha.sin() - beta + beta.sin() + rev)
    } else {
        let na = one / -d;
        let alpha = two * (x + (x * x - one).sqrt()).ln();
        let beta = two.copysign(lambda) * (l2 * -d).sqrt().asinh();
        na * na.sqrt() * T::HALF * (alpha.sinh() - alpha - beta.sinh() + beta)
    }
}

/// Bisection of `time_of_x(x) - target` on `[lo, hi]`; `decreasing` gives the slope sign.
fn bisect<T: Float>(
    mut lo: T,
    mut hi: T,
    target: T,
    lambda: T,
    revs: u16,
    decreasing: bool,
) -> Result<T, Error> {
    for _ in 0..4000 {
        let mid = lo + (hi - lo) * T::HALF;
        if mid <= lo || mid >= hi {
            break;
        }
        let above = time_of_x(mid, lambda, revs) > target;
        if above == decreasing {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let x = lo + (hi - lo) * T::HALF;
    if x.is_finite() {
        Ok(x)
    } else {
        Err(no_value("Izzo root is not finite"))
    }
}

/// Velocities by the [Izzo method](https://en.wikipedia.org/wiki/Lambert%27s_problem) for a transfer with no complete revolution.
/// Use it to plan travel with less than one full revolution.
///
/// # Usage
/// Positions in `L`, `tof` in `t`, `mu` in `L^3/t^2`; velocities in `L/t`. `tof` and `mu` must be
/// finite and greater than 0, positions finite and nonzero, and not collinear with the centre.
///
/// # Precision and provenance
/// `f32` rule: arithmetic runs in `T`. Accuracy falls near the parabolic transfer.
/// read: none (`spec/lambert_izzo.yaml`; no text source read); locator: missing.
/// Method: Izzo, "Revisiting Lambert's problem", Celest. Mech. Dyn. Astron. 121 (2015).
///
/// # Errors
/// [`Error::InvalidInput`] for invalid positions, `tof` or `mu`; [`Error::NoValue`] for collinear
/// positions or a non-finite result.
///
/// # Examples
/// ```
/// use ricemath_orbit::{Direction, lambert_izzo::lambert_izzo};
/// let t = lambert_izzo([1.0_f64, 0.0, 0.0], [0.0, 1.0, 0.0], 1.0, 1.0, Direction::Prograde)
///     .unwrap();
/// assert!(t.v1[1] > 0.0);
/// ```
///
/// # See also
/// [`lambert_izzo_multi`] adds complete revolutions; [`lambert`](fn@crate::lambert) is the
/// [universal-variable solver](https://en.wikipedia.org/wiki/Universal_variable_formulation).
///
/// # References
///
/// - Izzo (2014), Revisiting Lambert’s problem, locator missing; role: algorithm; read: none.
/// - Method: `docs/methods/lambert_izzo.md#lambert_izzo`.
/// - Gap: no source was read: the paper is named with locator missing.
pub fn lambert_izzo<T: Float>(
    r1: [T; 3],
    r2: [T; 3],
    tof: T,
    mu: T,
    direction: Direction,
) -> Result<Lambert<T>, Error> {
    izzo(r1, r2, tof, mu, direction, 0, false)
}

/// Velocities by the [Izzo method](https://en.wikipedia.org/wiki/Lambert%27s_problem) for `revs` complete revolutions and one of the two roots.
/// Use it to compare longer travel options.
///
/// `right_branch` selects the root with larger `x`. That root is the low universal-variable
/// branch, so the flag is the opposite of
/// [`lambert_multi`](crate::lambert::lambert_multi)'s `right_branch`.
/// `revs == 0` gives [`lambert_izzo`]. Units and range as [`lambert_izzo`]; `revs` is at most 65535.
///
/// # Usage
/// Choose `revs` of 1 or more, then pick the root with `right_branch`. A `tof` below the
/// minimum time for `revs` gives an error.
///
/// # Precision and provenance
/// `f32` rule: arithmetic runs in `T`. Accuracy falls near the parabolic transfer.
/// read: none (`spec/lambert_izzo.yaml`; no text source read); locator: missing.
///
/// # Errors
/// As [`lambert_izzo`]; `InvalidInput` for `revs` above 65535; `NoValue` when `tof` is below the
/// minimum time for `revs`.
///
/// # Examples
/// ```
/// use ricemath_orbit::{Direction, lambert_izzo::lambert_izzo_multi};
/// let t = lambert_izzo_multi([1.0_f64, 0.0, 0.0], [0.0, 1.0, 0.0], 8.0, 1.0,
///     Direction::Prograde, 1, false).unwrap();
/// assert!(t.v1[1].is_finite());
/// ```
///
/// # See also
/// [`lambert_izzo`] is the zero-revolution form;
/// [`lambert_multi`](crate::lambert::lambert_multi) is the universal-variable form.
///
/// # References
///
/// - Izzo (2014), Revisiting Lambert’s problem, locator missing; role: algorithm; read: none.
/// - Method: `docs/methods/lambert_izzo.md#lambert_izzo_multi`.
/// - Gap: no source was read: the paper is named with locator missing.
pub fn lambert_izzo_multi<T: Float>(
    r1: [T; 3],
    r2: [T; 3],
    tof: T,
    mu: T,
    direction: Direction,
    revs: u32,
    right_branch: bool,
) -> Result<Lambert<T>, Error> {
    let revs = u16::try_from(revs).map_err(|_| invalid("revs", "must be at most 65535"))?;
    izzo(r1, r2, tof, mu, direction, revs, right_branch)
}

fn solve_x<T: Float>(lambda: T, t: T, revs: u16, right: bool) -> Result<T, Error> {
    Ok(if revs == 0 {
        let mut hi = T::TWO;
        for _ in 0..2000 {
            if time_of_x(hi, lambda, 0) < t {
                break;
            }
            hi = hi * T::TWO;
        }
        bisect(-T::ONE, hi, t, lambda, 0, true)?
    } else {
        // Golden-section search for the time minimum on (-1, 1).
        let g = (T::from(3_u16) - T::from(5_u16).sqrt()) * T::HALF;
        let (mut a, mut b) = (-T::ONE, T::ONE);
        for _ in 0..400 {
            let c = a + g * (b - a);
            let d = b - g * (b - a);
            if !(c > a && d < b && c < d) {
                break;
            }
            if time_of_x(c, lambda, revs) < time_of_x(d, lambda, revs) {
                b = d;
            } else {
                a = c;
            }
        }
        let xm = (a + b) * T::HALF;
        if time_of_x(xm, lambda, revs) > t {
            return Err(no_value("time below multi-revolution minimum"));
        }
        if right {
            bisect(xm, T::ONE, t, lambda, revs, false)?
        } else {
            bisect(-T::ONE, xm, t, lambda, revs, true)?
        }
    })
}

fn izzo<T: Float>(
    r1: [T; 3],
    r2: [T; 3],
    tof: T,
    mu: T,
    direction: Direction,
    revs: u16,
    right: bool,
) -> Result<Lambert<T>, Error> {
    for (name, r) in [("r1", r1), ("r2", r2)] {
        if r.iter().any(|v| !v.is_finite()) || r.iter().all(|v| *v == T::ZERO) {
            return Err(invalid(name, "must have finite parts and be nonzero"));
        }
    }
    for (name, v) in [("tof", tof), ("mu", mu)] {
        if !v.is_finite() || v <= T::ZERO {
            return Err(invalid(name, "must be finite and greater than 0"));
        }
    }
    let n1 = norm(r1);
    let n2 = norm(r2);
    let chord = norm(sub(r2, r1));
    let h = cross(r1, r2);
    let hn = norm(h);
    if !(n1.is_finite() && n2.is_finite() && chord.is_finite() && hn.is_finite()) || hn == T::ZERO {
        return Err(no_value("collinear positions do not fix a transfer plane"));
    }
    let s = (n1 + n2 + chord) * T::HALF;
    let mut lambda = (T::ONE - chord / s).max(T::ZERO).sqrt();
    let ih = scale(T::ONE / hn, h);
    let ir1 = scale(T::ONE / n1, r1);
    let ir2 = scale(T::ONE / n2, r2);
    let mut it1 = cross(ih, ir1);
    let mut it2 = cross(ih, ir2);
    let [_, _, hz] = h;
    if (hz >= T::ZERO) != (direction == Direction::Prograde) {
        lambda = -lambda;
        it1 = scale(-T::ONE, it1);
        it2 = scale(-T::ONE, it2);
    }
    let t = (T::TWO * mu / (s * s * s)).sqrt() * tof;
    let x = solve_x(lambda, t, revs, right)?;
    let gamma = (mu * s * T::HALF).sqrt();
    let rho = (n1 - n2) / chord;
    let sigma = (T::ONE - rho * rho).max(T::ZERO).sqrt();
    let y = (T::ONE - lambda * lambda * (T::ONE - x * x)).sqrt();
    let ly = lambda * y;
    let vr1 = gamma * ((ly - x) - rho * (ly + x)) / n1;
    let vr2 = -gamma * ((ly - x) + rho * (ly + x)) / n2;
    let vt = gamma * sigma * (y + lambda * x);
    let v1 = add(scale(vr1, ir1), scale(vt / n1, it1));
    let v2 = add(scale(vr2, ir2), scale(vt / n2, it2));
    if v1.iter().chain(v2.iter()).any(|v| !v.is_finite()) {
        return Err(no_value("Izzo velocities are not finite"));
    }
    Ok(Lambert { v1, v2 })
}

#[rustfmt::skip]
#[path = "generated/lambert_izzo.rs"]
mod forms;
pub use forms::*;
