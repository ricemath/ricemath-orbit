//! Multi-revolution Lambert fixture replay and propagation properties.

use ricemath_orbit::lambert::{lambert, lambert_multi};
use ricemath_orbit::{Direction, Error, Float, State};
use ricemath_orbit::propagate::propagate;
use ricemath_orbit::vector::{norm, sub};

#[test]
fn zero_revolutions_preserve_bits() {
    for direction in [Direction::Prograde, Direction::Retrograde] {
        for right in [false, true] {
            for tof in [0.01, 2.0, 20.0] {
                let r1 = [1.0_f64, 0.0, 0.0];
                let r2 = [-0.4, 0.8, 0.2];
                let expected = lambert(r1, r2, tof, 1.0, direction).unwrap();
                let got = lambert_multi(r1, r2, tof, 1.0, direction, 0, right).unwrap();
                assert_eq!(got.v1.map(f64::to_bits), expected.v1.map(f64::to_bits));
                assert_eq!(got.v2.map(f64::to_bits), expected.v2.map(f64::to_bits));
            }
        }
    }
}
