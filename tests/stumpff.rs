//! Tests of the Stumpff functions (seed): the replay of every fixture row with the routes O and
//! X, and properties of the functions (route P).

mod common;

use ricemath_orbit::Error;
use ricemath_orbit::stumpff::{stumpff_c2, stumpff_c3};

/// `(rows, error rows)` of `c2` and `c3`.
const COUNTS_F64: [(usize, usize); 2] = [(40, 6), (40, 5)];
const COUNTS_F32: [(usize, usize); 2] = [(41, 12), (41, 10)];

#[test]
fn replay_f64() {
    let c2 = common::replay::<f64, _>("stumpff_c2", |_, _, a| stumpff_c2(a[0])).unwrap();
    let c3 = common::replay::<f64, _>("stumpff_c3", |_, _, a| stumpff_c3(a[0])).unwrap();
    assert_eq!(
        [(c2.rows, c2.error_rows), (c3.rows, c3.error_rows)],
        COUNTS_F64
    );
}

#[test]
fn replay_f32() {
    let c2 = common::replay::<f32, _>("stumpff_c2", |_, _, a| stumpff_c2(a[0])).unwrap();
    let c3 = common::replay::<f32, _>("stumpff_c3", |_, _, a| stumpff_c3(a[0])).unwrap();
    assert_eq!(
        [(c2.rows, c2.error_rows), (c3.rows, c3.error_rows)],
        COUNTS_F32
    );
}

/// Route P: `2 c2(4 psi) = (1 - psi c3(psi))^2` (both sides are `(sin s / s)^2` with
/// `s = sqrt(psi)`, or the `sinh` form for `psi < 0`).
#[test]
fn double_angle_identity() {
    for psi in [-30.0_f64, -2.0, -1.0, -0.2, 1e-9, 0.2, 1.0, 2.0, 7.0, 9.8] {
        let left = 2.0 * stumpff_c2(4.0 * psi).unwrap();
        let c1 = 1.0 - psi * stumpff_c3(psi).unwrap();
        let right = c1 * c1;
        assert!(
            (left - right).abs() <= 64.0 * f64::EPSILON * right.max(1.0),
            "psi={psi}: {left} {right}"
        );
    }
}

/// Route P: both functions fall as `psi` rises up to `4 pi^2`, and are positive there.
#[test]
fn falling_and_positive() {
    let mut last = (f64::INFINITY, f64::INFINITY);
    for j in -500..=390 {
        let psi = f64::from(j) * 0.1;
        let (c2, c3) = (stumpff_c2(psi).unwrap(), stumpff_c3(psi).unwrap());
        assert!(c2 > 0.0 && c3 > 0.0, "psi={psi}");
        assert!(c2 <= last.0 && c3 <= last.1, "psi={psi}");
        last = (c2, c3);
    }
}

/// Route P: the branches join at `|psi| = 1`, and the f32 functions agree with f64.
#[test]
fn branches_join_and_f32_agrees() {
    for psi in [1.0_f64, -1.0] {
        let below = psi * (1.0 - f64::EPSILON);
        let above = psi * (1.0 + 2.0 * f64::EPSILON);
        for f in [stumpff_c2::<f64>, stumpff_c3::<f64>] {
            let (a, b) = (f(below).unwrap(), f(above).unwrap());
            assert!((a - b).abs() <= 8.0 * f64::EPSILON * a, "psi={psi}");
        }
    }
    for psi in [-50.0_f32, -1.0, 0.0, 0.5, 3.0, 30.0] {
        let a = stumpff_c3(psi).unwrap();
        let b = stumpff_c3(f64::from(psi)).unwrap();
        assert!((f64::from(a) - b).abs() <= 16.0 * f64::from(f32::EPSILON) * b);
    }
    assert!(matches!(stumpff_c2(-1e6_f64), Err(Error::NoValue { .. })));
}
