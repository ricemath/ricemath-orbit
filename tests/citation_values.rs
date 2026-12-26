//! Checks of the starting equations that the derivations in `docs/methods/` use.
//! Each test takes one input and compares the code with the equation of the derivation.

use ricemath_orbit::Classical;
use ricemath_orbit::anomaly::{eccentric_from_true, true_from_eccentric, true_from_hyperbolic};
use ricemath_orbit::classical::{classical_to_delaunay, classical_to_state, state_to_classical};
use ricemath_orbit::covariance::state_transition_matrix;
use ricemath_orbit::equinoctial::{classical_to_equinoctial, equinoctial_to_state};
use ricemath_orbit::j2::j2_rates;
use ricemath_orbit::kepler::{eccentric_from_mean, hyperbolic_from_mean};
use ricemath_orbit::low_thrust::edelbaum_delta_v;
use ricemath_orbit::maneuver::{bielliptic, departure_delta_v};
use ricemath_orbit::relative::{cw_state_transition, hill_drift_per_orbit};
use ricemath_orbit::three_body::{cr3bp_acceleration, jacobi_constant, lagrange_points};
use ricemath_orbit::vector::{cross, dot, norm};

const MU: f64 = 398_600.441_8;

fn near(a: f64, b: f64, tol: f64) {
    assert!(
        (a - b).abs() <= tol * (1.0 + b.abs()),
        "{a} differs from {b}"
    );
}

fn sample() -> Classical<f64> {
    Classical {
        p: 9_000.0,
        e: 0.3,
        i: 0.9,
        raan: 0.7,
        argp: 1.1,
        nu: 2.0,
    }
}

#[test]
fn half_angle_relation_of_the_ellipse_and_the_hyperbola() {
    let e = 0.6_f64;
    let big_e = 1.3_f64;
    let nu = true_from_eccentric(big_e, e).unwrap();
    near(
        (nu / 2.0).tan(),
        ((1.0 + e) / (1.0 - e)).sqrt() * (big_e / 2.0).tan(),
        1e-13,
    );
    near(eccentric_from_true(nu, e).unwrap(), big_e, 1e-13);
    let e = 1.7_f64;
    let h = 0.8_f64;
    let nu = true_from_hyperbolic(h, e).unwrap();
    near(
        (nu / 2.0).tan(),
        ((e + 1.0) / (e - 1.0)).sqrt() * (h / 2.0).tanh(),
        1e-13,
    );
}

#[test]
fn state_from_elements_keeps_the_two_body_constants() {
    let c = sample();
    let s = classical_to_state(c, MU).unwrap();
    let h = cross(s.r, s.v);
    near(dot(h, h) / MU, c.p, 1e-12);
    let vxh = cross(s.v, h);
    let r = norm(s.r);
    let ev = [
        vxh[0] / MU - s.r[0] / r,
        vxh[1] / MU - s.r[1] / r,
        vxh[2] / MU - s.r[2] / r,
    ];
    near(norm(ev), c.e, 1e-12);
    near(r, c.p / (1.0 + c.e * c.nu.cos()), 1e-12);
    let back = state_to_classical(s, MU).unwrap();
    near(back.p, c.p, 1e-12);
    near(back.e, c.e, 1e-12);
    near(back.i, c.i, 1e-12);
    near(back.raan, c.raan, 1e-12);
    near(back.argp, c.argp, 1e-12);
    near(back.nu, c.nu, 1e-12);
}

#[test]
fn delaunay_actions_follow_the_definition() {
    let c = sample();
    let d = classical_to_delaunay(c, MU).unwrap();
    let a = c.p / (1.0 - c.e * c.e);
    near(d.big_l, (MU * a).sqrt(), 1e-13);
    near(d.big_g, (MU * c.p).sqrt(), 1e-13);
    near(d.big_h, d.big_g * c.i.cos(), 1e-13);
}

#[test]
fn equinoctial_state_matches_the_classical_state() {
    let c = sample();
    let q = classical_to_equinoctial(c).unwrap();
    near(q.f, c.e * (c.argp + c.raan).cos(), 1e-13);
    near(q.k, (c.i / 2.0).tan() * c.raan.sin(), 1e-13);
    let a = equinoctial_to_state(q, MU).unwrap();
    let b = classical_to_state(c, MU).unwrap();
    for (x, y) in a.r.iter().zip(b.r.iter()).chain(a.v.iter().zip(b.v.iter())) {
        near(*x, *y, 1e-11);
    }
}

#[test]
fn kepler_equations_hold_at_the_root() {
    let e = 0.7_f64;
    let m = 2.4_f64;
    let big_e = eccentric_from_mean(m, e).unwrap();
    near(big_e - e * big_e.sin(), m, 1e-13);
    let e = 2.2_f64;
    let h = hyperbolic_from_mean(1.9, e).unwrap();
    near(e * h.sinh() - h, 1.9, 1e-12);
}

#[test]
fn energy_equation_gives_the_burns() {
    let (r1, rb, r2) = (7_000.0_f64, 40_000.0_f64, 20_000.0_f64);
    let b = bielliptic(r1, rb, r2, MU).unwrap();
    let a1 = f64::midpoint(r1, rb);
    let v_circle = (MU / r1).sqrt();
    let v_ellipse = (MU * (2.0 / r1 - 1.0 / a1)).sqrt();
    near(b.dv1, v_ellipse - v_circle, 1e-12);
    let (r, vinf) = (7_000.0_f64, 3.0_f64);
    let dv = departure_delta_v(r, vinf, MU).unwrap();
    near(
        dv,
        (vinf * vinf + 2.0 * MU / r).sqrt() - (MU / r).sqrt(),
        1e-12,
    );
}

#[test]
fn transition_matrix_is_symplectic() {
    let s = classical_to_state(sample(), MU).unwrap();
    let m = state_transition_matrix(s, 1_500.0, MU).unwrap();
    // M^T J M = J with J = [[0, I], [-I, 0]]: the entry (a, b) is the sum over rows.
    let j = |p: usize, q: usize| -> f64 {
        if q == p + 3 && p < 3 {
            1.0
        } else if p == q + 3 && q < 3 {
            -1.0
        } else {
            0.0
        }
    };
    for a in 0..6 {
        for b in 0..6 {
            let mut sum = 0.0;
            for p in 0..6 {
                for q in 0..6 {
                    sum += m[p][a] * j(p, q) * m[q][b];
                }
            }
            assert!((sum - j(a, b)).abs() < 1e-8, "entry {a} {b}: {sum}");
        }
    }
}

#[test]
fn clohessy_wiltshire_rows_and_drift() {
    let (n, t) = (0.001_f64, 700.0_f64);
    let m = cw_state_transition(n, t).unwrap();
    let (c, s) = ((n * t).cos(), (n * t).sin());
    near(m[0][0], 4.0 - 3.0 * c, 1e-13);
    near(m[0][3], s / n, 1e-13);
    near(m[0][4], 2.0 * (1.0 - c) / n, 1e-13);
    near(m[1][0], 6.0 * (s - n * t), 1e-13);
    near(m[1][4], (4.0 * s - 3.0 * n * t) / n, 1e-13);
    near(
        hill_drift_per_orbit(2.0).unwrap(),
        -3.0 * core::f64::consts::PI * 2.0,
        1e-14,
    );
}

#[test]
fn jacobi_constant_changes_along_the_motion_like_the_derivation() {
    let (r, v, m) = ([0.3_f64, 0.2, 0.1], [0.1_f64, -0.2, 0.05], 0.012_f64);
    let a = cr3bp_acceleration(r, v, m).unwrap();
    // dC/dt = 2 grad U . v - 2 v . a = 0, and v . a = grad U . v. The central
    // difference of C along the displacement v gives 2 grad U . v.
    let h = 1e-6;
    let plus = [r[0] + h * v[0], r[1] + h * v[1], r[2] + h * v[2]];
    let minus = [r[0] - h * v[0], r[1] - h * v[1], r[2] - h * v[2]];
    let cp = jacobi_constant(plus, v, m).unwrap();
    let cm = jacobi_constant(minus, v, m).unwrap();
    near((cp - cm) / (2.0 * h), 2.0 * dot(v, a), 1e-6);
    let l = lagrange_points(m).unwrap();
    near(l.l4[0], 0.5 - m, 1e-14);
    near(l.l4[1], 3.0_f64.sqrt() / 2.0, 1e-14);
}

#[test]
fn edelbaum_uses_the_law_of_cosines() {
    let (v0, vf, di) = (7.5_f64, 3.1_f64, 0.4_f64);
    let law =
        (v0 * v0 + vf * vf - 2.0 * v0 * vf * (core::f64::consts::FRAC_PI_2 * di).cos()).sqrt();
    near(edelbaum_delta_v(v0, vf, di).unwrap(), law, 1e-13);
}

#[test]
fn secular_node_rate_is_minus_k_cos_i() {
    let (a, e, i, j2, req) = (
        7_000.0_f64,
        0.01_f64,
        1.7_f64,
        1.082_63e-3_f64,
        6_378.137_f64,
    );
    let rates = j2_rates(a, e, i, MU, j2, req).unwrap();
    let n = (MU / (a * a * a)).sqrt();
    let p = a * (1.0 - e * e);
    let k = 1.5 * n * j2 * (req / p) * (req / p);
    near(rates.raan_dot, -k * i.cos(), 1e-13);
    near(
        rates.argp_dot,
        k * (5.0 * i.cos() * i.cos() - 1.0) / 2.0,
        1e-13,
    );
}

#[test]
fn lagrange_points_are_equilibria() {
    let m = 0.0121_f64;
    let l = lagrange_points(m).unwrap();
    for point in [l.l1, l.l2, l.l3, l.l4, l.l5] {
        let a = cr3bp_acceleration(point, [0.0; 3], m).unwrap();
        assert!(norm(a) < 1e-9, "acceleration {a:?}");
    }
}
