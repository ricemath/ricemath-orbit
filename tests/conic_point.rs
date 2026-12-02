//! Conic-point oracle replay, domain checks, and Cartesian state properties.

use ricemath_orbit::classical::{flight_path_angle, radius_at_true, speed_at_true, true_at_radius};
use ricemath_orbit::{Classical, Error, Float, classical_to_state};

#[test]
fn circular_point() -> Result<(), Error> {
    assert_eq!(flight_path_angle(0.0_f64, 0.7)?.to_bits(), 0.0_f64.to_bits());
    assert_eq!(radius_at_true(2.0_f64, 0.0, 0.7)?.to_bits(), 2.0_f64.to_bits());
    assert_eq!(speed_at_true(2.0_f64, 0.0, 0.7, 8.0)?.to_bits(), 2.0_f64.to_bits());
    assert!(matches!(true_at_radius(2.0_f64, 0.0, 2.0), Err(Error::NoValue { .. })));
    Ok(())
}
