//! Lambert transfers without a full revolution, using universal variables (PLAN C10).
//!
//! Fixtures: `values.tsv` and `values_f32.tsv`, function `lambert`, variants
//! `prograde/<field>` and `retrograde/<field>` (`v1_x` .. `v2_z`); arguments
//! `r1_x r1_y r1_z r2_x r2_y r2_z tof mu`. Bounds: `128 eps scale`.
//!
//! Check finite, nonzero `r1`, then `r2`, then finite positive `tof` and `mu`.
//! With `n1 = |r1|`, `n2 = |r2|`, `cr = r1 x r2`, reject collinearity.
//! Set `theta = atan2(|cr|, r1.r2)` and `tm = 1` when `(cr_z >= 0)` equals
//! `(direction == Prograde)`, otherwise `-1`. Then
//! `A = tm sqrt(2 n1 n2) cos(theta/2)` avoids the textbook sine quotient's 0/0.
//!
//! `y = n1 + n2 + A (psi c3 - 1)/sqrt(c2)`, `chi = sqrt(y/c2)`, and
//! `t = (chi^3 c3 + A sqrt(y))/sqrt(mu)`, with seed Stumpff functions.
//! Time increases on `y >= 0` up to `psi = 4 pi^2`; negative y is below `tof`.
//! Bracket with `hi = 4 pi^2 (1 - EPSILON)`, `lo = -4 pi^2`, doubling lo
//! until below `tof` (2000 attempts; Stumpff errors or exhaustion give `NoValue`).
//! Safeguarded Illinois bisection takes at most 300 steps (else `NoConvergence`),
//! resolving the bracket to `2 EPSILON max(|lo|, |hi|, MIN_POSITIVE)` and
//! selecting the endpoint with smaller residual. Relative resolution near zero
//! preserves short-transfer accuracy; secants near an endpoint use a midpoint.
//!
//! Stable evaluation uses `b = sqrt(2) A`, `y = y0 + b psi c2(psi/4)/4`.
//! Compute `y0 = n1+n2-b` via radius and quarter-angle differences when A > 0.
//! Short hyperbolic transfers use y as coordinate, with
//! `psi = -16 asinh(sqrt((y0-y)/(2b)))^2`. Long hyperbolic time terms are
//! combined analytically. Velocities use `f = 1-y/n1`, `g = A sqrt(y/mu)`,
//! `gdot = 1-y/n2`, `v1 = (r2-f r1)/g`, `v2 = (gdot r2-r1)/g`, resolved
//! radially and transversely near opposite endpoints; each part passes `value`.

use crate::error::{Error, invalid, no_value, value};
use crate::float::Float;
use crate::stumpff::{stumpff_c2, stumpff_c3};
use crate::types::{Direction, Lambert};
use crate::vector::{add, cross, dot, norm, scale, sub};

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
        let psi = self.psi(coordinate);
        let c2 = stumpff_c2(psi)?;
        let c3 = stumpff_c3(psi)?;
        let b = T::TWO.sqrt() * self.a;
        // The short branch retains y directly; the other branch uses a half angle.
        let y = if self.short {
            coordinate
        } else {
            value(self.y0 + b * psi * stumpff_c2(psi / T::from(4))? / T::from(4))?
        };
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

    /// Converts the coordinate, inverting the half-angle identity for short transfers.
    fn psi(&self, coordinate: T) -> T {
        if !self.short {
            return coordinate;
        }
        let h = ((self.y0 - coordinate).max(T::ZERO) / (T::TWO * T::TWO.sqrt() * self.a))
            .sqrt()
            .asinh();
        -T::from(16) * h * h
    }

    /// Brackets the zero-revolution root and applies safeguarded Illinois steps.
    fn solve(&self) -> Result<T, Error> {
        let limit = T::from(4) * T::PI * T::PI;
        let hi = if self.short {
            self.y0
        } else {
            limit * (T::ONE - T::EPSILON)
        };
        let mut lo = if self.short { T::ZERO } else { -limit };
        for step in 0..2000 {
            if self.sample(lo)?.1 <= T::ZERO {
                break;
            }
            if step == 1999 {
                return Err(no_value("Lambert time bracket limit"));
            }
            lo = lo * T::TWO;
        }
        // Endpoints hold coordinate, true residual, and Illinois weight.
        let residual = self.sample(lo)?.1;
        let mut lower = (lo, residual, residual);
        let residual = self.sample(hi)?.1;
        let mut upper = (hi, residual, residual);
        let mut previous_lower = None;
        for _ in 0..300 {
            let width = upper.0 - lower.0;
            let magnitude = lower.0.abs().max(upper.0.abs()).max(T::MIN_POSITIVE);
            // Relative resolution preserves short-transfer y near zero.
            if width <= T::TWO * T::EPSILON * magnitude {
                return Ok(if lower.1.abs() < upper.1.abs() {
                    lower.0
                } else {
                    upper.0
                });
            }
            let fraction = -lower.2 / (upper.2 - lower.2);
            let fraction = if fraction > T::ONE / T::from(10) && fraction < T::from(9) / T::from(10)
            {
                fraction
            } else {
                T::HALF
            };
            let coordinate = lower.0 + fraction * width;
            let residual = self.sample(coordinate)?.1;
            if residual == T::ZERO {
                return Ok(coordinate);
            }
            let is_lower = residual < T::ZERO;
            let (replaced, retained) = if is_lower {
                (&mut lower, &mut upper)
            } else {
                (&mut upper, &mut lower)
            };
            *replaced = (coordinate, residual, residual);
            retained.2 = if previous_lower == Some(is_lower) {
                retained.2 * T::HALF
            } else {
                retained.1
            };
            previous_lower = Some(is_lower);
        }
        Err(Error::NoConvergence {
            reason: "Lambert time equation",
        })
    }
}

/// Velocities at the ends of a transfer without a full revolution.
///
/// Solves the universal-variable time equation, returning `v1 = (r2 - f r1) / g`
/// and `v2 = (gdot r2 - r1) / g`. Direction selects angular momentum about z.
/// Positions must be finite and nonzero; `tof` and `mu` finite and positive.
/// Units must agree: position L, time t, `mu` L^3/t^2. Method in the module doc.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `r1`, `r2`, `tof`, or `mu`, checked in order;
/// [`Error::NoValue`] for collinearity, unrepresentable values, or bracket failure;
/// [`Error::NoConvergence`] after 300 iterations without a resolved bracket.
///
/// # Example
///
/// Quarter circular orbit, with velocity error below `1e-12`:
/// ```
/// use ricemath_orbit::{Direction, lambert::lambert};
/// let transfer = lambert([1.0_f64, 0.0, 0.0], [0.0, 1.0, 0.0],
///     core::f64::consts::FRAC_PI_2, 1.0, Direction::Prograde).unwrap();
/// assert!(transfer.v1[0].abs() < 1e-12);
/// assert!((transfer.v1[1] - 1.0).abs() < 1e-12);
/// ```
pub fn lambert<T: Float>(
    r1: [T; 3],
    r2: [T; 3],
    tof: T,
    mu: T,
    direction: Direction,
) -> Result<Lambert<T>, Error> {
    check_inputs(r1, r2, tof, mu)?;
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
    let psi = equation.psi(coordinate);
    let g = a * (y / mu).sqrt();
    let (v1, v2) = if half_cos < T::HALF {
        // Near antipodal endpoints, resolve f/g in a radial/transverse basis.
        let c = if psi >= T::ZERO {
            (psi.sqrt() * T::HALF).cos()
        } else {
            ((-psi).sqrt() * T::HALF).cosh()
        };
        let radial = c * (T::TWO * mu / y).sqrt();
        let vr1 = T::TWO * n2 * half_cos * half_cos / g - radial;
        let vr2 = radial - T::TWO * n1 * half_cos * half_cos / g;
        let e1 = scale(T::ONE / n1, r1);
        let e2 = scale(T::ONE / n2, r2);
        let normal = scale(T::ONE / cr_norm, cr);
        let sin_theta = cr_norm / (n1 * n2);
        (
            add(scale(vr1, e1), scale(n2 * sin_theta / g, cross(normal, e1))),
            add(scale(vr2, e2), scale(n1 * sin_theta / g, cross(normal, e2))),
        )
    } else {
        let f = T::ONE - y / n1;
        let gdot = T::ONE - y / n2;
        (
            sub(r2, scale(f, r1)).map(|v| v / g),
            sub(scale(gdot, r2), r1).map(|v| v / g),
        )
    };
    let [x1, y1, z1] = v1;
    let [x2, y2, z2] = v2;
    Ok(Lambert {
        v1: [value(x1)?, value(y1)?, value(z1)?],
        v2: [value(x2)?, value(y2)?, value(z2)?],
    })
}

/// Checks inputs in signature order before computing geometry.
fn check_inputs<T: Float>(r1: [T; 3], r2: [T; 3], tof: T, mu: T) -> Result<(), Error> {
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
    Ok(())
}
