//! Relative motion and low thrust: oracle replay (route O), checks of the task text and
//! properties (route P). Rows come from `tests/data/relative.tsv`, made by
//! `tools/oracle/gen_relative.py` (mpmath, 60 digits; no crate code).

use std::fs;
use std::path::PathBuf;

use ricemath_orbit::low_thrust::{
    constant_acceleration_time, edelbaum_delta_v, edelbaum_start_yaw, ground_track_shift,
    oberth_excess_speed, repeat_ground_track_semi_major_axis,
};
use ricemath_orbit::relative::{
    cw_propagate, cw_state_transition, cw_two_impulse, hill_drift_per_orbit, hill_drift_rate,
};
use ricemath_orbit::{Error, Float};

fn vec3(a: &[f64], at: usize) -> [f64; 3] {
    [a[at], a[at + 1], a[at + 2]]
}

fn whole(x: f64) -> u32 {
    format!("{x}").parse().unwrap()
}

fn run(function: &str, variant: &str, a: &[f64]) -> Result<f64, Error> {
    let index = |i: usize| {
        variant
            .as_bytes()
            .get(i)
            .map_or(0, |b| usize::from(b - b'0'))
    };
    match function {
        "cw_state_transition" => cw_state_transition(a[0], a[1]).map(|m| m[index(0)][index(1)]),
        "cw_propagate" => cw_propagate(vec3(a, 2), vec3(a, 5), a[0], a[1]).map(|(r, v)| {
            let all = [r[0], r[1], r[2], v[0], v[1], v[2]];
            all[index(0)]
        }),
        "cw_two_impulse" => cw_two_impulse(vec3(a, 2), vec3(a, 5), a[0], a[1]).map(|(d1, d2)| {
            let pick = if variant.starts_with("dv1") { d1 } else { d2 };
            pick[index(3)]
        }),
        "hill_drift_per_orbit" => hill_drift_per_orbit(a[0]),
        "hill_drift_rate" => hill_drift_rate(a[0], a[1]),
        "edelbaum_delta_v" => edelbaum_delta_v(a[0], a[1], a[2]),
        "edelbaum_start_yaw" => edelbaum_start_yaw(a[0], a[1], a[2]),
        "constant_acceleration_time" => constant_acceleration_time(a[0], a[1]),
        "oberth_excess_speed" => oberth_excess_speed(a[0], a[1], a[2], a[3]),
        "ground_track_shift" => ground_track_shift(a[0], a[1]),
        "repeat_ground_track_semi_major_axis" => {
            repeat_ground_track_semi_major_axis(whole(a[0]), whole(a[1]), a[2], a[3])
        }
        _ => panic!("unknown function {function}"),
    }
}

#[test]
fn oracle_replay() {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "data", "relative.tsv"]
        .iter()
        .collect();
    let text = fs::read_to_string(path).unwrap();
    let mut counts = std::collections::BTreeMap::<String, (usize, usize)>::new();
    let mut worst = 0.0_f64;
    let mut per_function = std::collections::BTreeMap::<String, f64>::new();
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 14, "malformed row: {line}");
        let args: Vec<f64> = f[2..10].iter().filter_map(|x| x.parse().ok()).collect();
        let result = run(f[0], f[1], &args);
        let entry = counts.entry(f[0].to_string()).or_default();
        entry.0 += 1;
        match f[10] {
            "-" => {
                let oracle: f64 = f[11].parse().unwrap();
                let scale: f64 = f[12].parse().unwrap();
                let k: f64 = f[13].parse().unwrap();
                let got = result.unwrap_or_else(|e| panic!("{line}: {e}"));
                let diff = (got - oracle).abs();
                if scale > 0.0 {
                    let units = diff / (f64::EPSILON * scale);
                    worst = worst.max(units);
                    let slot = per_function.entry(f[0].to_string()).or_default();
                    *slot = slot.max(units);
                }
                assert!(
                    diff <= k * f64::EPSILON * scale,
                    "{line}: got {got}, error {diff}"
                );
            }
            "!" => {
                entry.1 += 1;
                assert!(
                    matches!(result, Err(Error::NoValue { .. })),
                    "{line}: {result:?}"
                );
            }
            name => {
                entry.1 += 1;
                assert!(
                    matches!(result, Err(Error::InvalidInput { name: got, .. }) if got == name),
                    "{line}: {result:?}"
                );
            }
        }
    }
    assert_eq!(counts.len(), 11, "every function has rows");
    for (name, (rows, errors)) in &counts {
        assert!(
            *rows > *errors && *errors > 0,
            "{name}: {rows} rows, {errors} errors"
        );
    }
    println!("worst error: {worst} eps*scale");
    for (name, units) in &per_function {
        println!("accuracy {name}: {units:.2} eps*scale");
    }
    assert!(worst < 64.0);
}

#[test]
fn check_value_of_the_task_text_propagation() {
    let (r, _) = cw_propagate([100.0, -250.0, 40.0], [0.2, -0.1, 0.05], 0.00113, 1700.0).unwrap();
    for (got, want) in r
        .iter()
        .zip([431.460_140_958_72, -1_136.944_651_920_9, 27.838_508_181_995])
    {
        assert!(
            (got - want).abs() < 1e-9 * want.abs().max(1.0),
            "{got} vs {want}"
        );
    }
}

#[test]
fn check_value_of_the_task_text_edelbaum() {
    let dv = edelbaum_delta_v(7.726, 3.0747, 28.5_f64.to_radians()).unwrap();
    assert!((dv - 5.950_974_108_26).abs() < 1e-10, "{dv}");
}

fn mul(a: &[[f64; 6]; 6], b: &[[f64; 6]; 6]) -> [[f64; 6]; 6] {
    let mut out = [[0.0; 6]; 6];
    for (i, row) in out.iter_mut().enumerate() {
        for (j, e) in row.iter_mut().enumerate() {
            *e = (0..6).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    out
}

fn det(m: &[[f64; 6]; 6]) -> f64 {
    // Gaussian elimination with partial pivoting.
    let mut a = *m;
    let mut d = 1.0;
    for c in 0..6 {
        let p = (c..6)
            .max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs()))
            .unwrap();
        if a[p][c] == 0.0 {
            return 0.0;
        }
        if p != c {
            a.swap(p, c);
            d = -d;
        }
        d *= a[c][c];
        for i in c + 1..6 {
            let f = a[i][c] / a[c][c];
            for j in c..6 {
                a[i][j] -= f * a[c][j];
            }
        }
    }
    d
}

#[test]
fn matrix_has_determinant_one_and_composes() {
    let n = 0.00113;
    for (t1, t2) in [(100.0, 700.0), (1700.0, 1300.0), (-500.0, 2500.0)] {
        let m1 = cw_state_transition(n, t1).unwrap();
        let m2 = cw_state_transition(n, t2).unwrap();
        let m12 = cw_state_transition(n, t1 + t2).unwrap();
        assert!((det(&m1) - 1.0).abs() < 1e-9, "{}", det(&m1));
        let prod = mul(&m2, &m1);
        for (row, want) in prod.iter().zip(m12.iter()) {
            for (a, b) in row.iter().zip(want.iter()) {
                assert!((a - b).abs() < 1e-9 * (1.0 + b.abs()), "{a} vs {b}");
            }
        }
    }
}

#[test]
fn two_impulse_reaches_the_origin_at_rest() {
    let n = 0.00113;
    let r0 = [100.0, -250.0, 40.0];
    let v0 = [0.2, -0.1, 0.05];
    let (dv1, dv2) = cw_two_impulse(r0, v0, n, 1700.0).unwrap();
    let start = [v0[0] + dv1[0], v0[1] + dv1[1], v0[2] + dv1[2]];
    let (r, v) = cw_propagate(r0, start, n, 1700.0).unwrap();
    for k in 0..3 {
        assert!(r[k].abs() < 1e-9, "r {r:?}");
        assert!((v[k] + dv2[k]).abs() < 1e-12, "v {v:?} dv2 {dv2:?}");
    }
}

#[test]
fn singular_times_are_errors_not_large_numbers() {
    let r0 = [1.0, 2.0, 3.0];
    let v0 = [0.0; 3];
    for x in [
        core::f64::consts::PI,
        core::f64::consts::TAU,
        2.0 * core::f64::consts::TAU,
    ] {
        assert!(matches!(
            cw_two_impulse(r0, v0, 1.0, x),
            Err(Error::NoValue { .. })
        ));
    }
    // A time near the singular one is an error as well; far from it is a value.
    assert!(cw_two_impulse(r0, v0, 1.0, core::f64::consts::TAU + 1e-12).is_err());
    assert!(cw_two_impulse(r0, v0, 1.0, core::f64::consts::TAU + 0.1).is_ok());
    // In-plane only: a z of 0 does not remove the plane singularity at 2 pi.
    assert!(cw_two_impulse([1.0, 2.0, 0.0], v0, 1.0, core::f64::consts::TAU).is_err());
}

#[test]
fn hill_drift_rate_times_period_is_drift_per_orbit() {
    let n = 0.0011;
    let da = 12.5;
    let per_orbit = hill_drift_per_orbit(da).unwrap();
    let rate = hill_drift_rate(n, da).unwrap();
    assert!((rate * core::f64::consts::TAU / n - per_orbit).abs() < 1e-12);
}

#[test]
fn edelbaum_limits() {
    // No plane change: the difference of the speeds.
    assert!((edelbaum_delta_v(7.0, 5.0, 0.0).unwrap() - 2.0).abs() < 1e-15);
    // Equal speeds: a chord, and the yaw is a right angle or more.
    assert!(edelbaum_start_yaw(7.0, 7.0, 1.0).unwrap() > 0.0);
    assert!(edelbaum_start_yaw(8.0, 4.0, 2.0).unwrap().is_finite());
}

#[test]
fn oberth_bound_orbit_is_an_error_and_gain_is_larger_deep() {
    let mu = 398_600.441_8;
    assert!(matches!(
        oberth_excess_speed(0.0, -1.0, 7000.0, mu),
        Err(Error::NoValue { .. })
    ));
    let near = oberth_excess_speed(1.0, 0.5, 7000.0, mu).unwrap();
    let far = oberth_excess_speed(1.0, 0.5, 70000.0, mu).unwrap();
    assert!(near > far && far > 1.0);
    assert!((oberth_excess_speed(3.0_f64, 0.0, 7000.0, mu).unwrap() - 3.0).abs() < 1e-14);
}

#[test]
fn ground_track_values() {
    let omega = 7.292_115_9e-5;
    let a = repeat_ground_track_semi_major_axis(1, 1, omega, 398_600.441_8).unwrap();
    assert!((a - 42164.0).abs() < 5.0, "geosynchronous radius {a}");
    let shift = ground_track_shift(2.0 * core::f64::consts::PI / omega, omega).unwrap();
    assert!((shift + core::f64::consts::TAU).abs() < 1e-12);
    // The f32 type works as well.
    assert!(
        edelbaum_delta_v(7.726_f32, 3.0747, 0.5)
            .unwrap()
            .is_finite()
    );
    assert!(cw_state_transition(0.001_f32, 100.0).is_ok());
    let _ = <f64 as Float>::PI;
}
