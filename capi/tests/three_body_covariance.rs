//! Given the C exports of the three-body and covariance functions, when they run on the rows of
//! `tests/data/three_body.tsv`, then each value is within 64 eps of the oracle (the Rust test bound);
//! when an input is invalid, then the status names the argument.
use core::ptr::{null, null_mut};
use ricemath_orbit_capi::*;
use std::fs;

const EM: f64 = 0.012_150_585_609_624_04;
static ZERO: [f64; 3] = [0.0; 3];

fn cov() -> RmOrbitMatrix6<f64> {
    let mut m = [0.0; 36];
    let diag = [1e-6, 2e-6, 1.5e-6, 1e-12, 3e-12, 2e-12];
    for (slot, d) in m.iter_mut().step_by(7).zip(diag) {
        *slot = d;
    }
    for (k, slot) in m.iter_mut().enumerate() {
        match k {
            3 | 18 => *slot = 3e-10,
            10 | 25 => *slot = -5e-10,
            _ => {}
        }
    }
    RmOrbitMatrix6 { m }
}

fn at<T: Copy + Default>(s: &[T], i: usize) -> T {
    s.get(i).copied().unwrap_or_default()
}

macro_rules! scalar2 {
    ($name:ident, $export:ident) => {
        fn $name(a: f64, b: f64) -> (i32, f64) {
            let mut x = 0.0_f64;
            // SAFETY: `x` is a live aligned local; the detail pointer is null (allowed).
            let c = unsafe { $export(a, b, &raw mut x, null_mut()) };
            (c, x)
        }
    };
}
scalar2!(mass_ratio, rm_orbit_cr3bp_mass_ratio);
scalar2!(angular_rate, rm_orbit_cr3bp_angular_rate);
scalar2!(time_to_si, rm_orbit_cr3bp_time_to_si);
scalar2!(time_from_si, rm_orbit_cr3bp_time_from_si);

macro_rules! state2 {
    ($name:ident, $export:ident) => {
        fn $name(s: &RmOrbitState<f64>, a: f64, b: f64) -> (i32, [f64; 6]) {
            let mut st = RmOrbitState {
                r: [0.0; 3],
                v: [0.0; 3],
            };
            // SAFETY: all pointers are to live aligned locals; the detail pointer is null.
            let c = unsafe { $export(s, a, b, &raw mut st, null_mut()) };
            let [r0, r1, r2] = st.r;
            let [v0, v1, v2] = st.v;
            (c, [r0, r1, r2, v0, v1, v2])
        }
    };
}
state2!(to_si, rm_orbit_cr3bp_to_si);
state2!(from_si, rm_orbit_cr3bp_from_si);

fn lagrange(mu: f64) -> (i32, [[f64; 3]; 5]) {
    let mut lp = RmOrbitLagrange {
        l1: [0.0; 3],
        l2: [0.0; 3],
        l3: [0.0; 3],
        l4: [0.0; 3],
        l5: [0.0; 3],
    };
    // SAFETY: `lp` is a live aligned local; the detail pointer is null.
    let c = unsafe { rm_orbit_lagrange_points(mu, &raw mut lp, null_mut()) };
    (c, [lp.l1, lp.l2, lp.l3, lp.l4, lp.l5])
}

fn jacobi(r: &[f64; 3], v: &[f64; 3], mu: f64) -> (i32, f64) {
    let mut x = 0.0_f64;
    // SAFETY: `r`, `v` and `x` are live aligned values; the detail pointer is null.
    let c = unsafe { rm_orbit_jacobi_constant(r, v, mu, &raw mut x, null_mut()) };
    (c, x)
}

fn acceleration(s: &RmOrbitState<f64>, mu: f64) -> (i32, [f64; 3]) {
    let mut out = RmOrbitVector { v: [0.0; 3] };
    // SAFETY: `s.r`, `s.v` and `out` are live aligned values; the detail pointer is null.
    let c = unsafe {
        rm_orbit_cr3bp_acceleration(&raw const s.r, &raw const s.v, mu, &raw mut out, null_mut())
    };
    (c, out.v)
}

fn stm(s: &RmOrbitState<f64>, mu: f64, t: f64) -> (i32, [f64; 36]) {
    let mut m = RmOrbitMatrix6 { m: [0.0; 36] };
    // SAFETY: all pointers are to live aligned locals; the detail pointer is null.
    let c = unsafe { rm_orbit_state_transition_matrix(s, mu, t, &raw mut m, null_mut()) };
    (c, m.m)
}

fn covariance(s: &RmOrbitState<f64>, noise: bool, mu: f64, t: f64) -> (i32, [f64; 36]) {
    let p = cov();
    let mut m = RmOrbitMatrix6 { m: [0.0; 36] };
    let c = if noise {
        // SAFETY: all pointers are to live aligned locals; the detail pointer is null.
        unsafe {
            rm_orbit_propagate_covariance_with_noise(
                s,
                &raw const p,
                &raw const p,
                mu,
                t,
                &raw mut m,
                null_mut(),
            )
        }
    } else {
        // SAFETY: as above.
        unsafe { rm_orbit_propagate_covariance(s, &raw const p, mu, t, &raw mut m, null_mut()) }
    };
    (c, m.m)
}

/// One row: the status, the value under test and the comparison scale.
fn evaluate(f: &[&str], a: &[f64], oracle: f64, scale: f64) -> (i32, f64, f64) {
    let tag = at(f, 1).as_bytes();
    let idx = |i: usize| usize::from(at(tag, i) - b'0');
    let s = RmOrbitState {
        r: [at(a, 0), at(a, 1), at(a, 2)],
        v: [at(a, 3), at(a, 4), at(a, 5)],
    };
    let loose = oracle.abs().max(1.0);
    let (mu, t) = (at(a, 6), at(a, 7));
    match at(f, 0) {
        "lagrange_points" => {
            let (c, p) = lagrange(at(a, 0));
            (c, at(&at(&p, idx(1) - 1), 0), loose)
        }
        "jacobi_constant" if at(tag, 0) == b'L' => {
            let (c, p) = lagrange(at(a, 0));
            assert_eq!(c, 0);
            let (c, x) = jacobi(&at(&p, idx(1) - 1), &ZERO, at(a, 0));
            (c, x, loose)
        }
        "jacobi_constant" => {
            let (c, x) = jacobi(&s.r, &s.v, mu);
            (c, x, loose)
        }
        "cr3bp_acceleration" => {
            let (c, v) = acceleration(&s, mu);
            (c, at(&v, idx(0)), loose)
        }
        "state_transition_matrix" => {
            let (c, m) = stm(&s, mu, t);
            (c, at(&m, 6 * idx(0) + idx(1)), scale)
        }
        "cr3bp_mass_ratio" => {
            let (c, x) = mass_ratio(at(a, 0), at(a, 1));
            (c, x, oracle.abs())
        }
        "cr3bp_angular_rate" => {
            let (c, x) = angular_rate(at(a, 0), at(a, 1));
            (c, x, oracle.abs())
        }
        "cr3bp_time_to_si" => {
            let (c, x) = time_to_si(at(a, 0), at(a, 1));
            (c, x, oracle.abs())
        }
        "cr3bp_time_from_si" => {
            let (c, x) = time_from_si(at(a, 0), at(a, 1));
            (c, x, oracle.abs())
        }
        "cr3bp_to_si" => {
            let (c, v) = to_si(&s, mu, t);
            (c, at(&v, idx(0)), oracle.abs())
        }
        "cr3bp_from_si" => {
            let (c, v) = from_si(&s, mu, t);
            (c, at(&v, idx(0)), oracle.abs())
        }
        name @ ("propagate_covariance" | "propagate_covariance_with_noise") => {
            let (c, m) = covariance(&s, name.ends_with("noise"), mu, t);
            (c, at(&m, 6 * idx(0) + idx(1)), scale)
        }
        _ => (-1, 0.0, 0.0), // an unknown name fails the status check
    }
}

#[test]
fn oracle_replay_through_c() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../tests/data/three_body.tsv");
    let text = fs::read_to_string(path).expect("data file");
    let mut rows = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let mut a: Vec<f64> = f
            .iter()
            .skip(2)
            .take(8)
            .filter_map(|s| s.parse().ok())
            .collect();
        a.resize(8, 0.0);
        let oracle: f64 = at(&f, 10).parse().expect("oracle");
        let scale: f64 = at(&f, 11).parse().expect("scale");
        let (code, got, bound) = evaluate(&f, &a, oracle, scale);
        assert_eq!(code, 0, "{line}");
        assert!(
            (got - oracle).abs() <= 64.0 * f64::EPSILON * bound,
            "{line}: {got}"
        );
        rows += 1;
    }
    assert!(rows > 500);
}

fn mass_ratio_detail(m1: f64, m2: f64) -> (i32, f64, RmOrbitErrorDetail) {
    let mut x = 7.0_f64;
    let mut d = RmOrbitErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    };
    // SAFETY: `x` and `d` are live aligned locals.
    let c = unsafe { rm_orbit_cr3bp_mass_ratio(m1, m2, &raw mut x, &raw mut d) };
    (c, x, d)
}

#[test]
fn invalid_inputs_name_the_argument() {
    // m2 > m1: argument 1 (position + 1 = 2), kind invalid_input; the output stays unchanged.
    let (c, x, _) = mass_ratio_detail(1.0, 2.0);
    assert_eq!(c, 1 + 256 * 2);
    assert_eq!(x, 7.0);
    // Null state pointer: null_pointer at argument 0.
    let mut m = RmOrbitMatrix6 { m: [0.0; 36] };
    // SAFETY: `m` is a live aligned local; the null input is the case under test.
    let c = unsafe { rm_orbit_state_transition_matrix(null(), 1.0, 1.0, &raw mut m, null_mut()) };
    assert_eq!(c, 4 + 256);
    // Position at a body.
    let r = [-EM, 0.0, 0.0];
    assert_eq!(jacobi(&r, &ZERO, EM).0 & 255, 1);
    // f32 twin.
    let mut y = 0.0_f32;
    // SAFETY: `y` is a live aligned local; the detail pointer is null.
    let c = unsafe { rm_orbit_cr3bp_mass_ratio_f32(1.0, 1.0, &raw mut y, null_mut()) };
    assert_eq!(c, 0);
    assert_eq!(y, 0.5);
}
