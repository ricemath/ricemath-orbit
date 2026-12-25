//! Given `tests/data/uncertain_reference.tsv` (made by `tools/oracle/uncertain_reference.py` at
//! 50 digits), when each row is replayed through the `_propagate` form, then the value and the
//! derivative agree with the mpmath number at relative 1e-9.

use ricemath_orbit::anomaly::*;
use ricemath_orbit::classical::*;
use ricemath_orbit::equinoctial::*;
use ricemath_orbit::j2::*;
use ricemath_orbit::kepler::*;
use ricemath_orbit::maneuver::*;
use ricemath_orbit::propagate::*;
use ricemath_orbit::stumpff::*;

fn flat<const N: usize>(p: ricemath_orbit::uncertain::Propagated<f64, N>) -> (f64, Vec<f64>) {
    (p.output.value, p.gradient.to_vec())
}

// The same helper under the names that `run` uses for the number of inputs.
use self::flat as n3;
use self::flat as one;
use self::flat as six;
use self::flat as two;

fn arr<const N: usize>(v: &[f64]) -> [f64; N] {
    <[f64; N]>::try_from(v).unwrap()
}

/// Value and gradient of the functions of part 3 (classical, equinoctial, propagate).
fn run_part3(name: &str, v: &[f64]) -> Option<(f64, Vec<f64>)> {
    let kind = name.split(':').next().unwrap_or(name);
    Some(match name {
        "flight_path_angle" => {
            flat(flight_path_angle_propagate(arr::<2>(v), [0.01; 2], None).unwrap())
        }
        "radius_at_true" => flat(radius_at_true_propagate(arr::<3>(v), [0.01; 3], None).unwrap()),
        "speed_at_true" => flat(speed_at_true_propagate(arr::<4>(v), [0.01; 4], None).unwrap()),
        "true_at_radius" => flat(true_at_radius_propagate(arr::<3>(v), [0.01; 3], None).unwrap()),
        "mean_longitude_from_true" => {
            flat(mean_longitude_from_true_propagate(arr::<3>(v), [0.01; 3], None).unwrap())
        }
        "eccentric_longitude_from_mean" => {
            flat(eccentric_longitude_from_mean_propagate(arr::<3>(v), [0.01; 3], None).unwrap())
        }
        "true_longitude_from_mean" => {
            flat(true_longitude_from_mean_propagate(arr::<3>(v), [0.01; 3], None).unwrap())
        }
        "universal_anomaly" => {
            flat(universal_anomaly_propagate(arr::<5>(v), [0.01; 5], None).unwrap())
        }
        _ if kind == "delaunay" => {
            let d = classical_to_delaunay_propagate(arr::<7>(v), [0.01; 7], None).unwrap();
            flat(
                match name {
                    "delaunay:big_l" => d.big_l,
                    "delaunay:big_g" => d.big_g,
                    "delaunay:big_h" => d.big_h,
                    _ => d.l,
                }
                .unwrap(),
            )
        }
        _ if kind == "delaunay_inverse" => {
            let d = delaunay_to_classical_propagate(arr::<7>(v), [0.01; 7], None).unwrap();
            flat(
                match name {
                    "delaunay_inverse:p" => d.p,
                    "delaunay_inverse:e" => d.e,
                    "delaunay_inverse:i" => d.i,
                    _ => d.nu,
                }
                .unwrap(),
            )
        }
        _ if kind == "classical_to_equinoctial" => {
            let q = classical_to_equinoctial_propagate(arr::<6>(v), [0.01; 6], None).unwrap();
            flat(
                match name.rsplit(':').next() {
                    Some("p") => q.p,
                    Some("f") => q.f,
                    Some("g") => q.g,
                    Some("h") => q.h,
                    Some("k") => q.k,
                    _ => q.l,
                }
                .unwrap(),
            )
        }
        _ if kind == "equinoctial_to_classical" => {
            let c = equinoctial_to_classical_propagate(arr::<6>(v), [0.01; 6], None).unwrap();
            flat(
                match name.rsplit(':').next() {
                    Some("p") => c.p,
                    Some("e") => c.e,
                    Some("i") => c.i,
                    Some("raan") => c.raan,
                    Some("argp") => c.argp,
                    _ => c.nu,
                }
                .unwrap(),
            )
        }
        _ => return None,
    })
}

/// Value and gradient of the function `name` at `v`.
fn run(name: &str, v: &[f64]) -> (f64, Vec<f64>) {
    if let Some(r) = run_part3(name, v) {
        return r;
    }
    let a3 = |v: &[f64]| <[f64; 3]>::try_from(v).unwrap();
    let s2 = [0.01, 0.01];
    let w2 = [v[0], *v.get(1).unwrap_or(&0.0)];
    let w6 = |()| <[f64; 6]>::try_from(v).unwrap();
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
        "hohmann:dv1" | "hohmann:dv2" | "hohmann:tof" => {
            let p = hohmann_propagate(a3(v), [0.01; 3], None).unwrap();
            let f = match name {
                "hohmann:dv1" => p.dv1,
                "hohmann:dv2" => p.dv2,
                _ => p.tof,
            };
            n3(f.unwrap())
        }
        "bielliptic:dv1" | "bielliptic:dv2" | "bielliptic:dv3" | "bielliptic:tof" => {
            let p =
                bielliptic_propagate(<[f64; 4]>::try_from(v).unwrap(), [0.01; 4], None).unwrap();
            let f = match name {
                "bielliptic:dv1" => p.dv1,
                "bielliptic:dv2" => p.dv2,
                "bielliptic:dv3" => p.dv3,
                _ => p.tof,
            };
            let q = f.unwrap();
            (q.output.value, q.gradient.to_vec())
        }
        "phasing:dv" | "phasing:tof" => {
            let p = phasing_propagate(a3(v), 2, [0.01; 3], None).unwrap();
            n3(if name == "phasing:dv" { p.dv1 } else { p.tof }.unwrap())
        }
        "plane_change" => two(plane_change_propagate([v[0], v[1]], s2, None).unwrap()),
        "combined_plane_change" => {
            n3(combined_plane_change_propagate(a3(v), [0.01; 3], None).unwrap())
        }
        "departure_delta_v" => n3(departure_delta_v_propagate(a3(v), [0.01; 3], None).unwrap()),
        "rendezvous_phase_angle" => {
            n3(rendezvous_phase_angle_propagate(a3(v), [0.01; 3], None).unwrap())
        }
        "stumpff_c2" => one(stumpff_c2_propagate([v[0]], [0.01], None).unwrap()),
        "stumpff_c3" => one(stumpff_c3_propagate([v[0]], [0.01], None).unwrap()),
        other => panic!("unknown function {other}"),
    }
}

fn close(a: f64, b: f64, what: &str) {
    assert!(
        // Relative 1e-9; an exact zero of the mpmath derivative also allows 1e-13 of absolute error.
        (a - b).abs() <= if b == 0.0 { 1e-13 } else { 1e-9 * b.abs() },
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
    assert!(rows >= 200, "rows replayed: {rows}");
}
