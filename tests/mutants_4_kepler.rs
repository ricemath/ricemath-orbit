//! Tests that pin `src/kepler.rs` at its boundaries. Reference values are exact mathematics:
//! equal angles take no time, the circle keeps the angle, and a root satisfies its equation.

use core::f64::consts::{PI, TAU};
use ricemath_orbit::kepler::{time_of_flight, true_at_time, true_from_mean};
use ricemath_orbit::{Error, hyperbolic_from_mean};

const E_REASON: Error = Error::InvalidInput {
    name: "e",
    reason: "must be finite and at least 0",
};

#[test]
fn true_from_mean_rejects_negative_and_infinite_e_with_its_own_message() {
    assert_eq!(true_from_mean(1.0_f64, -1.0), Err(E_REASON));
    assert_eq!(true_from_mean(1.0_f64, f64::INFINITY), Err(E_REASON));
    assert_eq!(true_from_mean(1.0_f64, f64::NAN), Err(E_REASON));
}

#[test]
fn conic_functions_reject_negative_and_infinite_e_with_their_own_message() {
    for e in [-1.0_f64, f64::INFINITY, f64::NAN] {
        assert_eq!(time_of_flight(1.0_f64, e, 0.0, 1.0, 1.0), Err(E_REASON));
        assert_eq!(true_at_time(1.0_f64, e, 0.0, 1.0, 1.0), Err(E_REASON));
    }
}

#[test]
fn time_of_flight_between_equal_angles_is_zero_on_an_ellipse() {
    for e in [0.0_f64, 0.3, 0.9] {
        for nu in [0.0_f64, 0.7, -2.0] {
            let t = time_of_flight(1.5_f64, e, nu, nu, 1.0).unwrap();
            assert_eq!(t.to_bits(), 0.0_f64.to_bits(), "e {e} nu {nu}");
        }
    }
}

#[test]
fn true_at_time_wraps_a_circle_after_many_turns() {
    // p = 1, mu = 1, e = 0: the mean motion is 1, so `dt` is the angle travelled.
    let nu = true_at_time(1.0_f64, 0.0, 0.0, 5.0 * TAU + 1.0, 1.0).unwrap();
    assert!((nu - 1.0).abs() <= 1e-13, "nu {nu}");
    let nu = true_at_time(1.0_f64, 0.0, 0.0, -3.0 * TAU - 1.0, 1.0).unwrap();
    assert!((nu + 1.0).abs() <= 1e-13, "nu {nu}");
}

#[test]
fn true_at_time_gives_plus_pi_not_minus_pi() {
    let nu = true_at_time(1.0_f64, 0.0, PI, 0.0, 1.0).unwrap();
    assert_eq!(nu.to_bits(), PI.to_bits());
}

#[test]
fn hyperbolic_root_satisfies_its_equation_near_e_one() {
    for (e, m) in [(1.01_f64, 1.0_f64), (1.1, 20.0), (1.5, 10.0), (3.0, 1e-3)] {
        let h = hyperbolic_from_mean(m, e).unwrap();
        let residual = e * h.sinh() - h - m;
        assert!(
            residual.abs() <= 64.0 * f64::EPSILON * (e * h.sinh()).max(m),
            "e {e} m {m}"
        );
    }
}
