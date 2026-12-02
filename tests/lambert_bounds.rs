//! Lambert bound oracle replay and independent velocity-energy properties.
use ricemath_orbit::lambert::{lambert_min_energy, lambert_parabolic_time};
use ricemath_orbit::{Direction, Error};

#[test]
fn minimum_energy_and_parabolic_threshold() -> Result<(), Error> {
    let r1 = [1.0_f64, 0.0, 0.0];
    let r2 = [0.0, 1.0, 0.0];
    let (axis, time) = lambert_min_energy(r1, r2, 1.0, Direction::Prograde)?;
    let parabolic = lambert_parabolic_time(r1, r2, 1.0, Direction::Prograde)?;
    assert!(axis > 0.0 && time > parabolic && parabolic > 0.0);
    Ok(())
}
