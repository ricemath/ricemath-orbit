//! Numbers with an uncertainty: the types of the `_u` and `_propagate` calls.
//!
//! A plain call does not use this module. A `_u` call takes one [`Measured`] for each real input,
//! in the order of the plain call, and gives an [`Uncertain`] result: the plain value, a standard
//! deviation and an optional [`Warning`]. A `_propagate` call takes arrays of values and standard
//! deviations and an optional correlation matrix, and gives a [`Propagated`] with the gradient.
//!
//! The output variance is the sum over i and j of `g[i] g[j] u[i] u[j] r[i][j]`.

use core::fmt;

use crate::error::Error;
use crate::float::Float;

/// A value with its standard deviation (the unit of the value; a difference for a temperature).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}

impl<T: Float> Measured<T> {
    /// A measured number. Use it as one input of a `_u` function.
    ///
    /// The value is not checked here: the function that receives it checks its range.
    ///
    /// # Usage
    ///
    /// Build one `Measured` for each input of a `_u` function.
    ///
    /// # Errors
    ///
    /// [`UncertainError::BadStdDev`] when `std_dev` is negative, infinite or `NaN`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_orbit::uncertain::Measured;
    /// let m = Measured::new(1.0_f64, 0.1).unwrap();
    /// assert_eq!(m.value(), 1.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::new`], [`Measured::exact`], [`Measured::value`], [`Measured::std_dev`].
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        if std_dev.is_finite() && std_dev >= T::ZERO {
            Ok(Self { value, std_dev })
        } else {
            Err(UncertainError::BadStdDev { input: "" })
        }
    }

    /// An exact number (standard deviation 0). Use it for an input without uncertainty.
    ///
    /// # Usage
    ///
    /// Build one `Measured` for each input of a `_u` function.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_orbit::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::new`], [`Measured::exact`], [`Measured::value`], [`Measured::std_dev`].
    #[must_use]
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::ZERO,
        }
    }

    /// The value. Use it to read the nominal number back.
    ///
    /// # Usage
    ///
    /// Build one `Measured` for each input of a `_u` function.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_orbit::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).value(), 2.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::new`], [`Measured::exact`], [`Measured::value`], [`Measured::std_dev`].
    #[must_use]
    pub fn value(&self) -> T {
        self.value
    }

    /// The standard deviation. Use it to read the uncertainty back.
    ///
    /// # Usage
    ///
    /// Build one `Measured` for each input of a `_u` function.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_orbit::uncertain::Measured;
    /// assert_eq!(Measured::new(2.0_f64, 0.5).unwrap().std_dev(), 0.5);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::new`], [`Measured::exact`], [`Measured::value`], [`Measured::std_dev`].
    #[must_use]
    pub fn std_dev(&self) -> T {
        self.std_dev
    }
}

/// The kind of a [`Warning`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// The nominal value plus or minus 2 standard deviations leaves the range of an input.
    NearLimit,
}

/// A warning on a result that is still complete.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// The kind.
    pub kind: WarningKind,
    /// The name of the input.
    pub input: &'static str,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            WarningKind::NearLimit => write!(f, "near_limit: {}", self.input),
        }
    }
}

/// A result with its standard deviation.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Uncertain<T> {
    /// The value; the same bits as the plain result.
    pub value: T,
    /// The standard deviation.
    ///
    /// # Usage
    ///
    /// Build one `Measured` for each input of a `_u` function.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_orbit::uncertain::Measured;
    /// assert_eq!(Measured::new(2.0_f64, 0.5).unwrap().std_dev(), 0.5);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured::new`], [`Measured::exact`], [`Measured::value`], [`Measured::std_dev`].
    pub std_dev: T,
    /// A warning, when there is one.
    pub warning: Option<Warning>,
}

impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        if let Some(w) = &self.warning {
            write!(f, " (warning: {w})")?;
        }
        Ok(())
    }
}

/// One output that has no correct standard deviation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// Why.
    pub reason: &'static str,
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}

/// One output of a function with more outputs.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;

/// Why an uncertain call gave no result.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum UncertainError {
    /// A standard deviation is negative, infinite or `NaN`.
    BadStdDev {
        /// The name of the input; empty when not known.
        input: &'static str,
    },
    /// The correlation matrix is not symmetric, has a diagonal other than 1, or is not
    /// positive semidefinite.
    BadCorrelation {
        /// What is wrong.
        reason: &'static str,
    },
    /// The output has no correct standard deviation.
    Unavailable(Unavailable),
    /// The plain call failed.
    Plain(Error),
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => {
                write!(f, "std_dev is negative, infinite or NaN")
            }
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(u) => write!(f, "{u}"),
            Self::Plain(e) => write!(f, "{e}"),
        }
    }
}

impl core::error::Error for UncertainError {}

impl From<Error> for UncertainError {
    fn from(e: Error) -> Self {
        Self::Plain(e)
    }
}

/// The result of a `_propagate` call with one output.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Propagated<T, const N: usize> {
    /// The value, standard deviation and warning.
    pub output: Uncertain<T>,
    /// The partial derivative of the output for each input (also of an exact input).
    pub gradient: [T; N],
}

/// Reads `m[i][j]`, or `fallback` when out of range.
fn at<T: Float, const N: usize>(m: &[[T; N]; N], i: usize, j: usize, fallback: T) -> T {
    m.get(i)
        .and_then(|row| row.get(j))
        .copied()
        .unwrap_or(fallback)
}

/// Checks the correlation matrix: symmetric, unit diagonal, positive semidefinite.
pub(crate) fn check_correlation<T: Float, const N: usize>(
    r: &[[T; N]; N],
) -> Result<(), UncertainError> {
    let tol = T::from(1000) * T::EPSILON;
    for i in 0..N {
        for j in 0..N {
            let rij = at(r, i, j, T::NAN);
            let rji = at(r, j, i, T::NAN);
            if !rij.is_finite() || !rji.is_finite() {
                return Err(UncertainError::BadCorrelation {
                    reason: "is not finite",
                });
            }
            if rij != rji {
                return Err(UncertainError::BadCorrelation {
                    reason: "is not symmetric",
                });
            }
            if i == j && rij != T::ONE {
                return Err(UncertainError::BadCorrelation {
                    reason: "has a diagonal other than 1",
                });
            }
        }
    }
    // Cholesky for a semidefinite matrix, with a tolerance.
    let mut l = [[T::ZERO; N]; N];
    for j in 0..N {
        let mut d = T::ONE;
        for k in 0..j {
            let v = at(&l, j, k, T::ZERO);
            d = d - v * v;
        }
        if d < -tol {
            return Err(UncertainError::BadCorrelation {
                reason: "is not positive semidefinite",
            });
        }
        let piv = if d > tol { d.sqrt() } else { T::ZERO };
        for i in (j + 1)..N {
            let mut s = at(r, i, j, T::ZERO);
            for k in 0..j {
                s = s - at(&l, i, k, T::ZERO) * at(&l, j, k, T::ZERO);
            }
            let lij = if piv > T::ZERO {
                s / piv
            } else if s.abs() > tol.sqrt() {
                return Err(UncertainError::BadCorrelation {
                    reason: "is not positive semidefinite",
                });
            } else {
                T::ZERO
            };
            if let Some(c) = l.get_mut(i).and_then(|row| row.get_mut(j)) {
                *c = lij;
            }
        }
        if let Some(c) = l.get_mut(j).and_then(|row| row.get_mut(j)) {
            *c = piv;
        }
    }
    Ok(())
}

/// The standard deviation of the output from the gradient, the standard deviations and the
/// correlation matrix (identity when `None`).
pub(crate) fn std_dev_of<T: Float, const N: usize>(
    gradient: &[T; N],
    std_dev: &[T; N],
    correlation: Option<&[[T; N]; N]>,
) -> T {
    let mut weighted = [T::ZERO; N];
    for ((w, g), s) in weighted.iter_mut().zip(gradient).zip(std_dev) {
        *w = *g * *s;
    }
    let mut var = T::ZERO;
    for (i, gi) in weighted.iter().enumerate() {
        for (j, gj) in weighted.iter().enumerate() {
            let r = match correlation {
                Some(m) => at(m, i, j, T::ZERO),
                None if i == j => T::ONE,
                None => T::ZERO,
            };
            var = var + *gi * *gj * r;
        }
    }
    if var > T::ZERO { var.sqrt() } else { T::ZERO }
}

/// The seam rule. `sides` holds the gradient on each side of the seam (for several near seams,
/// one gradient for each combination of sides) and `step` is the size of the step of the value
/// at the seam. The side with the largest standard deviation `u` is chosen.
///
/// A corner (`step <= 0.01 u`) adds `step` to the standard deviation: the returned gradient is the
/// chosen one scaled by `(u + step) / u`, so a correlated calculation after this one sees the same
/// deviation. A jump (`step > 0.01 u`) is unavailable with `reason`.
pub(crate) fn seam_gradient<T: Float, const N: usize>(
    sides: &[[T; N]],
    step: T,
    std_dev: &[T; N],
    correlation: Option<&[[T; N]; N]>,
    reason: &'static str,
) -> Result<[T; N], Unavailable> {
    let mut best = [T::ZERO; N];
    let mut u = T::ZERO;
    let mut first = true;
    for g in sides {
        let ug = std_dev_of(g, std_dev, correlation);
        if first || ug > u {
            best = *g;
            u = ug;
            first = false;
        }
    }
    let step = step.abs();
    let corner = step <= (T::ONE / T::from(100)) * u || step == T::ZERO;
    if !corner {
        return Err(Unavailable { reason });
    }
    if u > T::ZERO && step > T::ZERO {
        let k = (u + step) / u;
        for g in &mut best {
            *g = *g * k;
        }
    }
    Ok(best)
}

/// The gradients of the four combinations of sides of two near seams (sum of the side slopes).
pub(crate) fn side_combinations<T: Float, const N: usize>(
    first: &[[T; N]; 2],
    second: &[[T; N]; 2],
) -> [[T; N]; 4] {
    let mut out = [[T::ZERO; N]; 4];
    let mut k = 0;
    for a in first {
        for b in second {
            if let Some(o) = out.get_mut(k) {
                for ((x, y), z) in o.iter_mut().zip(a).zip(b) {
                    *x = *y + *z;
                }
            }
            k += 1;
        }
    }
    out
}

/// Checks the standard deviations of a `_propagate` call, naming the input.
pub(crate) fn check_std_devs<T: Float, const N: usize>(
    std_dev: &[T; N],
    names: &[&'static str; N],
) -> Result<(), UncertainError> {
    for (s, n) in std_dev.iter().zip(names.iter()) {
        if !(s.is_finite() && *s >= T::ZERO) {
            return Err(UncertainError::BadStdDev { input: n });
        }
    }
    Ok(())
}

/// Builds the result of a `_propagate` call from the plain value and the gradient.
pub(crate) fn assemble<T: Float, const N: usize>(
    value: T,
    gradient: [T; N],
    std_dev: &[T; N],
    correlation: Option<&[[T; N]; N]>,
    warning: Option<Warning>,
) -> Result<Propagated<T, N>, UncertainError> {
    if gradient.iter().any(|g| !g.is_finite()) {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the derivative is not finite",
        }));
    }
    let s = std_dev_of(&gradient, std_dev, correlation);
    if !s.is_finite() {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the standard deviation is not finite",
        }));
    }
    Ok(Propagated {
        output: Uncertain {
            value,
            std_dev: s,
            warning,
        },
        gradient,
    })
}

/// A near-limit warning for `input` when `value +/- 2 std_dev` leaves the range: it goes
/// below the closed end `lo` or reaches the open end `hi`.
pub(crate) fn near<T: Float>(
    input: &'static str,
    value: T,
    std_dev: T,
    lo: Option<T>,
    hi: Option<T>,
) -> Option<Warning> {
    let w = T::TWO * std_dev;
    let low = lo.is_some_and(|l| value - w < l);
    let high = hi.is_some_and(|h| value + w >= h);
    if low || high {
        Some(Warning {
            kind: WarningKind::NearLimit,
            input,
        })
    } else {
        None
    }
}

/// A near-limit warning for `input` when `cond` holds.
pub(crate) fn warn_if(cond: bool, input: &'static str) -> Option<Warning> {
    cond.then_some(Warning {
        kind: WarningKind::NearLimit,
        input,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seam_corner_adds_the_step_and_scales_the_gradient() {
        // u = 1e-2 on the larger side; the step 1e-5 is below 1% of u: a corner.
        let sd = [0.01_f64, 0.0];
        let sides = [[1.0, 0.0], [-2.0, 0.0]];
        let g = seam_gradient(&sides, 1e-5, &sd, None, "jump").unwrap();
        let u = std_dev_of(&g, &sd, None);
        assert!((u - (0.02 + 1e-5)).abs() < 1e-15, "{u}");
        // Correlated inputs: a later calculation with the scaled gradient gets the same deviation.
        let corr = [[1.0, 0.5], [0.5, 1.0]];
        let sd2 = [0.01_f64, 0.02];
        let g = seam_gradient(&[[1.0, 1.0], [-1.0, 0.5]], 1e-5, &sd2, Some(&corr), "jump").unwrap();
        let want = std_dev_of(&[1.0, 1.0], &sd2, Some(&corr)) + 1e-5;
        assert!((std_dev_of(&g, &sd2, Some(&corr)) - want).abs() < 1e-15);
    }

    #[test]
    fn seam_jump_is_unavailable_and_other_outputs_keep_values() {
        let sd = [0.01_f64];
        // Step 1 is far above 1% of u = 0.01: a jump for this output only.
        assert!(seam_gradient(&[[1.0]], 1.0, &sd, None, "jump").is_err());
        // A second output of the same call with step 0 keeps its value.
        assert!(seam_gradient(&[[1.0]], 0.0, &sd, None, "jump").is_ok());
    }

    #[test]
    fn two_near_seams_take_the_largest_of_four_combinations() {
        let sd = [0.01_f64, 0.01];
        let c = side_combinations(&[[1.0, 0.0], [-1.0, 0.0]], &[[0.0, 3.0], [0.0, -3.0]]);
        let g = seam_gradient(&c, 0.0, &sd, None, "jump").unwrap();
        let u = std_dev_of(&g, &sd, None);
        assert!((u - 0.01 * 10.0_f64.sqrt()).abs() < 1e-15);
    }

    #[test]
    fn measured_checks_std_dev() {
        assert!(Measured::new(1.0_f64, 0.1).is_ok());
        assert!(Measured::new(1.0_f64, -0.1).is_err());
        assert!(Measured::new(1.0_f64, f64::NAN).is_err());
        assert!(Measured::new(1.0_f64, f64::INFINITY).is_err());
        assert_eq!(Measured::exact(2.0_f64).std_dev().to_bits(), 0);
    }

    #[test]
    fn correlation_is_checked() {
        assert!(check_correlation(&[[1.0_f64, 0.5], [0.5, 1.0]]).is_ok());
        assert!(check_correlation(&[[1.0_f64, 0.5], [0.4, 1.0]]).is_err());
        assert!(check_correlation(&[[2.0_f64, 0.0], [0.0, 1.0]]).is_err());
        assert!(check_correlation(&[[1.0_f64, 1.5], [1.5, 1.0]]).is_err());
        assert!(check_correlation(&[[1.0_f64, 1.0], [1.0, 1.0]]).is_ok());
    }
}
