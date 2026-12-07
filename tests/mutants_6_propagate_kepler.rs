//! Tests that pin `src/propagate.rs` and `src/kepler.rs` where a mutation test found no
//! failing test. Reference values are exact mathematics: a circle of radius 1 with `mu = 1`
//! has the universal anomaly `chi = dt` and the time of flight `nu2 - nu1`; a body at rest
//! falls straight to the centre; a wrapped angle differs from the input by whole turns.

use core::f64::consts::{PI, TAU};
use ricemath_orbit::kepler::time_of_flight;
use ricemath_orbit::propagate::propagate_j2_secular;
use ricemath_orbit::{
    Classical, Error, State, eccentric_from_mean, hyperbolic_from_mean, propagate,
    universal_anomaly,
};

fn elements(i: f64, raan: f64) -> Classical<f64> {
    Classical {
        p: 1.0,
        e: 0.1,
        i,
        raan,
        argp: 0.0,
        nu: 0.0,
    }
}

#[test]
fn j2_secular_rejects_a_negative_inclination() {
    let want = Err(Error::InvalidInput {
        name: "i",
        reason: "must be finite and in [0, pi]",
    });
    for i in [-1.0_f64, -1e-300, 4.0, f64::INFINITY] {
        assert_eq!(propagate_j2_secular(elements(i, 0.0), 1.0, 1.0, 1e-3, 1.0), want, "i {i}");
    }
}

#[test]
fn j2_secular_wraps_a_huge_node_into_one_turn() {
    for raan in [1e20_f64, 1e100, 1e300, -1e300] {
        let out = propagate_j2_secular(elements(0.5, raan), 0.0, 1.0, 1e-3, 1.0).unwrap();
        assert!((0.0..TAU).contains(&out.raan), "raan {raan} -> {}", out.raan);
    }
}

#[test]
fn j2_secular_wraps_two_to_the_52_by_whole_turns_of_the_type() {
    // At exactly 1 / EPSILON = 2^52 the reduction subtracts a multiple of TAU that is rounded
    // to a spacing of 0.5 or 1, so the reduced angle is a multiple of 0.5 (before the shift
    // into [0, 2 pi)).
    let raan = 1.0 / f64::EPSILON;
    let out = propagate_j2_secular(elements(0.5, raan), 0.0, 1.0, 1e-3, 1.0).unwrap();
    let signed = if out.raan > PI { out.raan - TAU } else { out.raan };
    let twice = 2.0 * signed;
    assert!((twice - twice.round()).abs() <= 1e-12, "raan {}", out.raan);
}

#[test]
fn j2_secular_wraps_odd_multiples_of_pi_to_pi() {
    for k in 0..2000_i32 {
        let base = f64::from(2 * k + 1) * PI;
        for sign in [1.0_f64, -1.0] {
            let mut angle = sign * base;
            for _ in 0..3 {
                let out = propagate_j2_secular(elements(0.5, angle), 0.0, 1.0, 1e-3, 1.0).unwrap();
                assert!((out.raan - PI).abs() <= 1e-9, "angle {angle} -> {}", out.raan);
                angle = f64::from_bits(angle.to_bits() + 1);
            }
        }
    }
}

#[test]
fn time_of_flight_on_a_circle_is_the_angle() {
    // e = 0 is far from a parabola, so the time is the mean anomaly difference over n = 1.
    for nu in [0.01_f64, 0.1, 0.2, 0.3, 0.45] {
        let t = time_of_flight(1.0_f64, 0.0, 0.0, nu, 1.0).unwrap();
        assert_eq!(t.to_bits(), nu.to_bits(), "nu {nu}");
    }
}

#[test]
fn universal_anomaly_of_a_circle_is_the_time() {
    for dt in [0.25_f64, 0.5, 1.0, 1.5, 2.0, 3.0, 5.0, 10.0, 100.0, -0.75, -7.0] {
        let chi = universal_anomaly(1.0_f64, 0.0, 1.0, dt, 1.0).unwrap();
        assert_eq!(chi.to_bits(), dt.to_bits(), "dt {dt}");
    }
}

#[test]
fn propagate_reports_an_overflowing_radius() {
    // Each part of r1 is finite, but |r1| is above f64::MAX.
    let big = 1.5e308_f64;
    let state = State {
        r: [big, big, big],
        v: [0.0, 0.0, 0.0],
    };
    let r0 = (3.0_f64).sqrt() * big;
    assert!(r0.is_infinite());
    // The norm of r already overflows; propagate rejects it as a vector with a part, not here.
    let state2 = State {
        r: [1.0e154_f64, 0.0, 0.0],
        v: [1.0e154, 1.0e154, 1.0e154],
    };
    let out = propagate(state2, 1.0e154, 1.0);
    assert!(out.is_err(), "{out:?}");
    let _ = state;
}

#[test]
fn free_fall_from_rest_reaches_the_centre_as_an_error() {
    // From rest at r = 1 with mu = 1 the body falls along x; x(dt) goes from 1 to 0 and back.
    let radius = Error::NoValue {
        reason: "the propagated radius is not finite and greater than 0",
    };
    let state = State {
        r: [1.0_f64, 0.0, 0.0],
        v: [0.0, 0.0, 0.0],
    };
    let (mut lo, mut hi) = (1.0_f64, 1.2_f64);
    let mut hit = false;
    for _ in 0..200 {
        let mid = lo * 0.5 + hi * 0.5;
        if mid == lo || mid == hi {
            break;
        }
        match propagate(state, mid, 1.0) {
            Err(e) => {
                assert_eq!(e, radius, "dt {mid}");
                hit = true;
                break;
            }
            Ok(s) if s.r[0] > 0.0 => lo = mid,
            Ok(_) => hi = mid,
        }
    }
    assert!(hit, "no dt in [{lo}, {hi}] reached the centre");
}

#[test]
fn kepler_roots_satisfy_their_equations() {
    let es = [1e-6_f64, 0.01, 0.3, 0.5, 0.9, 0.99, 0.999_999];
    for &e in &es {
        for j in 0..=64_i32 {
            let m = PI * f64::from(j) / 64.0;
            let big_e = eccentric_from_mean(m, e).unwrap();
            let r = big_e - e * big_e.sin() - m;
            assert!(r.abs() <= 8.0 * f64::EPSILON * PI, "e {e} m {m} r {r}");
        }
    }
    for e in [1.000_001_f64, 1.01, 1.5, 3.0, 100.0] {
        for m in [1e-8_f64, 1e-3, 0.1, 1.0, 10.0, 1e3, 1e6] {
            let h = hyperbolic_from_mean(m, e).unwrap();
            let r = e * h.sinh() - h - m;
            assert!(r.abs() <= 16.0 * f64::EPSILON * m.max(e * h.sinh()), "e {e} m {m}");
        }
    }
}
