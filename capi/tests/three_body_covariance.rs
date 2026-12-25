//! Given the C exports of the three-body and covariance functions, when they run on the rows of
//! `tests/data/three_body.tsv`, then each value is within 64 eps of the oracle (the Rust test bound);
//! when an input is invalid, then the status names the argument.
use ricemath_orbit_capi::*;
use std::fs;
use std::ptr::{null, null_mut};

const EM: f64 = 0.012_150_585_609_624_04;
static ZERO: [f64; 3] = [0.0; 3];

fn cov() -> RmOrbitMatrix6<f64> {
    let mut m = [0.0; 36];
    for (i, d) in [1e-6, 2e-6, 1.5e-6, 1e-12, 3e-12, 2e-12].iter().enumerate() {
        m[7 * i] = *d;
    }
    m[3] = 3e-10;
    m[18] = 3e-10;
    m[10] = -5e-10;
    m[25] = -5e-10;
    RmOrbitMatrix6 { m }
}

#[test]
fn oracle_replay_through_c() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../tests/data/three_body.tsv");
    let text = fs::read_to_string(path).unwrap();
    let mut rows = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let mut a: Vec<f64> = f[2..10].iter().filter_map(|s| s.parse().ok()).collect();
        a.resize(8, 0.0);
        let oracle: f64 = f[10].parse().unwrap();
        let scale: f64 = f[11].parse().unwrap();
        let idx = |i: usize| usize::from(f[1].as_bytes()[i] - b'0');
        let s = RmOrbitState {
            r: [a[0], a[1], a[2]],
            v: [a[3], a[4], a[5]],
        };
        let mut x = 0.0_f64;
        let mut st = RmOrbitState {
            r: [0.0; 3],
            v: [0.0; 3],
        };
        let mut mat = RmOrbitMatrix6 { m: [0.0; 36] };
        let mut vec3 = RmOrbitVector { v: [0.0; 3] };
        let mut lp = RmOrbitLagrange {
            l1: [0.0; 3],
            l2: [0.0; 3],
            l3: [0.0; 3],
            l4: [0.0; 3],
            l5: [0.0; 3],
        };
        let (code, got, bound) = unsafe {
            match f[0] {
                "lagrange_points" => {
                    let c = rm_orbit_lagrange_points(a[0], &raw mut lp, null_mut());
                    (
                        c,
                        [lp.l1, lp.l2, lp.l3, lp.l4, lp.l5][idx(1) - 1][0],
                        oracle.abs().max(1.0),
                    )
                }
                "jacobi_constant" if f[1].starts_with('L') => {
                    let c = rm_orbit_lagrange_points(a[0], &raw mut lp, null_mut());
                    assert_eq!(c, 0);
                    let p = [lp.l1, lp.l2, lp.l3, lp.l4, lp.l5][idx(1) - 1];
                    (
                        rm_orbit_jacobi_constant(
                            &raw const p,
                            &raw const ZERO,
                            a[0],
                            &raw mut x,
                            null_mut(),
                        ),
                        x,
                        oracle.abs().max(1.0),
                    )
                }
                "jacobi_constant" => (
                    rm_orbit_jacobi_constant(
                        &raw const s.r,
                        &raw const s.v,
                        a[6],
                        &raw mut x,
                        null_mut(),
                    ),
                    x,
                    oracle.abs().max(1.0),
                ),
                "cr3bp_acceleration" => {
                    let c = rm_orbit_cr3bp_acceleration(
                        &raw const s.r,
                        &raw const s.v,
                        a[6],
                        &raw mut vec3,
                        null_mut(),
                    );
                    (c, vec3.v[idx(0)], oracle.abs().max(1.0))
                }
                "state_transition_matrix" => {
                    let c = rm_orbit_state_transition_matrix(
                        &raw const s,
                        a[6],
                        a[7],
                        &raw mut mat,
                        null_mut(),
                    );
                    (c, mat.m[6 * idx(0) + idx(1)], scale)
                }
                "cr3bp_mass_ratio" => (
                    rm_orbit_cr3bp_mass_ratio(a[0], a[1], &raw mut x, null_mut()),
                    x,
                    oracle.abs(),
                ),
                "cr3bp_angular_rate" => (
                    rm_orbit_cr3bp_angular_rate(a[0], a[1], &raw mut x, null_mut()),
                    x,
                    oracle.abs(),
                ),
                "cr3bp_time_to_si" => (
                    rm_orbit_cr3bp_time_to_si(a[0], a[1], &raw mut x, null_mut()),
                    x,
                    oracle.abs(),
                ),
                "cr3bp_time_from_si" => (
                    rm_orbit_cr3bp_time_from_si(a[0], a[1], &raw mut x, null_mut()),
                    x,
                    oracle.abs(),
                ),
                "cr3bp_to_si" | "cr3bp_from_si" => {
                    let c = if f[0] == "cr3bp_to_si" {
                        rm_orbit_cr3bp_to_si(&raw const s, a[6], a[7], &raw mut st, null_mut())
                    } else {
                        rm_orbit_cr3bp_from_si(&raw const s, a[6], a[7], &raw mut st, null_mut())
                    };
                    let all = [st.r[0], st.r[1], st.r[2], st.v[0], st.v[1], st.v[2]];
                    (c, all[idx(0)], oracle.abs())
                }
                "propagate_covariance" | "propagate_covariance_with_noise" => {
                    let p = cov();
                    let c = if f[0] == "propagate_covariance" {
                        rm_orbit_propagate_covariance(
                            &raw const s,
                            &raw const p,
                            a[6],
                            a[7],
                            &raw mut mat,
                            null_mut(),
                        )
                    } else {
                        rm_orbit_propagate_covariance_with_noise(
                            &raw const s,
                            &raw const p,
                            &raw const p,
                            a[6],
                            a[7],
                            &raw mut mat,
                            null_mut(),
                        )
                    };
                    (c, mat.m[6 * idx(0) + idx(1)], scale)
                }
                other => panic!("unknown function {other}"),
            }
        };
        assert_eq!(code, 0, "{line}");
        assert!(
            (got - oracle).abs() <= 64.0 * f64::EPSILON * bound,
            "{line}: {got}"
        );
        rows += 1;
    }
    assert!(rows > 500);
}

#[test]
fn invalid_inputs_name_the_argument() {
    let mut x = 7.0_f64;
    let mut d: RmOrbitErrorDetail = unsafe { core::mem::zeroed() };
    // SAFETY: valid pointers for one value and one detail.
    unsafe {
        // m2 > m1: argument 1 (position + 1 = 2), kind invalid_input.
        assert_eq!(
            rm_orbit_cr3bp_mass_ratio(1.0, 2.0, &raw mut x, &raw mut d),
            1 + 256 * 2
        );
        assert_eq!(x, 7.0);
        // Null state pointer: null_pointer at argument 0.
        let mut m = RmOrbitMatrix6 { m: [0.0; 36] };
        assert_eq!(
            rm_orbit_state_transition_matrix(null(), 1.0, 1.0, &raw mut m, null_mut()),
            4 + 256
        );
        // Position at a body.
        let r = [-EM, 0.0, 0.0];
        assert_eq!(
            rm_orbit_jacobi_constant(&raw const r, &raw const ZERO, EM, &raw mut x, null_mut())
                & 255,
            1
        );
        // f32 twin.
        let mut y = 0.0_f32;
        assert_eq!(
            rm_orbit_cr3bp_mass_ratio_f32(1.0, 1.0, &raw mut y, null_mut()),
            0
        );
        assert_eq!(y, 0.5);
    }
}
