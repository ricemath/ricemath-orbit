//! The error type of every function, and the shared input and result checks.
//!
//! Design point C3 (`PLAN.md`). The checks are crate-internal. A function checks its inputs
//! first, in the order of its arguments, and computes nothing before they pass. The first
//! input that fails is the name in the error. A row module writes a check that is not here
//! with [`invalid`], for example
//! `if !(mu.is_finite() && mu > T::ZERO) { return Err(invalid("mu", "must be finite and greater than 0")); }`.

use core::fmt;

use crate::float::Float;

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: `NaN`, infinite, or outside its domain (for example an
    /// eccentricity of 1 for an elliptic function, or a gravitational parameter that is not
    /// greater than 0).
    InvalidInput {
        /// The name of the argument (for example `"e"`, `"mu"`, `"r1"`), or of the field of an
        /// input struct (for example `"p"` of `Classical`).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The inputs are valid, but the quantity has no finite value there (for example a true
    /// anomaly beyond the asymptote of a hyperbola, a transfer plane that two collinear
    /// position vectors do not fix, or a result above the largest value of the type).
    NoValue {
        /// Why.
        reason: &'static str,
    },
    /// An iteration did not meet its stop rule within its step limit.
    NoConvergence {
        /// Which iteration.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
            Self::NoConvergence { reason } => write!(f, "no convergence: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// The error of the input `name`: [`Error::InvalidInput`] with `reason`.
pub(crate) fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// The error of valid inputs without a value: [`Error::NoValue`] with `reason`.
pub(crate) fn no_value(reason: &'static str) -> Error {
    Error::NoValue { reason }
}

/// Checks that `v` is finite (an angle, an anomaly, a time).
pub(crate) fn check_finite<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(invalid(name, "must be finite"))
    }
}

/// Checks the eccentricity `e` of an ellipse: finite, at least 0 and less than 1 (name `"e"`).
pub(crate) fn check_elliptic_e<T: Float>(e: T) -> Result<(), Error> {
    if e.is_finite() && e >= T::ZERO && e < T::ONE {
        Ok(())
    } else {
        Err(invalid("e", "must be finite, at least 0 and less than 1"))
    }
}

/// Checks the eccentricity `e` of a hyperbola: finite and greater than 1 (name `"e"`).
pub(crate) fn check_hyperbolic_e<T: Float>(e: T) -> Result<(), Error> {
    if e.is_finite() && e > T::ONE {
        Ok(())
    } else {
        Err(invalid("e", "must be finite and greater than 1"))
    }
}

/// Returns `v` when it is finite, else [`Error::NoValue`] (design point C3: a result above
/// the largest value of the type).
pub(crate) fn value<T: Float>(v: T) -> Result<T, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(no_value("the result is not a finite value of the type"))
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Error, check_elliptic_e, check_finite, check_hyperbolic_e, invalid, no_value, value,
    };

    #[test]
    fn checks() {
        assert_eq!(check_finite("m", -1e300_f64), Ok(()));
        assert!(matches!(
            check_finite("m", f32::NAN),
            Err(Error::InvalidInput { name: "m", .. })
        ));
        assert!(check_finite("m", f64::NEG_INFINITY).is_err());
        assert_eq!(check_elliptic_e(0.0_f64), Ok(()));
        assert_eq!(check_elliptic_e(1.0_f64 - f64::EPSILON), Ok(()));
        for bad in [1.0_f64, -1e-300, f64::NAN, f64::INFINITY] {
            assert!(matches!(
                check_elliptic_e(bad),
                Err(Error::InvalidInput { name: "e", .. })
            ));
        }
        assert_eq!(check_hyperbolic_e(1.0_f32 + f32::EPSILON), Ok(()));
        for bad in [1.0_f32, 0.5, f32::NAN, f32::INFINITY] {
            assert!(check_hyperbolic_e(bad).is_err());
        }
        assert_eq!(value(0.5_f64), Ok(0.5));
        assert!(matches!(value(f64::INFINITY), Err(Error::NoValue { .. })));
        assert!(value(f32::NAN).is_err());
        assert_eq!(
            invalid("a", "b"),
            Error::InvalidInput {
                name: "a",
                reason: "b"
            }
        );
        assert_eq!(no_value("c"), Error::NoValue { reason: "c" });
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        let e = Error::InvalidInput {
            name: "e",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input e: x");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        assert_eq!(
            Error::NoConvergence { reason: "r" }.to_string(),
            "no convergence: r"
        );
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
