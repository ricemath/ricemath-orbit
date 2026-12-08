//! Lambert transfers with zero or more full revolutions, by universal variables (PLAN C10).
//! Fixtures: `values.tsv` / `values_f32.tsv`, `lambert`, `prograde/<field>` or
//! `retrograde/<field>` (`v1_x` .. `v2_z`), arguments `r1 r2 tof mu`; bound `128 eps scale`.
//!
//! Check finite nonzero r1, then r2, then finite positive tof and mu; reject collinearity.
//! With `n1=|r1|`, `n2=|r2|`, `cr=r1 x r2`, `theta=atan2(|cr|,r1.r2)`, set
//! `tm=1` when `(cr_z>=0)==(direction==Prograde)`, else -1; `A=tm sqrt(2 n1 n2) cos(theta/2)`.
//! Seed Stumpff functions give `y=n1+n2+A(psi c3-1)/sqrt(c2)`, `chi=sqrt(y/c2)`,
//! `t=(chi^3 c3+A sqrt(y))/sqrt(mu)`. Negative y counts as below the target time.
//! Bracket with `hi=4 pi^2(1-EPSILON)`, `lo=-4 pi^2`, doubling lo until below tof
//! (2000 attempts; errors or exhaustion give `NoValue`). Safeguarded Illinois bisection
//! takes at most 300 steps (else `NoConvergence`), resolving the bracket to
//! `2 EPSILON max(|lo|,|hi|,MIN_POSITIVE)` and selecting the end with smaller residual.
//!
//! Stable forms: `b=sqrt(2)A`, `y=y0+b psi c2(psi/4)/4`; compute `y0=n1+n2-b`
//! via radius and quarter-angle differences for A>0. Short hyperbolic transfers use y
//! as coordinate: `psi=-16 asinh(sqrt((y0-y)/(2b)))^2`. Combine cancelling long
//! hyperbolic time terms analytically. With `f=1-y/n1`, `g=A sqrt(y/mu)`, `gdot=1-y/n2`,
//! velocities are `v1=(r2-f r1)/g`, `v2=(gdot r2-r1)/g`, resolved radially/transversely
//! near opposite endpoints; each component passes `value`.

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
    /// Selects a root coordinate while preserving the zero-revolution method.
    fn coordinate(&mut self, multi: Option<(u32, bool)>) -> Result<T, Error> {
        if let Some((revs, right)) = multi {
            self.solve_multi(revs, right)
        } else {
            self.short = self.a > T::ZERO && self.sample(T::ZERO)?.1 > T::ZERO;
            self.solve()
        }
    }

    /// Time residual and y with the absolute half-angle required beyond 2 pi.
    fn multi_sample(&self, psi: T) -> Result<(T, T), Error> {
        let c2 = stumpff_c2(psi)?;
        let c3 = stumpff_c3(psi)?;
        let y = self.radii + self.a * (psi * c3 - T::ONE) / c2.sqrt();
        let chi = (y / c2).sqrt();
        Ok((
            value(y)?,
            value((chi * chi * chi * c3 + self.a * y.sqrt()) / self.sqrt_mu - self.tof)?,
        ))
    }

    /// Analytic derivative of the time equation; its sign brackets the minimum.
    fn slope(&self, psi: T) -> Result<T, Error> {
        let c2 = stumpff_c2(psi)?;
        let c3 = stumpff_c3(psi)?;
        let (y, _) = self.multi_sample(psi)?;
        let d2 = (T::ONE - psi * c3 - T::TWO * c2) / (T::TWO * psi);
        let d3 = (c2 - T::from(3) * c3) / (T::TWO * psi);
        let dy = self.a * c2.sqrt() / T::from(4);
        let chi = (y / c2).sqrt();
        value(
            chi * chi * chi * (d3 + T::from(3) * T::HALF * c3 * (dy / y - d2 / c2))
                + self.a * dy / (T::TWO * y.sqrt()),
        )
    }

    /// Bisects the slope, then the selected monotone side of the time curve.
    fn solve_multi(&self, revs: u32, right: bool) -> Result<T, Error> {
        // Split the integer into exactly representable u16 limbs; no narrowing casts.
        let base = T::from(u16::MAX) + T::ONE;
        let n = T::from(u16::try_from(revs >> 16).map_err(|_| no_value("revolutions"))?) * base
            + T::from(
                u16::try_from(revs & u32::from(u16::MAX)).map_err(|_| no_value("revolutions"))?,
            );
        let limit = T::from(4) * T::PI * T::PI;
        let low = limit * n * n;
        let high = limit * (n + T::ONE) * (n + T::ONE);
        if high - low <= T::from(16) * T::EPSILON * high {
            return Err(no_value("revolution interval is not representable"));
        }
        let (mut lo, mut hi) = (low, high);
        for _ in 0..300 {
            let mid = lo + (hi - lo) * T::HALF;
            if mid <= lo || mid >= hi {
                break;
            }
            if self.slope(mid)? < T::ZERO {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let minimum = lo + (hi - lo) * T::HALF;
        let residual = self.multi_sample(minimum)?.1;
        if residual > T::ZERO {
            return Err(no_value("time below multi-revolution minimum"));
        }
        if residual == T::ZERO {
            return Ok(minimum);
        }
        // Singular endpoints have infinite time and need never be evaluated.
        let (mut lo, mut hi) = if right {
            (minimum, high)
        } else {
            (low, minimum)
        };
        for _ in 0..300 {
            let mid = lo + (hi - lo) * T::HALF;
            if mid <= lo || mid >= hi {
                return Ok(if lo <= low {
                    hi
                } else if hi >= high
                    || self.multi_sample(lo)?.1.abs() < self.multi_sample(hi)?.1.abs()
                {
                    lo
                } else {
                    hi
                });
            }
            let residual = self.multi_sample(mid)?.1;
            if residual == T::ZERO {
                return Ok(mid);
            }
            if (residual < T::ZERO) == right {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        Err(Error::NoConvergence {
            reason: "multi-revolution Lambert time equation",
        })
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
/// Returns `v1=(r2-f r1)/g`, `v2=(gdot r2-r1)/g`; method in the module doc.
/// Direction selects angular momentum about z. Positions must be finite and
/// nonzero; time and mu finite and positive, with consistent units L, t, L^3/t^2.
///
/// # Usage
///
/// Find endpoint velocities from two positions and a flight time; use
/// [`propagate`](crate::propagate()) when the initial velocity is already known, or
/// [`lambert_multi`] for transfers with complete revolutions.
/// `r1` and `r2` have finite components in one length unit `L` and are nonzero;
/// `tof` is finite and positive in `t`, and `mu` is finite and positive in `L^3/t^2`.
/// Returned velocities are in `L/t`; `direction` selects angular momentum about z.
/// Do not mix length units or supply collinear endpoints, even opposite ones.
///
/// # Precision and provenance
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/lambert.yaml`; no text source read); locator: missing.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `r1`, `r2`, `tof`, or `mu`, checked in order;
/// [`Error::NoValue`] for collinearity, unrepresentable values, or bracket failure;
/// [`Error::NoConvergence`] after 300 iterations without a resolved bracket.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::{Direction, lambert};
/// // A quarter circular period in consistent normalized units.
/// let transfer = lambert([1.0_f64, 0.0, 0.0], [0.0, 1.0, 0.0],
///     core::f64::consts::FRAC_PI_2, 1.0, Direction::Prograde).unwrap();
/// assert!(transfer.v1[0].abs() <= 128.0 * f64::EPSILON);
/// assert!((transfer.v1[1] - 1.0).abs() <= 128.0 * f64::EPSILON);
/// ```
///
/// # See also
///
/// [`lambert_multi`] permits complete revolutions; [`propagate`](crate::propagate()) advances
/// a known state; [`crate::hohmann`] plans a circular coplanar transfer.
pub fn lambert<T: Float>(
    r1: [T; 3],
    r2: [T; 3],
    tof: T,
    mu: T,
    direction: Direction,
) -> Result<Lambert<T>, Error> {
    transfer(r1, r2, tof, mu, direction, None)
}

/// Velocities for a transfer with `revs` complete revolutions.
///
/// For zero revolutions this returns exactly [`lambert`], on either branch.
/// Otherwise the time minimum is found by bisection on the analytic slope in
/// `(4 pi² N², 4 pi² (N+1)²)`. `right_branch` selects the larger universal
/// variable root; false selects the smaller root. Both roots merge at the minimum.
/// Units and direction conventions are the same as [`lambert`].
///
/// # Usage
///
/// Supply endpoint positions in one length unit, positive flight time `tof`, and
/// positive `mu` in the corresponding length and time units. Select the direction,
/// number of complete revolutions, and root branch. Returned velocities use the
/// same length unit per time unit.
///
/// # Precision and provenance
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/lambert_multi.yaml`; no text source read); locator: missing.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid positions, time, or mu, in argument order.
/// [`Error::NoValue`] for collinearity, time below the minimum, or an
/// unrepresentable bracket or result. [`Error::NoConvergence`] if bisection fails.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::{Direction, lambert::lambert_multi};
/// let transfer = lambert_multi([1.0_f64, 0.0, 0.0], [0.0, 1.0, 0.0],
///     10.0, 1.0, Direction::Prograde, 1, false).unwrap();
/// assert!(transfer.v1.iter().all(|v| v.is_finite()));
/// ```
///
/// # See also
///
/// [`lambert`] solves the zero-revolution case; [`Direction`] selects the orbit direction.
pub fn lambert_multi<T: Float>(
    r1: [T; 3],
    r2: [T; 3],
    tof: T,
    mu: T,
    direction: Direction,
    revs: u32,
    right_branch: bool,
) -> Result<Lambert<T>, Error> {
    if revs == 0 {
        return lambert(r1, r2, tof, mu, direction);
    }
    transfer(r1, r2, tof, mu, direction, Some((revs, right_branch)))
}

/// Shared input validation, geometry, and endpoint velocities.
fn transfer<T: Float>(
    r1: [T; 3],
    r2: [T; 3],
    tof: T,
    mu: T,
    direction: Direction,
    multi: Option<(u32, bool)>,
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
    let coordinate = equation.coordinate(multi)?;
    let (y, _) = if multi.is_some() {
        equation.multi_sample(coordinate)?
    } else {
        equation.sample(coordinate)?
    };
    let psi = equation.psi(coordinate);
    let g = a * (y / mu).sqrt();
    let (v1, v2) = if half_cos < T::HALF {
        // Near antipodal endpoints, resolve f/g in a radial/transverse basis.
        let c = if psi >= T::ZERO {
            (psi.sqrt() * T::HALF).cos()
        } else {
            ((-psi).sqrt() * T::HALF).cosh()
        };
        // sqrt(c2) uses |sin(sqrt(psi)/2)| across every revolution.
        let c = if multi.is_some() && (psi.sqrt() * T::HALF).sin() < T::ZERO {
            -c
        } else {
            c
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
    checked_velocities(v1, v2)
}

/// Rejects unrepresentable endpoint components.
fn checked_velocities<T: Float>(v1: [T; 3], v2: [T; 3]) -> Result<Lambert<T>, Error> {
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

/// Semi-major axis and time of the minimum-energy zero-revolution transfer.
///
/// # Usage
/// Returns `(a_m, t_m)` in `L, t` for positions in `L`, positive `mu` in `L^3/t^2`.
///
/// # Precision and provenance
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/lambert_bounds.yaml`; no text source read); locator: missing.
///
/// # Errors
/// [`Error::InvalidInput`] for invalid positions then `mu`, in argument order;
/// [`Error::NoValue`] for collinear endpoints or unrepresentable values.
///
/// # Examples
/// ```
/// use ricemath_orbit::{Direction, lambert::{lambert_min_energy, lambert_parabolic_time}};
/// let (axis, time) = lambert_min_energy([1.0_f64, 0.0, 0.0],
///     [0.0, 1.0, 0.0], 1.0, Direction::Prograde).unwrap();
/// let parabolic = lambert_parabolic_time([1.0, 0.0, 0.0],
///     [0.0, 1.0, 0.0], 1.0, Direction::Prograde).unwrap();
/// assert!(axis > 0.0 && time > parabolic && parabolic > 0.0);
/// ```
///
/// # See also
/// [`lambert_parabolic_time`] gives the zero-energy threshold; [`lambert`] gives velocities.
pub fn lambert_min_energy<T: Float>(
    r1: [T; 3],
    r2: [T; 3],
    mu: T,
    direction: Direction,
) -> Result<(T, T), Error> {
    let (s, difference, chord, short) = bound_geometry(r1, r2, mu, direction)?;
    let axis = s * T::HALF;
    // delta = pi - |beta| avoids asin near one and cancellation at tiny chords.
    let delta = T::TWO * chord.sqrt().atan2(difference.sqrt());
    let factor = if short {
        delta + delta.sin()
    } else {
        T::TAU - delta - delta.sin()
    };
    let time = axis * (axis / mu).sqrt() * factor;
    Ok((value(axis)?, value(time)?))
}

/// Flight time at the parabolic (zero-energy) transfer threshold.
///
/// # Usage
/// Returns time in `t` for positions in `L`, positive `mu` in `L^3/t^2`.
///
/// # Precision and provenance
///
/// `f32` rule: arithmetic runs in `T`; only an input range check may use an exact `f64` copy.
/// read: none (`spec/lambert_bounds.yaml`; no text source read); locator: missing.
///
/// # Errors
/// [`Error::InvalidInput`] for invalid positions then `mu`, in argument order;
/// [`Error::NoValue`] for collinear endpoints or unrepresentable values.
///
/// # Examples
/// See the runnable example of [`lambert_min_energy`], including the parabolic bound.
///
/// # See also
/// [`lambert`] gives endpoint velocities; direction conventions match both bounds.
pub fn lambert_parabolic_time<T: Float>(
    r1: [T; 3],
    r2: [T; 3],
    mu: T,
    direction: Direction,
) -> Result<T, Error> {
    let (s, difference, chord, short) = bound_geometry(r1, r2, mu, direction)?;
    let root_s = s.sqrt();
    let root_d = difference.sqrt();
    let numerator = if short {
        // Factor the difference of cubes, using s-d=c without subtraction.
        chord * ((s + root_s * root_d + difference) / (root_s + root_d))
    } else {
        s * root_s + difference * root_d
    };
    value(T::TWO.sqrt() * numerator / mu.sqrt() / T::from(3))
}

/// Semiperimeter, stable s-c, chord, and whether the transfer angle is below pi.
fn bound_geometry<T: Float>(
    r1: [T; 3],
    r2: [T; 3],
    mu: T,
    direction: Direction,
) -> Result<(T, T, T, bool), Error> {
    check_inputs(r1, r2, T::ONE, mu)?;
    let (n1, n2) = (value(norm(r1))?, value(norm(r2))?);
    let cr = cross(r1, r2);
    let cr_norm = value(norm(cr))?;
    if cr_norm == T::ZERO {
        return Err(no_value("collinear positions do not fix a transfer plane"));
    }
    let [_, _, cr_z] = cr;
    let product = value(dot(r1, r2))?;
    let short = (cr_z >= T::ZERO) == (direction == Direction::Prograde);
    let acute_half = cr_norm.atan2(product.abs()) * T::HALF;
    let half_cos = if product < T::ZERO {
        acute_half.sin()
    } else {
        acute_half.cos()
    };
    let chord = value(norm(sub(r2, r1)))?;
    let perimeter = value(n1 + n2 + chord)?;
    let difference = value(T::TWO * (n1 / perimeter) * half_cos * n2 * half_cos)?;
    Ok((perimeter * T::HALF, difference, chord, short))
}

#[cfg(test)]
mod mutation_tests {
    use super::TimeEquation;
    use crate::{Error, Float};

    fn equation(a: f64, tof: f64) -> TimeEquation<f64> {
        TimeEquation {
            radii: 2.0,
            a,
            sqrt_mu: 1.0,
            tof,
            y0: 2.0 - libm::sqrt(2.0) * a,
            short: false,
        }
    }

    #[test]
    fn slope_matches_independent_difference() {
        for a in [-1.0, 0.0, 1.0] {
            let problem = equation(a, 1.0);
            for factor in [5.0, 8.0, 12.0, 15.0] {
                let psi = factor * core::f64::consts::PI * core::f64::consts::PI;
                let delta = 1e-4;
                let difference = (problem.multi_sample(psi + delta).unwrap().1
                    - problem.multi_sample(psi - delta).unwrap().1)
                    / (2.0 * delta);
                let slope = problem.slope(psi).unwrap();
                assert!((slope - difference).abs() <= 1e-6 * slope.abs().max(1.0));
            }
        }
    }

    #[test]
    fn exact_parabolic_time_does_not_select_short_coordinate() {
        let mut problem = equation(1.0, 1.0);
        problem.tof += problem.sample(0.0).unwrap().1;
        assert_eq!(problem.sample(0.0).unwrap().1.to_bits(), 0.0_f64.to_bits());
        assert_eq!(
            problem.coordinate(None).unwrap().to_bits(),
            0.0_f64.to_bits()
        );
        assert!(!problem.short);
    }

    #[test]
    fn minimum_time_is_included_on_both_branches() {
        for a in [-1.0, 0.0, 0.5, 1.0] {
            let mut problem = equation(a, 1.0);
            // The same minimum applies at every target time; locate it by solving
            // at the threshold from below, using the independently checked slope.
            let mut lo = 4.0 * f64::PI * f64::PI;
            let mut hi = 16.0 * f64::PI * f64::PI;
            for _ in 0..100 {
                let mid = lo + (hi - lo) * 0.5;
                if mid <= lo || mid >= hi {
                    break;
                }
                if problem.slope(mid).unwrap() < 0.0 {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            let minimum = lo + (hi - lo) * 0.5;
            problem.tof += problem.multi_sample(minimum).unwrap().1;
            for right in [false, true] {
                assert_eq!(
                    problem.solve_multi(1, right).unwrap().to_bits(),
                    minimum.to_bits()
                );
            }
            problem.tof = f64::from_bits(problem.tof.to_bits() - 1);
            assert!(matches!(
                problem.solve_multi(1, false),
                Err(Error::NoValue { .. })
            ));
        }
    }

    #[test]
    fn high_revolution_limb_has_a_positive_minimum() {
        let problem = equation(1.0, 1.0);
        for revs in [65_536, 65_537, 131_072] {
            assert_eq!(
                problem.solve_multi(revs, false),
                Err(Error::NoValue {
                    reason: "time below multi-revolution minimum"
                })
            );
        }
    }

    #[test]
    fn singular_endpoints_are_never_returned() {
        let problem = equation(0.0, f64::MAX / 16.0);
        for revs in [1_u32, 2, 3, 65_536, 65_537] {
            let n = f64::from(revs);
            let limit = 4.0 * f64::PI * f64::PI;
            let low = limit * n * n;
            let high = limit * (n + 1.0) * (n + 1.0);
            assert_eq!(
                problem.solve_multi(revs, false).unwrap().to_bits(),
                low.to_bits() + 1
            );
            assert_eq!(
                problem.solve_multi(revs, true).unwrap().to_bits(),
                high.to_bits() - 1
            );
        }
    }

    #[test]
    fn zero_a_uses_the_regular_coordinate() {
        let mut problem = equation(0.0, 0.5);
        assert!(problem.coordinate(None).unwrap() < 0.0);
        assert!(!problem.short);
    }

    #[test]
    fn zero_revolution_resolves_known_time_samples() {
        for a in [-1.0, 0.0, 1.0] {
            for coordinate in [-30.0, -1.0, 0.0, 1.0, 10.0, 30.0] {
                let mut problem = equation(a, 0.0);
                let (y, time) = problem.sample(coordinate).unwrap();
                if y <= 0.0 || time <= 0.0 {
                    continue;
                }
                problem.tof = time;
                let root = problem.coordinate(None).unwrap();
                let (_, residual) = problem.sample(root).unwrap();
                assert!(
                    residual.abs() <= 4.0 * f64::EPSILON * time,
                    "a {a}, coordinate {coordinate}, residual {residual}"
                );
            }
        }
    }

    #[test]
    fn unrepresentable_intervals_report_the_guard() {
        let problem = TimeEquation {
            radii: 2.0_f32,
            a: 0.0,
            sqrt_mu: 1.0,
            tof: 1.0,
            y0: 2.0,
            short: false,
        };
        assert_eq!(
            problem.solve_multi(128, false),
            Err(Error::NoValue {
                reason: "time below multi-revolution minimum"
            })
        );
        for revs in [1 << 21, 1 << 22, u32::MAX] {
            assert_eq!(
                problem.solve_multi(revs, false),
                Err(Error::NoValue {
                    reason: "revolution interval is not representable"
                })
            );
        }
    }

    #[test]
    fn equal_endpoint_residuals_choose_the_upper_coordinate() {
        let mut problem = equation(0.0, 1.0);
        problem.sqrt_mu = libm::sqrt(f64::MAX);
        let upper = 4.0 * f64::PI * f64::PI * (1.0 - f64::EPSILON);
        assert_eq!(problem.solve().unwrap().to_bits(), upper.to_bits());
    }

    /// A resolved multi-revolution bracket returns the end with the smaller residual,
    /// and the upper end on a tie. Targets are times sampled on both sides of the minimum.
    #[test]
    fn resolved_multi_bracket_returns_the_smaller_residual_end() {
        let (mut ties, mut checked) = (0, 0);
        for a in [-1.0, -0.5, 0.0, 0.5, 1.0, 1.3] {
            for revs in [1_u32, 2] {
                for k in 0..20 {
                    let root_n = f64::from(revs) + 0.05 + 0.045 * f64::from(k);
                    let psi = 4.0 * f64::PI * f64::PI * root_n * root_n;
                    let tof = equation(a, 0.0).multi_sample(psi).unwrap().1;
                    let problem = equation(a, tof);
                    let at = |x: f64| problem.multi_sample(x).unwrap().1;
                    for right in [false, true] {
                        let root = problem.solve_multi(revs, right).unwrap();
                        let own = at(root);
                        let below = f64::from_bits(root.to_bits() - 1);
                        let above = f64::from_bits(root.to_bits() + 1);
                        // The bracket partner is the one neighbour whose residual has the other sign.
                        let flips =
                            |x: f64| own != 0.0 && at(x) != 0.0 && (at(x) < 0.0) != (own < 0.0);
                        let partner = match (flips(below), flips(above)) {
                            (true, false) => below,
                            (false, true) => above,
                            _ => continue,
                        };
                        checked += 1;
                        let (mine, theirs) = (own.abs(), at(partner).abs());
                        assert!(mine <= theirs, "a {a} revs {revs} k {k} right {right}");
                        if mine.to_bits() == theirs.to_bits() {
                            ties += 1;
                            assert!(root > partner, "tie: a {a} revs {revs} k {k} right {right}");
                        }
                    }
                }
            }
        }
        assert!(checked >= 100, "checked {checked}");
        assert!(ties >= 1, "no tie seen");
    }
}

#[cfg(test)]
mod boundary_tests {
    use super::TimeEquation;

    fn equation<T: crate::Float>(radii: T, a: T) -> TimeEquation<T> {
        TimeEquation {
            radii,
            a,
            sqrt_mu: T::ONE,
            tof: T::ZERO,
            y0: radii - T::TWO.sqrt() * a,
            short: false,
        }
    }

    #[test]
    fn time_at_psi_of_minus_one_uses_the_stumpff_form() {
        for j in [1_u16, 2, 5, 9, 15] {
            let a = -f32::from(j) / 64.0;
            let narrow = equation(2.0_f32, a);
            let y0 = f64::from(narrow.y0);
            let wide = TimeEquation {
                y0,
                ..equation(2.0_f64, f64::from(a))
            };
            let want = wide.sample(-1.0).unwrap().1;
            let want: f32 = std::format!("{want}").parse().unwrap();
            let got = narrow.sample(-1.0).unwrap().1;
            assert_eq!(got.to_bits(), want.to_bits(), "{j}");
        }
    }

    #[test]
    fn zero_a_gives_the_bits_of_a_vanishing_positive_a() {
        for j in 17..400_u16 {
            let psi = -f64::from(j) / 16.0;
            let zero = equation(2.0, 0.0).sample(psi).unwrap().1;
            let tiny = equation(2.0, 1.0e-300).sample(psi).unwrap().1;
            assert_eq!(zero.to_bits(), tiny.to_bits(), "{psi}");
        }
    }

    #[test]
    fn a_tie_of_the_two_last_residuals_returns_the_upper_coordinate() {
        let mut ties = 0;
        for j in 0..4000_u16 {
            let mut problem = equation(2.0_f32, 0.5);
            problem.tof = 20.0 + f32::from(j) / 64.0;
            for right in [false, true] {
                let Ok(got) = problem.solve_multi(1, right) else {
                    continue;
                };
                let residual = |bits| problem.multi_sample(f32::from_bits(bits)).unwrap().1;
                let here = residual(got.to_bits());
                if here == 0.0 {
                    continue;
                }
                ties += u32::from(residual(got.to_bits() - 1) == -here);
                if residual(got.to_bits() - 1) == -here { std::println!("T {j} {right}"); }
            }
        }
        assert!(ties > 0);
    }

    #[test]
    fn a_zero_slope_closes_the_minimum_bracket_from_above() {
        let mut flat = 0;
        for j in 1..200_u16 {
            let mut problem = equation(2.0_f32, f32::from(j) / 128.0);
            // The first coordinate of the interval where the slope is not negative.
            let pi = core::f32::consts::PI;
            let (mut lo, mut hi) = ((5.0 * pi * pi).to_bits(), (15.0 * pi * pi).to_bits());
            while hi - lo > 1 {
                let mid = lo + (hi - lo) / 2;
                if problem.slope(f32::from_bits(mid)).unwrap() < 0.0 {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            if problem.slope(f32::from_bits(hi)).unwrap() != 0.0 {
                continue;
            }
            flat += 1;
            problem.tof = problem.multi_sample(f32::from_bits(hi)).unwrap().1;
            let got = problem.solve_multi(1, false).unwrap();
            assert!(got.to_bits() <= hi, "{j}");
        }
        assert!(flat > 0);
    }
}
