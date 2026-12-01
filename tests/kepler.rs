//! Tests of the Kepler equation solvers: the replay of every fixture row (routes O and X) and
//! the properties of route P.

mod common;

use core::f64::consts::PI;

use ricemath_orbit::Error;
use ricemath_orbit::anomaly::{mean_from_eccentric, mean_from_hyperbolic};
use ricemath_orbit::kepler::{
    eccentric_from_mean, hyperbolic_from_mean, parabolic_mean_from_true, true_from_mean,
    true_from_parabolic_mean,
};

#[test]
fn replay_f64() {
    let counts = [
        common::replay::<f64, _>("eccentric_from_mean", |_, _, a| {
            eccentric_from_mean(a[0], a[1])
        }),
        common::replay::<f64, _>("hyperbolic_from_mean", |_, _, a| {
            hyperbolic_from_mean(a[0], a[1])
        }),
        common::replay::<f64, _>("true_from_parabolic_mean", |_, _, a| {
            true_from_parabolic_mean(a[0])
        }),
        common::replay::<f64, _>("parabolic_mean_from_true", |_, _, a| {
            parabolic_mean_from_true(a[0])
        }),
        common::replay::<f64, _>("true_from_mean", |_, _, a| true_from_mean(a[0], a[1])),
    ]
    .map(|r| r.map(|r| (r.rows, r.error_rows)).unwrap());
    assert_eq!(counts, [(197, 7), (105, 7), (18, 3), (17, 5), (48, 6)]);
}

#[test]
fn replay_f32() {
    let counts = [
        common::replay::<f32, _>("eccentric_from_mean", |_, _, a| {
            eccentric_from_mean(a[0], a[1])
        }),
        common::replay::<f32, _>("hyperbolic_from_mean", |_, _, a| {
            hyperbolic_from_mean(a[0], a[1])
        }),
        common::replay::<f32, _>("true_from_parabolic_mean", |_, _, a| {
            true_from_parabolic_mean(a[0])
        }),
        common::replay::<f32, _>("parabolic_mean_from_true", |_, _, a| {
            parabolic_mean_from_true(a[0])
        }),
        common::replay::<f32, _>("true_from_mean", |_, _, a| true_from_mean(a[0], a[1])),
    ]
    .map(|r| r.map(|r| (r.rows, r.error_rows)).unwrap());
    assert_eq!(counts, [(197, 45), (105, 33), (18, 4), (17, 6), (48, 6)]);
}

#[test]
fn elliptic_round_trips() {
    for e in [0.0, 0.3, 0.9, 1.0 - 1e-9] {
        for x in [1e-8, 0.5, 2.0, 3.1, 9.0, -4.0_f64] {
            let m = mean_from_eccentric(x, e).unwrap();
            let back = eccentric_from_mean(m, e).unwrap();
            assert!(
                (back - x).abs() <= 1e-12 * x.abs().max(1.0) / (1.0 - e).sqrt(),
                "e {e} E {x} got {back}"
            );
        }
    }
}

#[test]
fn hyperbolic_round_trips() {
    for e in [1.0 + 1e-9, 1.5, 20.0] {
        for x in [1e-8, 0.4, 3.0, 50.0, -2.0_f64] {
            let m = mean_from_hyperbolic(x, e).unwrap();
            let back = hyperbolic_from_mean(m, e).unwrap();
            assert!(
                (back - x).abs() <= 1e-12 * x.abs().max(1.0) / (e - 1.0).sqrt(),
                "e {e} H {x} got {back}"
            );
        }
    }
}

#[test]
fn elliptic_odd_and_bounded() {
    for e in [0.1, 0.5, 0.99] {
        for m in [0.2, 1.0, 2.5, 7.0_f64] {
            let p = eccentric_from_mean(m, e).unwrap();
            let n = eccentric_from_mean(-m, e).unwrap();
            assert_eq!(p.to_bits(), (-n).to_bits());
            assert!((p - m).abs() <= e);
        }
    }
}

#[test]
fn parabolic_round_trip() {
    for m in [0.0, 1e-9, 0.7, 30.0, -5.0_f64] {
        let nu = true_from_parabolic_mean(m).unwrap();
        let back = parabolic_mean_from_true(nu).unwrap();
        assert!(
            (back - m).abs() <= 1e-13 * m.abs().max(1.0),
            "M {m} got {back}"
        );
    }
}

#[test]
fn true_from_mean_dispatch() {
    for m in [0.1, 2.0, 3.0_f64] {
        assert_eq!(
            true_from_mean(m, 1.0).unwrap().to_bits(),
            true_from_parabolic_mean(m).unwrap().to_bits()
        );
        assert!((true_from_mean(m, 0.0).unwrap() - m).abs() <= 4.0 * f64::EPSILON * m.abs());
    }
}

#[test]
fn error_cases() {
    assert!(matches!(
        eccentric_from_mean(1.0_f64, 1.0),
        Err(Error::InvalidInput { name: "e", .. })
    ));
    assert!(matches!(
        parabolic_mean_from_true(3.2_f64),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        parabolic_mean_from_true(core::f32::consts::PI),
        Err(Error::NoValue { .. })
    ));
    assert!(parabolic_mean_from_true(PI).unwrap().is_finite());
    assert_eq!(
        parabolic_mean_from_true(-PI).unwrap().to_bits(),
        (-parabolic_mean_from_true(PI).unwrap()).to_bits()
    );
}
