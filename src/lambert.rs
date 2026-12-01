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
//! Evaluation uses equivalent half-angle forms to avoid cancellation. With
//! `b = sqrt(2) A` and `C = cos(sqrt(psi)/2)` (or `cosh(sqrt(-psi)/2)`),
//! `y = y0 + b psi c2(psi/4)/4`, where `y0 = n1 + n2 - b` is computed
//! from squared radius and quarter-angle differences for the short direction.
//! For a short hyperbolic transfer, Illinois steps use `y` as the coordinate of
//! `psi = -16 asinh(sqrt((y0-y)/(2b)))^2`; this preserves a tiny positive y.
//! The bracket tolerance is tightened to relative coordinate precision near zero.
//! Long hyperbolic times combine the cancelling terms analytically; near opposite
//! endpoints the f/g velocities are resolved in a radial and transverse basis.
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
    short: bool,
}

impl<T: Float> TimeEquation<T> {
    /// Returns y and the time residual. A negative y is below every positive time.
    fn sample(&self, coordinate: T) -> Result<(T, T), Error> {
        if self.short {
            // On the short hyperbolic branch use y as a coordinate for psi.
            // psi = -16 asinh(sqrt((y0-y)/(2 sqrt(2) A)))^2.
            // This retains the small positive y instead of subtracting it out.
            let y = coordinate;
            let psi = self.short_psi(y);
            let c2 = stumpff_c2(psi)?;
            let c3 = stumpff_c3(psi)?;
            let chi = (y / c2).sqrt();
            let time = (chi * chi * chi * c3 + self.a * y.sqrt()) / self.sqrt_mu;
            return Ok((y, value(time - self.tof)?));
        }
        let psi = coordinate;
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
            let numerator = self.radii * (T::TWO * h * c - s) + b * (s * c - T::TWO * h);
            y.sqrt() * numerator / (T::TWO * T::TWO.sqrt() * h * h * h)
        } else {
            chi * chi * chi * c3 + self.a * y.sqrt()
        };
        let residual = time / self.sqrt_mu - self.tof;
        Ok((y, value(residual)?))
    }

    /// Inverts the half-angle identity on the short hyperbolic branch.
    fn short_psi(&self, y: T) -> T {
        let h = ((self.y0 - y).max(T::ZERO) / (T::TWO * T::TWO.sqrt() * self.a))
            .sqrt()
            .asinh();
        -T::from(16) * h * h
    }

    /// Brackets the zero-revolution root and applies safeguarded Illinois steps.
    fn solve(&self) -> Result<T, Error> {
        let limit = T::from(4) * T::PI * T::PI;
        let mut hi = if self.short {
            self.y0
        } else {
            limit * (T::ONE - T::EPSILON)
        };
        let mut lo = if self.short { T::ZERO } else { -limit };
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
            let magnitude = lo.abs().max(hi.abs());
            // A small positive psi also needs relative resolution: an absolute
            // epsilon in psi can be a large fraction of a short transfer's y.
            let tolerance = T::TWO * T::EPSILON * magnitude.max(T::MIN_POSITIVE);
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
    let mut equation = TimeEquation {
        radii: value(n1 + n2)?,
        a,
        sqrt_mu: mu.sqrt(),
        tof,
        y0,
        short: false,
    };
    equation.short = a > T::ZERO && equation.sample(T::ZERO)?.1 > T::ZERO;
    let coordinate = equation.solve()?;
    let (y, _) = equation.sample(coordinate)?;
    let psi = if equation.short {
        equation.short_psi(y)
    } else {
        coordinate
    };
    if half_cos < T::HALF {
        return plane_velocities(r1, r2, psi, y, mu, a, half_cos);
    }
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

/// Evaluates f/g in a radial and transverse basis near antipodal endpoints.
fn plane_velocities<T: Float>(
    r1: [T; 3], r2: [T; 3], psi: T, y: T, mu: T, a: T, half_cos: T,
) -> Result<Lambert<T>, Error> {
    let n1 = norm(r1);
    let n2 = norm(r2);
    let cr = cross(r1, r2);
    let cr_norm = norm(cr);
        // Resolve velocities in the transfer plane. The direct f/g numerator
        // loses its radial component near an antipodal endpoint.
        let c = if psi >= T::ZERO {
            (psi.sqrt() * T::HALF).cos()
        } else {
            ((-psi).sqrt() * T::HALF).cosh()
        };
        let g = a * (y / mu).sqrt();
        let radial = c * (T::TWO * mu / y).sqrt();
        let vr1 = T::TWO * n2 * half_cos * half_cos / g - radial;
        let vr2 = radial - T::TWO * n1 * half_cos * half_cos / g;
        let e1 = scale(T::ONE / n1, r1);
        let e2 = scale(T::ONE / n2, r2);
        let normal = scale(T::ONE / cr_norm, cr);
        let sin_theta = cr_norm / (n1 * n2);
        let v1 = crate::vector::add(scale(vr1, e1), scale(n2 * sin_theta / g, cross(normal, e1)));
        let v2 = crate::vector::add(scale(vr2, e2), scale(n1 * sin_theta / g, cross(normal, e2)));
        let [x1, y1, z1] = v1;
        let [x2, y2, z2] = v2;
        Ok(Lambert {
            v1: [value(x1)?, value(y1)?, value(z1)?],
            v2: [value(x2)?, value(y2)?, value(z2)?],
        })
}
