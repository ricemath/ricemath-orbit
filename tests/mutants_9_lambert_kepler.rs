//! Boundary and rounding tests of the Kepler and Lambert solvers (mutation row 9).
//!
//! No reference value is typed. An `f32` result is compared with the `f64` result of the same
//! exact inputs, rounded to `f32`; the inputs are ones where the two agree to the last bit.

use ricemath_orbit::kepler::time_of_flight;
use ricemath_orbit::lambert::{lambert, lambert_parabolic_time};
use ricemath_orbit::{Direction, eccentric_from_mean, hyperbolic_from_mean};

/// The bits of the nearest `f32` of a decimal print of `x` (no `as` cast).
fn rounded(x: f64) -> u32 {
    x.to_string().parse::<f32>().unwrap().to_bits()
}

fn check_lambert(x: f32, y: f32, tof: f32, direction: Direction) {
    let (r1, r2) = ([1.0_f32, 0.0, 0.0], [x, y, 0.0]);
    let got = lambert(r1, r2, tof, 1.0, direction).unwrap();
    let (w1, w2) = (r1.map(f64::from), r2.map(f64::from));
    let want = lambert(w1, w2, f64::from(tof), 1.0, direction).unwrap();
    assert_eq!(
        got.v1.map(f32::to_bits),
        want.v1.map(rounded),
        "{x} {y} {tof}"
    );
    assert_eq!(
        got.v2.map(f32::to_bits),
        want.v2.map(rounded),
        "{x} {y} {tof}"
    );
}

#[test]
fn lambert_single_precision_velocities_are_correctly_rounded() {
    for (x, y, tof) in [
        (1.875, -0.25, 2.9375),
        (1.25, -1.125, 2.1875),
        (1.875, -0.125, 7.125),
        (0.25, -0.625, 7.4375),
        (0.5, 0.25, 7.656_25),
    ] {
        check_lambert(x, y, tof, Direction::Prograde);
    }
    // A transfer angle of about 2 pi / 3, where half the angle has a cosine of one half.
    check_lambert(
        -2.0,
        f32::from_bits(1_079_882_714),
        1.5,
        Direction::Prograde,
    );
    check_lambert(
        -1.0,
        f32::from_bits(1_071_494_104),
        0.25,
        Direction::Prograde,
    );
}

#[test]
fn hyperbolic_single_precision_root_is_correctly_rounded() {
    for (m, e) in [(0.246_093_75_f32, 1.000_976_6_f32), (0.441_406_25, 1.125)] {
        let want = hyperbolic_from_mean(f64::from(m), f64::from(e)).unwrap();
        let got = hyperbolic_from_mean(m, e).unwrap();
        assert_eq!(got.to_bits(), rounded(want), "{m} {e}");
    }
}

#[test]
fn time_at_the_near_parabolic_limit_uses_the_series() {
    // `1 - e` is exactly 1/64: the series keeps single precision, the general formula does not.
    let e = 0.984_375_f32;
    for nu in [0.406_25_f32, 1.031_25, 0.843_75, 0.0625] {
        let want = time_of_flight(1.0, f64::from(e), 0.0, f64::from(nu), 1.0).unwrap();
        let got = time_of_flight(1.0, e, 0.0, nu, 1.0).unwrap();
        assert_eq!(got.to_bits(), rounded(want), "{nu}");
    }
}

#[test]
fn elliptic_root_of_a_tiny_mean_anomaly_converges() {
    // With `e` of one epsilon the root is `M` to a few units in the last place.
    for m in [6.0e-68_f64, 1.0e-67, 1.7e-67] {
        let root = eccentric_from_mean(m, f64::EPSILON).unwrap();
        assert!((root - m).abs() <= 4.0 * f64::EPSILON * m, "{m} {root}");
    }
    for m in [1.0e-38_f32, 1.7e-38, 3.1e-38] {
        let root = eccentric_from_mean(m, f32::EPSILON).unwrap();
        assert!((root - m).abs() <= 4.0 * f32::EPSILON * m, "{m} {root}");
    }
}

#[test]
fn hyperbolic_root_of_a_huge_orbit_converges() {
    let e = 1.0e30_f64;
    for m in [3.1e36_f64, 6.0e36, 3.1e37] {
        let h = hyperbolic_from_mean(m, e).unwrap();
        let back = e * h.sinh() - h;
        assert!((back - m).abs() <= 64.0 * f64::EPSILON * m, "{m} {h}");
    }
}

#[test]
fn very_long_transfers_converge() {
    let r1 = [1.0_f64, 0.0, 0.0];
    for angle in [1.0e-4_f64, core::f64::consts::FRAC_PI_2, 3.0] {
        for radius in [0.5_f64, 2.0] {
            for tof in [1.0e12, 1.0e30] {
                let r2 = [radius * angle.cos(), radius * angle.sin(), 0.0];
                let got = lambert(r1, r2, tof, 1.0, Direction::Retrograde);
                assert!(got.is_ok(), "{angle} {radius} {tof}: {got:?}");
            }
        }
    }
}

#[test]
fn a_zero_dot_product_gives_the_bits_of_a_vanishing_positive_one() {
    // A dot product of 1e-300 cannot change any rounded value, so the results must be equal.
    let r1 = [1.0_f64, 0.0, 0.0];
    for k in 1..200_u32 {
        let y = f64::from(k) / 16.0;
        let (square, nearly) = ([0.0, y, 0.0], [1.0e-300, y, 0.0]);
        for direction in [Direction::Prograde, Direction::Retrograde] {
            let bound = |r2| lambert_parabolic_time(r1, r2, 1.0, direction).unwrap();
            assert_eq!(bound(square).to_bits(), bound(nearly).to_bits(), "{y}");
            for tof in [0.7, 2.0, 5.0] {
                let solve = |r2| lambert(r1, r2, tof, 1.0, direction).unwrap();
                let (a, b) = (solve(square), solve(nearly));
                // The x parts that are exactly zero or 1e-300 are below the rounding of the rest.
                assert_eq!(a.v1.map(f64::to_bits), b.v1.map(f64::to_bits), "{y} {tof}");
                assert_eq!(a.v2.map(f64::to_bits), b.v2.map(f64::to_bits), "{y} {tof}");
            }
        }
    }
}
