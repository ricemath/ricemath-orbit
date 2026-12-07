//! Boundary inputs of the Lambert branch tests (mutation row 5).
//!
//! A right angle gives `r1 . r2 == 0` exactly (the `product < 0` tests of `transfer` and
//! `bound_geometry`); 120 degrees from `libm` gives a half-angle cosine of exactly 1/2 (the
//! radial/transverse switch). Expected values are the exact circular-orbit velocities.

use ricemath_orbit::Direction;
use ricemath_orbit::lambert::{lambert, lambert_min_energy, lambert_multi};

fn close(got: [f64; 3], want: [f64; 3]) {
    for (g, w) in got.into_iter().zip(want) {
        assert!((g - w).abs() <= 128.0 * f64::EPSILON, "{got:?} vs {want:?}");
    }
}

#[test]
fn circular_transfers_at_branch_boundaries() {
    for degrees in [90.0_f64, 120.0] {
        let angle = degrees.to_radians();
        let (sin, cos) = (libm::sin(angle), libm::cos(angle));
        let r2 = [cos, sin, 0.0];
        for revs in [0_u32, 1] {
            let tof = angle + f64::from(revs) * core::f64::consts::TAU;
            // One of the two branches holds the circular root.
            let error = |right| {
                let got = lambert_multi(
                    [1.0, 0.0, 0.0],
                    r2,
                    tof,
                    1.0,
                    Direction::Prograde,
                    revs,
                    right,
                )
                .unwrap();
                got.v1
                    .into_iter()
                    .chain(got.v2)
                    .zip([0.0, 1.0, 0.0, -sin, cos, 0.0])
                    .map(|(g, w)| (g - w).abs())
                    .fold(0.0_f64, f64::max)
            };
            let best = error(false).min(error(true));
            assert!(
                best <= 512.0 * f64::EPSILON,
                "{degrees} deg, {revs} revs: {best:e}"
            );
        }
        let back = lambert(
            [1.0, 0.0, 0.0],
            r2,
            core::f64::consts::TAU - angle,
            1.0,
            Direction::Retrograde,
        )
        .unwrap();
        close(back.v1, [0.0, -1.0, 0.0]);
        close(back.v2, [sin, -cos, 0.0]);
    }
}

#[test]
fn right_angle_minimum_energy_axis_is_a_quarter_perimeter() {
    // s = (1 + 1 + sqrt 2) / 2 and a_m = s / 2 for unit radii at a right angle.
    let (axis, time) =
        lambert_min_energy([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 1.0, Direction::Prograde).unwrap();
    let want = (2.0 + core::f64::consts::SQRT_2) / 4.0;
    assert!((axis - want).abs() <= 4.0 * f64::EPSILON);
    assert!(time > 0.0 && time.is_finite());
}
