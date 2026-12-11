//! Mutation-killing tests for `equinoctial` and `classical`.
use ricemath_orbit::eccentric_longitude_from_mean;
use std::f64::consts::{PI, TAU};

#[test]
fn eccentric_longitude_solves_kepler_over_sweep() {
    let ecc = [0.0, 0.1, 0.5, 0.9, 0.99, 0.999, 0.9999, 0.99999, 0.3, 0.7, 0.95, 0.999999];
    for e in ecc {
        for ia in 0..8 {
            let w = ia as f64 * 0.7;
            let (f, g) = (e * w.cos(), e * w.sin());
            for im in 0..720 {
                let m = im as f64 * TAU / 720.0 + 1e-9;
                let k = eccentric_longitude_from_mean(f, g, m).expect("converges");
                let r = (k - m) - f * k.sin() + g * k.cos();
                let r = (r + PI).rem_euclid(TAU) - PI;
                assert!((0.0..TAU).contains(&k));
                assert!(r.abs() < 1e-12, "e={e} m={m} residual={r}");
            }
        }
    }
}
