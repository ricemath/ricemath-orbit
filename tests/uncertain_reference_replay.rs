//! Given `tests/data/uncertain_reference.tsv` (made by `tools/oracle/uncertain_reference.py` at
//! 50 digits), when each row is replayed through the `_propagate` form, then the value and the
//! derivative agree with the mpmath number at relative 1e-9.

use ricemath_orbit::anomaly::*;
use ricemath_orbit::j2::*;
use ricemath_orbit::kepler::*;

/// Value and gradient of the function `name` at `v`.
fn run(name: &str, v: &[f64]) -> (f64, Vec<f64>) {
    let one =
        |p: ricemath_orbit::uncertain::Propagated<f64, 1>| (p.output.value, p.gradient.to_vec());
    let two =
        |p: ricemath_orbit::uncertain::Propagated<f64, 2>| (p.output.value, p.gradient.to_vec());
    let six =
        |p: ricemath_orbit::uncertain::Propagated<f64, 6>| (p.output.value, p.gradient.to_vec());
    let s2 = [0.01, 0.01];
    let w2 = [v[0], *v.get(1).unwrap_or(&0.0)];
    let w6 = |_: ()| <[f64; 6]>::try_from(v).unwrap();
    let s6 = [1e-9; 6];
    match name {
        "true_from_eccentric" => two(true_from_eccentric_propagate(w2, s2, None).unwrap()),
        "eccentric_from_true" => two(eccentric_from_true_propagate(w2, s2, None).unwrap()),
        "mean_from_eccentric" => two(mean_from_eccentric_propagate(w2, s2, None).unwrap()),
        "true_from_hyperbolic" => two(true_from_hyperbolic_propagate(w2, s2, None).unwrap()),
        "hyperbolic_from_true" => two(hyperbolic_from_true_propagate(w2, s2, None).unwrap()),
        "mean_from_hyperbolic" => two(mean_from_hyperbolic_propagate(w2, s2, None).unwrap()),
        "eccentric_from_mean" => two(eccentric_from_mean_propagate(w2, s2, None).unwrap()),
        "hyperbolic_from_mean" => two(hyperbolic_from_mean_propagate(w2, s2, None).unwrap()),
        "true_from_parabolic_mean" => {
            one(true_from_parabolic_mean_propagate([v[0]], [0.01], None).unwrap())
        }
        "parabolic_mean_from_true" => {
            one(parabolic_mean_from_true_propagate([v[0]], [0.01], None).unwrap())
        }
        "j2_rates:raan_dot" => six(j2_rates_propagate(w6(()), s6, None).unwrap().raan_dot),
        "j2_rates:argp_dot" => six(j2_rates_propagate(w6(()), s6, None).unwrap().argp_dot),
        "j2_rates:mean_anomaly_dot" => six(j2_rates_propagate(w6(()), s6, None)
            .unwrap()
            .mean_anomaly_dot),
        "nodal_period" => six(nodal_period_propagate(w6(()), s6, None).unwrap()),
        "apsidal_period" => six(apsidal_period_propagate(w6(()), s6, None).unwrap()),
        "sun_synchronous_inclination" => {
            six(sun_synchronous_inclination_propagate(w6(()), s6, None).unwrap())
        }
        "sun_synchronous_semi_major_axis" => {
            six(sun_synchronous_semi_major_axis_propagate(w6(()), s6, None).unwrap())
        }
        other => panic!("unknown function {other}"),
    }
}

fn close(a: f64, b: f64, what: &str) {
    assert!(
        (a - b).abs() <= 1e-9 * b.abs().max(1e-300),
        "{what}: {a} vs {b}"
    );
}

#[test]
fn every_reference_row_agrees_at_1e_9() {
    let text = include_str!("data/uncertain_reference.tsv");
    let mut rows = 0;
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let f: Vec<&str> = line.split('\t').collect();
        let slot: usize = f[1].parse().unwrap();
        let v: Vec<f64> = f[2].split(',').map(|s| s.parse().unwrap()).collect();
        let (value, gradient) = run(f[0], &v);
        close(value, f[3].parse().unwrap(), &format!("{} value", f[0]));
        close(
            gradient[slot],
            f[4].parse().unwrap(),
            &format!("{} slot {slot}", f[0]),
        );
        rows += 1;
    }
    assert!(rows >= 80, "rows replayed: {rows}");
}
