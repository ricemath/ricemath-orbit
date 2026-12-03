//! Tests that pin the behaviour of `src/lambert.rs` at boundaries and on every branch.
//! Reference values are exact mathematics: a propagated transfer must reach its target,
//! a circular quarter orbit has unit speed, and the bounds obey Euler's and Lambert's laws.

use ricemath_orbit::lambert::{lambert, lambert_min_energy, lambert_multi, lambert_parabolic_time};
use ricemath_orbit::propagate::propagate;
use ricemath_orbit::vector::{dot, norm, sub};
use ricemath_orbit::{Direction, Error, State};

const DIRECTIONS: [Direction; 2] = [Direction::Prograde, Direction::Retrograde];

/// Position pairs: acute, exactly right angle, obtuse, near opposite, below and above the plane.
const PAIRS: [([f64; 3], [f64; 3]); 7] = [
    ([1.0, 0.0, 0.0], [0.6, 0.5, 0.1]),
    ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
    ([1.0, 0.0, 0.0], [-0.4, 0.8, 0.2]),
    ([1.0, 0.0, 0.0], [-1.5, 0.05, 0.0]),
    ([1.0, 0.0, 0.0], [-1.5, -0.05, 0.0]),
    ([1.0, 0.0, 0.0], [-2.0, 0.3, -0.2]),
    ([1.3, 0.2, 0.0], [0.1, -0.9, 0.3]),
];

fn assert_reaches(
    r1: [f64; 3],
    r2: [f64; 3],
    tof: f64,
    got: &ricemath_orbit::Lambert<f64>,
    tolerance: f64,
) {
    let tolerance = tolerance * (1.0 + norm(got.v1) + norm(got.v2)) * (1.0 + tof);
    let end = propagate(State { r: r1, v: got.v1 }, tof, 1.0).unwrap();
    assert!(norm(sub(end.r, r2)) <= tolerance, "position {:?}", end.r);
    assert!(
        norm(sub(end.v, got.v2)) <= tolerance,
        "velocity {:?}",
        end.v
    );
}

#[test]
fn quarter_circle_has_unit_speed_in_both_directions() {
    let tof = core::f64::consts::FRAC_PI_2;
    let p = lambert(
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        tof,
        1.0,
        Direction::Prograde,
    )
    .unwrap();
    for (got, want) in p.v1.iter().zip([0.0, 1.0, 0.0]) {
        assert!((got - want).abs() <= 128.0 * f64::EPSILON);
    }
    for (got, want) in p.v2.iter().zip([-1.0, 0.0, 0.0]) {
        assert!((got - want).abs() <= 128.0 * f64::EPSILON);
    }
    let r = lambert(
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        tof * 3.0,
        1.0,
        Direction::Retrograde,
    );
    let r = r.unwrap();
    assert!((norm(r.v1) - 1.0).abs() <= 1e-12);
    assert!(r.v1[1] < 0.0, "retrograde goes the long way round");
}

#[test]
fn single_revolution_free_transfers_reach_their_target() {
    for direction in DIRECTIONS {
        for (r1, r2) in PAIRS {
            for tof in [0.02, 0.3, 1.0, 2.5, 5.0, 9.0, 40.0] {
                if let Ok(got) = lambert(r1, r2, tof, 1.0, direction) {
                    assert_reaches(r1, r2, tof, &got, 1e-6);
                }
            }
        }
    }
}

#[test]
fn every_pair_has_a_solution_at_a_mid_range_time() {
    for direction in DIRECTIONS {
        for (r1, r2) in PAIRS {
            let got = lambert(r1, r2, 3.0, 1.0, direction).unwrap();
            assert_reaches(r1, r2, 3.0, &got, 1e-8);
        }
    }
}

#[test]
fn hyperbolic_short_and_huge_times_resolve() {
    for direction in DIRECTIONS {
        for (r1, r2) in PAIRS {
            for tof in [1e-3, 1e-2, 1e3] {
                let got = lambert(r1, r2, tof, 1.0, direction).unwrap();
                let scale = norm(got.v1).max(1.0);
                assert_reaches(r1, r2, tof, &got, 1e-7 * scale * scale.max(tof));
            }
        }
    }
}

#[test]
fn units_scale_through_mu() {
    let (r1, r2) = ([1.0_f64, 0.0, 0.0], [-0.4_f64, 0.8, 0.2]);
    let a = lambert(r1, r2, 2.0, 1.0, Direction::Prograde).unwrap();
    let b = lambert(r1, r2, 1.0, 4.0, Direction::Prograde).unwrap();
    for k in 0..3 {
        assert!((b.v1[k] - 2.0 * a.v1[k]).abs() <= 1e-10);
        assert!((b.v2[k] - 2.0 * a.v2[k]).abs() <= 1e-10);
    }
}

#[test]
fn multi_revolution_roots_reach_their_target_on_both_branches() {
    for direction in DIRECTIONS {
        for (r1, r2) in PAIRS {
            for revs in [1_u32, 2, 3] {
                for right in [false, true] {
                    for tof in [30.0, 60.0, 120.0] {
                        if let Ok(got) = lambert_multi(r1, r2, tof, 1.0, direction, revs, right) {
                            assert_reaches(r1, r2, tof, &got, 1e-6);
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn multi_revolution_branches_differ_and_are_found() {
    let (r1, r2) = ([1.0, 0.0, 0.0], [-0.4, 0.8, 0.2]);
    let left = lambert_multi(r1, r2, 40.0, 1.0, Direction::Prograde, 1, false).unwrap();
    let right = lambert_multi(r1, r2, 40.0, 1.0, Direction::Prograde, 1, true).unwrap();
    assert_ne!(left.v1.map(f64::to_bits), right.v1.map(f64::to_bits));
    assert_reaches(r1, r2, 40.0, &left, 1e-6);
    assert_reaches(r1, r2, 40.0, &right, 1e-6);
}

#[test]
fn multi_revolution_time_below_the_minimum_is_no_value() {
    for right in [false, true] {
        let got = lambert_multi(
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            0.5,
            1.0,
            Direction::Prograde,
            2,
            right,
        );
        assert!(matches!(got, Err(Error::NoValue { .. })));
    }
}

#[test]
fn bounds_satisfy_lambert_and_euler_laws() {
    for direction in DIRECTIONS {
        for (r1, r2) in PAIRS {
            let (axis, time) = lambert_min_energy(r1, r2, 1.0, direction).unwrap();
            let parabolic = lambert_parabolic_time(r1, r2, 1.0, direction).unwrap();
            assert!(axis > 0.0 && parabolic > 0.0 && time > parabolic);
            // The minimum-energy transfer has semi-major axis a_m = s / 2.
            let chord = norm(sub(r2, r1));
            let s = 0.5 * (norm(r1) + norm(r2) + chord);
            assert!((axis - 0.5 * s).abs() <= 1e-14 * s);
            // The minimum-energy transfer, solved by `lambert`, has that axis.
            let got = lambert(r1, r2, time, 1.0, direction).unwrap();
            let inverse = 2.0 / norm(r1) - dot(got.v1, got.v1);
            assert!((1.0 / inverse - axis).abs() <= 1e-6 * axis, "axis {axis}");
            // Euler: parabolic time is (sqrt 2 / 3)(s^1.5 -/+ (s-c)^1.5), by angle side.
            let short = (norm(r1) * norm(r2) - dot(r1, r2)).is_finite()
                && ((r1[0] * r2[1] - r1[1] * r2[0] >= 0.0) == (direction == Direction::Prograde));
            let root = (s - chord).sqrt();
            let euler = 2.0_f64.sqrt() / 3.0
                * if short {
                    s * s.sqrt() - root * root * root
                } else {
                    s * s.sqrt() + root * root * root
                };
            assert!(
                (parabolic - euler).abs() <= 1e-12 * euler,
                "parabolic {parabolic}"
            );
        }
    }
}

#[test]
fn invalid_inputs_are_rejected_in_order() {
    let z = [0.0; 3];
    let r = [1.0, 0.0, 0.0];
    assert!(matches!(
        lambert(z, [f64::NAN; 3], 1.0, 1.0, Direction::Prograde),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        lambert(r, r, 1.0, 1.0, Direction::Prograde),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        lambert(r, [0.0, 1.0, 0.0], 0.0, 1.0, Direction::Prograde),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        lambert_min_energy(r, [-1.0, 0.0, 0.0], 1.0, Direction::Prograde),
        Err(Error::NoValue { .. })
    ));
}
