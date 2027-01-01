//! Caller-buffer f64 table operations, defined by the corresponding scalar calls.
//!
//! All lengths are checked before writing. Every row is evaluated, even after an
//! error: failed rows receive NaN and the first scalar error is returned.
use core::fmt;

use crate::three_body::cr3bp_angular_rate;
use crate::{Error, eccentric_from_mean, stumpff_c2, true_from_mean};

/// A mismatched column length or the first failed scalar row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BatchError {
    /// A column differs from the caller's result length; nothing was written.
    Length {
        /// Input column name.
        name: &'static str,
        /// Required length (the result length).
        expected: usize,
        /// Actual input length.
        found: usize,
    },
    /// A scalar call failed; all rows have nevertheless been written.
    Element {
        /// Zero-based row index of the first failure.
        index: usize,
        /// Unmodified error returned by the scalar function.
        error: Error,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Length {
                name,
                expected,
                found,
            } => write!(f, "{name}: expected {expected} elements, found {found}"),
            Self::Element { index, error } => write!(f, "row {index}: {error}"),
        }
    }
}

impl core::error::Error for BatchError {}

fn length(name: &'static str, found: usize, expected: usize) -> Result<(), BatchError> {
    if found == expected {
        Ok(())
    } else {
        Err(BatchError::Length {
            name,
            expected,
            found,
        })
    }
}

fn rows(
    values: impl Iterator<Item = Result<f64, Error>>,
    out: &mut [f64],
) -> Result<(), BatchError> {
    let mut first = Ok(());
    for (index, (value, dest)) in values.zip(out).enumerate() {
        match value {
            Ok(value) => *dest = value,
            Err(error) => {
                *dest = f64::NAN;
                if first.is_ok() {
                    first = Err(BatchError::Element { index, error });
                }
            }
        }
    }
    first
}

/// The eccentric anomalies of orbit records. Use it to solve a table of mean anomalies.
///
/// # Usage
/// Supply one f64 column per scalar input and an equally sized output slice.
/// Units and valid ranges are those of the scalar call; errors name the first failed row.
///
/// # Examples
/// ```
/// use ricemath_orbit::batch::eccentric_from_mean_batch;
/// let mut out = [0.0; 2];
/// assert!(eccentric_from_mean_batch(&[0.25, 0.5], &[0.4, 0.4], &mut out).is_ok());
/// ```
///
/// # See also
/// The scalar definitions and the batch contract are described in the module documentation.
///
/// # Errors
/// Returns a length mismatch before writing, or the first scalar error and row index.
///
/// # Precision and provenance
///
/// This batch calls [`eccentric_from_mean`] in `f64` for every row, preserving its bits.
/// No `f32` batch form is exposed; no arithmetic is fused or reordered.
/// Scalar relation: `spec/kepler.yaml`; batch contract: `spec/batch.md`.
/// Citation read: none; locator: missing. No new numerical formula is introduced.
///
/// # References
///
/// - Same method as [`eccentric_from_mean`]; see its references.
/// - Status: complete.
pub fn eccentric_from_mean_batch(
    mean_anomaly: &[f64],
    e: &[f64],
    out: &mut [f64],
) -> Result<(), BatchError> {
    length("mean_anomaly", mean_anomaly.len(), out.len())?;
    length("e", e.len(), out.len())?;
    rows(
        mean_anomaly
            .iter()
            .zip(e)
            .map(|(&m, &e)| eccentric_from_mean(m, e)),
        out,
    )
}

/// The true anomalies of orbit records. Use it to convert a table of mean anomalies.
///
/// # Usage
/// Supply one f64 column per scalar input and an equally sized output slice.
/// Units and valid ranges are those of the scalar call; errors name the first failed row.
///
/// # Examples
/// ```
/// use ricemath_orbit::batch::true_from_mean_batch;
/// let mut out = [0.0; 2];
/// assert!(true_from_mean_batch(&[0.25, 0.5], &[0.4, 0.4], &mut out).is_ok());
/// ```
///
/// # See also
/// The scalar definitions and the batch contract are described in the module documentation.
///
/// # Errors
/// Returns a length mismatch before writing, or the first scalar error and row index.
///
/// # Precision and provenance
///
/// This batch calls [`true_from_mean`] in `f64` for every row, preserving its bits.
/// No `f32` batch form is exposed; no arithmetic is fused or reordered.
/// Scalar relation: `spec/kepler.yaml`; batch contract: `spec/batch.md`.
/// Citation read: none; locator: missing. No new numerical formula is introduced.
///
/// # References
///
/// - Same method as [`true_from_mean`]; see its references.
/// - Status: complete.
pub fn true_from_mean_batch(
    mean_anomaly: &[f64],
    e: &[f64],
    out: &mut [f64],
) -> Result<(), BatchError> {
    length("mean_anomaly", mean_anomaly.len(), out.len())?;
    length("e", e.len(), out.len())?;
    rows(
        mean_anomaly
            .iter()
            .zip(e)
            .map(|(&m, &e)| true_from_mean(m, e)),
        out,
    )
}

/// Stumpff c2 coefficients of orbit records. Use it to evaluate a table of universal variables.
///
/// # Usage
/// Supply one f64 column per scalar input and an equally sized output slice.
/// Units and valid ranges are those of the scalar call; errors name the first failed row.
///
/// # Examples
/// ```
/// use ricemath_orbit::batch::stumpff_c2_batch;
/// let mut out = [0.0; 2];
/// assert!(stumpff_c2_batch(&[0.25, 0.5], &mut out).is_ok());
/// ```
///
/// # See also
/// The scalar definitions and the batch contract are described in the module documentation.
///
/// # Errors
/// Returns a length mismatch before writing, or the first scalar error and row index.
///
/// # Precision and provenance
///
/// This batch calls [`stumpff_c2`] in `f64` for every row, preserving its bits.
/// No `f32` batch form is exposed; no arithmetic is fused or reordered.
/// Scalar relation: `spec/stumpff.yaml`; batch contract: `spec/batch.md`.
/// Citation read: none; locator: missing. No new numerical formula is introduced.
///
/// # References
///
/// - Same method as [`stumpff_c2`]; see its references.
/// - Status: complete.
pub fn stumpff_c2_batch(psi: &[f64], out: &mut [f64]) -> Result<(), BatchError> {
    length("psi", psi.len(), out.len())?;
    rows(psi.iter().map(|&p| stumpff_c2(p)), out)
}

/// CR3BP angular rates of orbit records. Use it to convert a table of gravitational scales.
///
/// # Usage
/// Supply one f64 column per scalar input and an equally sized output slice.
/// Units and valid ranges are those of the scalar call; errors name the first failed row.
///
/// # Examples
/// ```
/// use ricemath_orbit::batch::cr3bp_angular_rate_batch;
/// let mut out = [0.0; 2];
/// assert!(cr3bp_angular_rate_batch(&[1.0, 2.0], &[0.5, 0.75], &mut out).is_ok());
/// ```
///
/// # See also
/// The scalar definitions and the batch contract are described in the module documentation.
///
/// # Errors
/// Returns a length mismatch before writing, or the first scalar error and row index.
///
/// # Precision and provenance
///
/// This batch calls [`cr3bp_angular_rate`] in `f64` for every row, preserving its bits.
/// No `f32` batch form is exposed; no arithmetic is fused or reordered.
/// Scalar relation: `spec/three_body.yaml`; batch contract: `spec/batch.md`.
/// Citation read: none; locator: missing. No new numerical formula is introduced.
///
/// # References
///
/// - Same method as [`cr3bp_angular_rate`]; see its references.
/// - Status: complete.
pub fn cr3bp_angular_rate_batch(
    mu_total: &[f64],
    a: &[f64],
    out: &mut [f64],
) -> Result<(), BatchError> {
    length("mu_total", mu_total.len(), out.len())?;
    length("a", a.len(), out.len())?;
    rows(
        mu_total
            .iter()
            .zip(a)
            .map(|(&mu, &a)| cr3bp_angular_rate(mu, a)),
        out,
    )
}
