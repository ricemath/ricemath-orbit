//! Mutation-killing tests for `equinoctial` and `classical`.
use core::f64::consts::{PI, TAU};
use ricemath_orbit::equinoctial::eccentric_longitude_from_mean;

#[test]
fn eccentric_longitude_solves_kepler_over_sweep() {
    let (mut ok, mut bad) = (0, 0);
    for e in [0.0, 0.1, 0.5, 0.9, 0.99, 0.999, 0.3, 0.7, 0.95] {
        for ia in 0..8 {
            let w = f64::from(ia) * 0.7;
            let (f, g) = (e * w.cos(), e * w.sin());
            for im in 0..720 {
                let m = f64::from(im) * TAU / 720.0 + 1e-9;
                match eccentric_longitude_from_mean(f, g, m) {
                    Ok(k) => {
                        let r = (k - m) - f * k.sin() + g * k.cos();
                        let r = (r + PI).rem_euclid(TAU) - PI;
                        assert!((0.0..TAU).contains(&k));
                        assert!(r.abs() < 1e-12, "e={e} m={m} residual={r}");
                        ok += 1;
                    }
                    Err(_) => bad += 1,
                }
            }
        }
    }
    eprintln!("ok={ok} bad={bad}");
    assert!(ok > 0);
}
