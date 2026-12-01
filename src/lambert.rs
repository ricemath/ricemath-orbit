//! The Lambert problem: the transfer orbit between two positions in a given time (no full
//! revolution), by the universal-variable method.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, function `lambert`; variant
//! `prograde/<field>` or `retrograde/<field>` with the field `v1_x` .. `v2_z` of the result;
//! arguments `r1_x r1_y r1_z r2_x r2_y r2_z tof mu`.
//!
//! Inputs, checked first in this order: each part of `r1` finite and `r1` not the zero vector
//! (name `"r1"`); the same for `r2` (`"r2"`); `tof` finite and greater than 0; `mu` finite and
//! greater than 0.
//!
//! Method (design point C10 of `PLAN.md`):
//!
//! 1. `n1 = |r1|`, `n2 = |r2|`, `cr = r1 x r2`; `|cr| == 0` (the positions are collinear: the
//!    plane is not fixed) gives `Error::NoValue`. `theta = atan2(|cr|, r1 . r2)` in `(0, pi)`.
//!    `tm = 1` when (`cr_z >= 0`) equals (`direction == Prograde`), else `tm = -1` (the long
//!    way). `A = tm sqrt(2 n1 n2) cos(theta / 2)` (the textbook form
//!    `sin(dnu) sqrt(n1 n2 / (1 - cos(dnu)))` is 0/0 near `dnu = 0`).
//! 2. With `c2`, `c3` of `crate::stumpff`: `y(psi) = n1 + n2 + A (psi c3 - 1) / sqrt(c2)`;
//!    where `y >= 0`, `t(psi) = (chi^3 c3 + A sqrt(y)) / sqrt(mu)` with `chi = sqrt(y / c2)`.
//!    `t` rises with `psi` on `y >= 0`, and goes to infinity at `psi = 4 pi^2`.
//! 3. Bracket: `hi = 4 pi^2 (1 - EPSILON)`; `lo = -4 pi^2`, doubled (`lo = 2 lo`) while
//!    `y(lo) >= 0` and `t(lo) > tof` (at most 2000 times; an error of a Stumpff function or the
//!    limit gives `Error::NoValue`). A point with `y < 0` counts as `t < tof`.
//! 4. Bisection with the Illinois step on `t(psi) - tof` until the bracket width is at most
//!    `2 EPSILON max(|lo|, |hi|, 1)`; at most 300 steps, then `Error::NoConvergence`. `psi` is
//!    the end with the smaller residual.
//! 5. `f = 1 - y / n1`, `g = A sqrt(y / mu)`, `gdot = 1 - y / n2`;
//!    `v1 = (r2 - f r1) / g`, `v2 = (gdot r2 - r1) / g`, each part through
//!    `crate::error::value`.
//!
//! The tolerance of the rows is `k = 128` times `eps` times the condition scale (the scale is
//! large near `theta = pi`, where the plane of the transfer is ill-conditioned).

use crate::error::{Error, invalid, no_value, value};
use crate::float::Float;
use crate::stumpff::{stumpff_c2, stumpff_c3};
use crate::types::{Direction, Lambert};
use crate::vector::{cross, dot, norm, scale, sub};

/// The scalar time equation with geometry and units held fixed.
struct TimeEquation<T> {
    radii: T,
    a: T,
    sqrt_mu: T,
    tof: T,
    y0: T,
}

impl<T: Float> TimeEquation<T> {
    /// Returns y and the time residual. A negative y is below every positive time.
    fn sample(&self, psi: T) -> Result<(T, T), Error> {
        let c2 = stumpff_c2(psi)?;
        let c3 = stumpff_c3(psi)?;
        // Half-angle identities avoid cancellation in psi*c3 - 1 and in y.
        let b = T::TWO.sqrt() * self.a;
        let y = value(self.y0 + b * psi * stumpff_c2(psi / T::from(4))? / T::from(4))?;
        if y < T::ZERO {
            return Ok((y, -self.tof));
        }
        let chi = (y / c2).sqrt();
        let time = if psi < -T::ONE && self.a < T::ZERO {
            // Expand the cancelling hyperbolic time terms before evaluating them.
            let s = (-psi).sqrt();
            let h = (s * T::HALF).sinh();
            let c = (s * T::HALF).cosh();
            let numerator = self.radii * (T::TWO * h * c - s)
                + b * (s * c - T::TWO * h);
            y.sqrt() * numerator / (T::TWO * T::TWO.sqrt() * h * h * h)
        } else {
            chi * chi * chi * c3 + self.a * y.sqrt()
        };
        let residual = time / self.sqrt_mu - self.tof;
        Ok((y, value(residual)?))
    }

    /// Brackets the zero-revolution root and applies safeguarded Illinois steps.
    fn solve(&self) -> Result<T, Error> {
        let limit = T::from(4) * T::PI * T::PI;
        let mut hi = limit * (T::ONE - T::EPSILON);
        let mut lo = -limit;
        let mut lower = self.sample(lo)?;
        let mut bracketed = false;
        for _ in 0..2000 {
            if lower.0 < T::ZERO || lower.1 <= T::ZERO {
                bracketed = true;
                break;
            }
            lo = lo * T::TWO;
            lower = self.sample(lo)?;
        }
        if !bracketed {
            return Err(no_value("Lambert time bracket limit"));
        }
        let mut upper = self.sample(hi)?;
        let mut wl = lower.1;
        let mut wh = upper.1;
        let mut previous_lower = None;
        for _ in 0..300 {
            let width = hi - lo;
            let tolerance = T::TWO * T::EPSILON * lo.abs().max(hi.abs()).max(T::ONE);
            if width <= tolerance {
                return Ok(if lower.1.abs() < upper.1.abs() {
                    lo
                } else {
                    hi
                });
            }
            // Keep the Illinois secant away from the ends to guarantee bracket contraction.
            let fraction = -wl / (wh - wl);
            let fraction = if fraction > T::ONE / T::from(10) && fraction < T::from(9) / T::from(10)
            {
                fraction
            } else {
                T::HALF
            };
            let psi = lo + fraction * width;
            let sample = self.sample(psi)?;
            if sample.1 == T::ZERO {
                return Ok(psi);
            }
            if sample.1 < T::ZERO {
                lo = psi;
                lower = sample;
                wl = sample.1;
                if previous_lower == Some(true) {
                    wh = wh * T::HALF;
                } else {
                    wh = upper.1;
                }
                previous_lower = Some(true);
            } else {
                hi = psi;
                upper = sample;
                wh = sample.1;
                if previous_lower == Some(false) {
                    wl = wl * T::HALF;
                } else {
                    wl = lower.1;
                }
                previous_lower = Some(false);
            }
        }
        Err(Error::NoConvergence {
            reason: "Lambert time equation",
        })
    }
}

/// Velocities at the ends of a transfer without a full revolution.
///
/// Solves the universal-variable time equation using Stumpff functions, then returns
/// `v1 = (r2 - f r1) / g` and `v2 = (gdot r2 - r1) / g`. The direction selects the
/// sign of angular momentum about the z axis. The module doc describes the method.
/// Each position must have finite components and a nonzero norm; `tof` and `mu` must
/// be finite and positive. Units must be consistent: positions in L, time in t,
/// and `mu` in L^3/t^2.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid `r1`, `r2`, `tof`, or `mu`, checked in
/// that order. Returns [`Error::NoValue`] for collinear positions, an unrepresentable
/// intermediate or result, or failure to bracket the time. Returns
/// [`Error::NoConvergence`] if 300 iterations do not resolve the root bracket.
///
/// # Example
///
/// A quarter circular orbit has unit speed, within `1e-12` in these units.
///
/// ```
/// use ricemath_orbit::{Direction, lambert::lambert};
/// let transfer = lambert([1.0_f64, 0.0, 0.0], [0.0, 1.0, 0.0],
///     core::f64::consts::FRAC_PI_2, 1.0, Direction::Prograde).unwrap();
/// assert!(transfer.v1[0].abs() < 1e-12);
/// assert!((transfer.v1[1] - 1.0).abs() < 1e-12);
/// assert!((transfer.v2[0] + 1.0).abs() < 1e-12);
/// ```
pub fn lambert<T: Float>(
    r1: [T; 3],
    r2: [T; 3],
    tof: T,
    mu: T,
    direction: Direction,
) -> Result<Lambert<T>, Error> {
    for (name, r) in [("r1", r1), ("r2", r2)] {
        if r.iter().any(|x| !x.is_finite()) || r.iter().all(|x| *x == T::ZERO) {
            return Err(invalid(name, "must have finite parts and be nonzero"));
        }
    }
    for (name, x) in [("tof", tof), ("mu", mu)] {
        if !x.is_finite() || x <= T::ZERO {
            return Err(invalid(name, "must be finite and greater than 0"));
        }
    }
    let n1 = value(norm(r1))?;
    let n2 = value(norm(r2))?;
    let cr = cross(r1, r2);
    let cr_norm = value(norm(cr))?;
    if cr_norm == T::ZERO {
        return Err(no_value("collinear positions do not fix a transfer plane"));
    }
    let [_, _, cr_z] = cr;
    let product = value(dot(r1, r2))?;
    let theta = cr_norm.atan2(product);
    let tm = if (cr_z >= T::ZERO) == (direction == Direction::Prograde) {
        T::ONE
    } else {
        -T::ONE
    };
    let half_cos = if product < T::ZERO {
        (cr_norm.atan2(-product) * T::HALF).sin()
    } else {
        (theta * T::HALF).cos()
    };
    let root_product = (n1 * n2).sqrt();
    let a = value(tm * T::TWO.sqrt() * root_product * half_cos)?;
    let radial_difference = n1.sqrt() - n2.sqrt();
    let quarter_sin = (theta / T::from(4)).sin();
    let y0 = if tm > T::ZERO {
        radial_difference * radial_difference
            + T::from(4) * root_product * quarter_sin * quarter_sin
    } else {
        n1 + n2 + T::TWO * root_product * half_cos
    };
    let equation = TimeEquation {
        radii: value(n1 + n2)?,
        a,
        sqrt_mu: mu.sqrt(),
        tof,
        y0,
    };
    let psi = equation.solve()?;
    let (y, _) = equation.sample(psi)?;
    let f = T::ONE - y / n1;
    let g = a * (y / mu).sqrt();
    let gdot = T::ONE - y / n2;
    let [vx, vy, vz] = sub(r2, scale(f, r1));
    let [wx, wy, wz] = sub(scale(gdot, r2), r1);
    Ok(Lambert {
        v1: [value(vx / g)?, value(vy / g)?, value(vz / g)?],
        v2: [value(wx / g)?, value(wy / g)?, value(wz / g)?],
    })
}
