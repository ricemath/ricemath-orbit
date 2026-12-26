//! The shared `ricemath-core` measured types go into the `_u` functions with no conversion.

use num_core::measured::Measured;
use ricemath_orbit::kepler::eccentric_from_mean_u;
use ricemath_orbit::uncertain::UncertainError;

#[test]
fn shared_measured_goes_into_a_u_function() {
    let m: Measured<f64> = Measured::new(1.0, 0.01).unwrap();
    let e: Measured<f64> = Measured::exact(0.1);
    let out = eccentric_from_mean_u(m, e).unwrap();
    assert!(out.value.is_finite() && out.std_dev > 0.0);
}

#[test]
fn from_fraction_gives_an_exact_input() {
    let f = num_core::Fraction::new(1, 2).unwrap();
    let m = Measured::<f64>::from_fraction(f).unwrap();
    assert_eq!(m.value().to_bits(), 0.5_f64.to_bits());
    assert_eq!(m.std_dev().to_bits(), 0);
}

#[test]
fn shared_error_text_is_unchanged() {
    fn make() -> Result<(), UncertainError> {
        Measured::new(1.0_f64, -1.0)?;
        Ok(())
    }
    let e = make().unwrap_err();
    assert_eq!(e.to_string(), "std_dev is negative, infinite or NaN");
    assert_eq!(e, UncertainError::BadStdDev { input: "" });
}
