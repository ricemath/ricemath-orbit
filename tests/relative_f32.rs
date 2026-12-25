//! The new functions with `f32`: values agree with `f64` within the accuracy of `f32`.

use ricemath_orbit::low_thrust::{edelbaum_delta_v, oberth_excess_speed};
use ricemath_orbit::relative::{cw_propagate, cw_two_impulse};

#[test]
fn f32_results_follow_f64_results() {
    let (r32, _) = cw_propagate(
        [100.0_f32, -250.0, 40.0],
        [0.2, -0.1, 0.05],
        0.00113,
        1700.0,
    )
    .unwrap();
    let (r64, _) = cw_propagate(
        [100.0_f64, -250.0, 40.0],
        [0.2, -0.1, 0.05],
        0.00113,
        1700.0,
    )
    .unwrap();
    for (a, b) in r32.iter().zip(r64.iter()) {
        assert!(
            (f64::from(*a) - b).abs() < 1e-3 * b.abs().max(1.0),
            "{a} {b}"
        );
    }
    let (d32, _) = cw_two_impulse(
        [100.0_f32, -250.0, 40.0],
        [0.2, -0.1, 0.05],
        0.00113,
        1700.0,
    )
    .unwrap();
    let (d64, _) = cw_two_impulse(
        [100.0_f64, -250.0, 40.0],
        [0.2, -0.1, 0.05],
        0.00113,
        1700.0,
    )
    .unwrap();
    for (a, b) in d32.iter().zip(d64.iter()) {
        assert!((f64::from(*a) - b).abs() < 1e-3, "{a} {b}");
    }
    let e32 = edelbaum_delta_v(7.726_f32, 3.0747, 0.497_418_85).unwrap();
    assert!((f64::from(e32) - 5.950_974_108_26).abs() < 1e-5);
    let o32 = oberth_excess_speed(0.0_f32, 1.0, 7000.0, 398_600.44).unwrap();
    assert!((f64::from(o32) - 4.726_887_116).abs() < 1e-3);
}
