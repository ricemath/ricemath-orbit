//! Tests of the anomaly conversions (seed): the replay of every fixture row with the routes O
//! and X, and properties of the relations (route P).

mod common;

use ricemath_orbit::anomaly::{
    eccentric_from_true, hyperbolic_from_true, mean_from_eccentric, mean_from_hyperbolic,
    true_from_eccentric, true_from_hyperbolic,
};
use ricemath_orbit::{Error, Float};

/// `(rows, error rows)` of each function, in the order of the replay below.
const COUNTS_F64: [(usize, usize); 6] =
    [(217, 7), (217, 7), (217, 7), (167, 7), (99, 19), (166, 18)];
const COUNTS_F32: [(usize, usize); 6] = [
    (217, 49),
    (217, 49),
    (217, 49),
    (167, 39),
    (99, 35),
    (167, 63),
];

#[test]
fn replay_f64() {
    let counts = [
        common::replay::<f64, _>("true_from_eccentric", |_, _, a| {
            true_from_eccentric(a[0], a[1])
        }),
        common::replay::<f64, _>("eccentric_from_true", |_, _, a| {
            eccentric_from_true(a[0], a[1])
        }),
        common::replay::<f64, _>("mean_from_eccentric", |_, _, a| {
            mean_from_eccentric(a[0], a[1])
        }),
        common::replay::<f64, _>("true_from_hyperbolic", |_, _, a| {
            true_from_hyperbolic(a[0], a[1])
        }),
        common::replay::<f64, _>("hyperbolic_from_true", |_, _, a| {
            hyperbolic_from_true(a[0], a[1])
        }),
        common::replay::<f64, _>("mean_from_hyperbolic", |_, _, a| {
            mean_from_hyperbolic(a[0], a[1])
        }),
    ]
    .map(|r| r.map(|r| (r.rows, r.error_rows)).unwrap());
    assert_eq!(counts, COUNTS_F64);
}

#[test]
fn replay_f32() {
    let counts = [
        common::replay::<f32, _>("true_from_eccentric", |_, _, a| {
            true_from_eccentric(a[0], a[1])
        }),
        common::replay::<f32, _>("eccentric_from_true", |_, _, a| {
            eccentric_from_true(a[0], a[1])
        }),
        common::replay::<f32, _>("mean_from_eccentric", |_, _, a| {
            mean_from_eccentric(a[0], a[1])
        }),
        common::replay::<f32, _>("true_from_hyperbolic", |_, _, a| {
            true_from_hyperbolic(a[0], a[1])
        }),
        common::replay::<f32, _>("hyperbolic_from_true", |_, _, a| {
            hyperbolic_from_true(a[0], a[1])
        }),
        common::replay::<f32, _>("mean_from_hyperbolic", |_, _, a| {
            mean_from_hyperbolic(a[0], a[1])
        }),
    ]
    .map(|r| r.map(|r| (r.rows, r.error_rows)).unwrap());
    assert_eq!(counts, COUNTS_F32);
}

/// Route P: the maps between the true and the eccentric anomaly are inverse to each other,
/// keep the number of turns, and are odd.
#[test]
fn elliptic_round_trips() {
    for e in [0.0_f64, 0.3, 0.9, 0.999_999, 1.0 - 1.0 / 1_073_741_824.0] {
        for x in [-40.0_f64, -2.0, -1e-7, 0.0, 0.4, 1.0, 3.0, 9.5, 1e3] {
            let nu = true_from_eccentric(x, e).unwrap();
            assert!((nu - x).abs() < core::f64::consts::PI, "e={e} x={x}");
            let back = eccentric_from_true(nu, e).unwrap();
            let cond = 1.0 / (1.0 - e).sqrt();
            assert!(
                (back - x).abs() <= 64.0 * f64::EPSILON * cond * x.abs().max(1.0),
                "e={e} x={x}: {back}"
            );
            let minus = true_from_eccentric(-x, e).unwrap();
            assert_eq!(minus.to_bits(), (-nu).to_bits(), "odd: e={e} x={x}");
        }
    }
}

/// Route P: the mean anomaly rises with the eccentric anomaly, and `M <= E` for `E` in `[0, pi]`.
#[test]
fn mean_anomaly_rises() {
    for e in [0.1_f64, 0.9, 0.999_999_999] {
        let mut last = -1.0_f64;
        for j in 0..=157 {
            let x = f64::from(j) * 0.02;
            let m = mean_from_eccentric(x, e).unwrap();
            assert!(m >= last && m <= x, "e={e} x={x}");
            last = m;
        }
    }
}

/// Route P: the hyperbolic maps are inverse to each other, stay between the asymptotes, and
/// the mean anomaly rises.
#[test]
fn hyperbolic_relations() {
    for e in [1.000_001_f64, 1.5, 3.0, 50.0] {
        // `acos(-1 / e)` in the stable form (e - 1 is exact for these e).
        let asymptote = 2.0 * (e + 1.0).sqrt().atan2((e - 1.0).sqrt());
        let mut last = -1.0_f64;
        for h in [0.0_f64, 1e-6, 0.3, 1.0, 2.5, 8.0, 30.0] {
            let nu = true_from_hyperbolic(h, e).unwrap();
            assert!(nu.abs() < asymptote + 4.0 * f64::EPSILON, "e={e} h={h}");
            if h < 8.0 {
                let back = hyperbolic_from_true(nu, e).unwrap();
                assert!(
                    (back - h).abs() <= 1e-9 * h.max(1e-6),
                    "e={e} h={h}: {back}"
                );
            }
            let m = mean_from_hyperbolic(h, e).unwrap();
            assert!(m >= last, "e={e} h={h}");
            last = m;
        }
    }
    assert!(matches!(
        hyperbolic_from_true(3.0_f64, 1.5),
        Err(Error::NoValue { .. })
    ));
}

/// Route P: the f32 functions agree with the f64 functions at f32 inputs.
#[test]
fn f32_agrees_with_f64() {
    for e in [0.0_f32, 0.25, 0.75] {
        for x in [0.0_f32, 0.01, 0.5, 2.0, 6.0] {
            let pairs = [
                (
                    true_from_eccentric(x, e).unwrap(),
                    true_from_eccentric(f64::from(x), f64::from(e)).unwrap(),
                ),
                (
                    mean_from_eccentric(x, e).unwrap(),
                    mean_from_eccentric(f64::from(x), f64::from(e)).unwrap(),
                ),
                (
                    true_from_hyperbolic(x, e + 1.5).unwrap(),
                    true_from_hyperbolic(f64::from(x), f64::from(e + 1.5)).unwrap(),
                ),
            ];
            for (a, b) in pairs {
                let err = (f64::from(a) - b).abs();
                assert!(
                    err <= 16.0 * f64::from(f32::EPSILON) * b.abs().max(1.0),
                    "{x} {e}"
                );
            }
        }
    }
    assert!(Float::is_finite(
        mean_from_hyperbolic(80.0_f32, 1.5).unwrap()
    ));
}
