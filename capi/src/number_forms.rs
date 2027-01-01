//! Checked conversions for the generated integer and ratio C forms.
use super::{
    Error, RmOrbitBiElliptic, RmOrbitErrorDetail, RmOrbitHohmann, RmOrbitJ2Rates, RmOrbitLagrange,
    RmOrbitMatrix6, output,
};
use ricemath_orbit::{ExactNumber, Fraction};

/// A signed exact ratio. A zero denominator is invalid.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmRatio {
    /// Numerator.
    pub num: i64,
    /// Denominator (nonzero; either sign is accepted).
    pub den: i64,
}

fn invalid_number(name: &'static str) -> Error {
    Error::InvalidInput {
        name,
        reason: "invalid ratio or integer not representable in double",
    }
}

fn real_integer(value: i64, name: &'static str) -> Result<f64, Error> {
    value.to_f64().ok_or(invalid_number(name))
}

fn real_ratio(value: RmRatio, name: &'static str) -> Result<f64, Error> {
    let fraction =
        Fraction::new(i128::from(value.num), i128::from(value.den)).ok_or(invalid_number(name))?;
    if fraction.denom() == 1 {
        let magnitude = fraction.numer().unsigned_abs();
        if 128 - magnitude.leading_zeros() > 53 + magnitude.trailing_zeros() {
            return Err(invalid_number(name));
        }
    }
    fraction.to_float().ok_or(invalid_number(name))
}

fn narrow(value: Fraction) -> Result<RmRatio, Error> {
    let overflow = || Error::NoValue {
        reason: "the exact ratio does not fit in int64_t",
    };
    Ok(RmRatio {
        num: i64::try_from(value.numer()).map_err(|_| overflow())?,
        den: i64::try_from(value.denom()).map_err(|_| overflow())?,
    })
}

include!("number_forms_generated.rs");
