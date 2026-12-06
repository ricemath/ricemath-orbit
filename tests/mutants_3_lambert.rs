//! Exact circular-orbit checks for Lambert mutation regressions.

use ricemath_orbit::lambert::{lambert, lambert_multi};
use ricemath_orbit::{Direction, Float};

fn circular<T: Float>() {
    for degrees in [30, 90, 120, 150] {
        let angle = T::from(degrees) * T::PI / T::from(180);
        let (sin, cos) = (angle.sin(), angle.cos());
        for direction in [Direction::Prograde, Direction::Retrograde] {
            let (arc, sense) = if direction == Direction::Prograde {
                (angle, T::ONE)
            } else {
                (T::TAU - angle, -T::ONE)
            };
            for revs in [0_u16, 1, 2, 3, 10] {
                let time = arc + T::from(revs) * T::TAU;
                let expected = [T::ZERO, sense, T::ZERO, -sense * sin, sense * cos, T::ZERO];
                let mut best = f64::INFINITY;
                for right in [false, true] {
                    let got = lambert_multi(
                        [T::ONE, T::ZERO, T::ZERO],
                        [cos, sin, T::ZERO],
                        time,
                        T::ONE,
                        direction,
                        u32::from(revs),
                        right,
                    )
                    .unwrap();
                    let [x, y, z] = got.v1;
                    let [vx, vy, vz] = got.v2;
                    let error = [x, y, z, vx, vy, vz]
                        .into_iter()
                        .zip(expected)
                        .map(|(actual, exact)| (actual - exact).abs().to_f64())
                        .fold(0.0_f64, f64::max);
                    best = best.min(error);
                }
                assert!(
                    best <= 256.0 * f64::from(revs + 1).powi(2) * T::EPSILON.to_f64(),
                    "angle {degrees}, revs {revs}: {best:e}"
                );
            }
        }
    }
}

#[test]
fn circular_orbits_f64() {
    circular::<f64>();
}

#[test]
fn circular_orbits_f32() {
    circular::<f32>();
}

#[test]
fn quarter_circle_in_vertical_plane() {
    let result = lambert(
        [1.0_f64, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        core::f64::consts::FRAC_PI_2,
        1.0,
        Direction::Prograde,
    )
    .unwrap();
    for (got, expected) in result.v1.into_iter().zip([0.0, 0.0, 1.0]) {
        assert!((got - expected).abs() <= 8.0 * f64::EPSILON);
    }
    for (got, expected) in result.v2.into_iter().zip([-1.0, 0.0, 0.0]) {
        assert!((got - expected).abs() <= 8.0 * f64::EPSILON);
    }
}
