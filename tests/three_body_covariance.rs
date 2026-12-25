//! Three-body and covariance functions: oracle replay (route O, `tests/data/three_body.tsv`,
//! made by `tools/oracle/gen_three_body.py`), checks of the task text, properties (route P),
//! invalid inputs and a Monte Carlo comparison for the covariance.

use std::fs;
use std::path::PathBuf;

use ricemath_orbit::covariance::{
    Matrix6, propagate_covariance, propagate_covariance_with_noise, state_transition_matrix,
};
use ricemath_orbit::three_body::{
    cr3bp_acceleration, cr3bp_angular_rate, cr3bp_from_si, cr3bp_mass_ratio, cr3bp_time_from_si,
    cr3bp_time_to_si, cr3bp_to_si, jacobi_constant, lagrange_points,
};
use ricemath_orbit::{Error, State, propagate};

const EARTH_MOON: f64 = 0.012_150_585_609_624_04;

fn name_of(e: &Error) -> &'static str {
    match e {
        Error::InvalidInput { name, .. } => name,
        _ => "other",
    }
}

#[test]
fn oracle_replay() {
    let path: PathBuf = [
        env!("CARGO_MANIFEST_DIR"),
        "tests",
        "data",
        "three_body.tsv",
    ]
    .iter()
    .collect();
    let text = fs::read_to_string(path).unwrap();
    let mut worst = 0.0_f64;
    let mut rows = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let a: Vec<f64> = f[2..10].iter().filter_map(|s| s.parse().ok()).collect();
        let oracle: f64 = f[10].parse().unwrap();
        let scale: f64 = f[11].parse().unwrap();
        let idx = |i: usize| usize::from(f[1].as_bytes()[i] - b'0');
        let state = |a: &[f64]| State {
            r: [a[0], a[1], a[2]],
            v: [a[3], a[4], a[5]],
        };
        let (got, bound_scale) = match f[0] {
            "lagrange_points" => {
                let p = lagrange_points(a[0]).unwrap();
                let pts = [p.l1, p.l2, p.l3, p.l4, p.l5];
                (pts[idx(1) - 1][0], oracle.abs().max(1.0))
            }
            "jacobi_constant" if f[1].starts_with('L') => {
                let p = lagrange_points(a[0]).unwrap();
                let pts = [p.l1, p.l2, p.l3, p.l4, p.l5];
                (
                    jacobi_constant(pts[idx(1) - 1], [0.0; 3], a[0]).unwrap(),
                    oracle.abs().max(1.0),
                )
            }
            "jacobi_constant" => (
                jacobi_constant([a[0], a[1], a[2]], [a[3], a[4], a[5]], a[6]).unwrap(),
                oracle.abs().max(1.0),
            ),
            "cr3bp_acceleration" => (
                cr3bp_acceleration([a[0], a[1], a[2]], [a[3], a[4], a[5]], a[6]).unwrap()[idx(0)],
                oracle.abs().max(1.0),
            ),
            "state_transition_matrix" => {
                let m = state_transition_matrix(state(&a), a[6], a[7]).unwrap();
                (m[idx(0)][idx(1)], scale)
            }
            "cr3bp_mass_ratio" => (cr3bp_mass_ratio(a[0], a[1]).unwrap(), oracle.abs()),
            "cr3bp_angular_rate" => (cr3bp_angular_rate(a[0], a[1]).unwrap(), oracle.abs()),
            "cr3bp_to_si" | "cr3bp_from_si" => {
                let s = State {
                    r: [a[0], a[1], a[2]],
                    v: [a[3], a[4], a[5]],
                };
                let o = if f[0] == "cr3bp_to_si" {
                    cr3bp_to_si(s, a[6], a[7])
                } else {
                    cr3bp_from_si(s, a[6], a[7])
                }
                .unwrap();
                (
                    [o.r[0], o.r[1], o.r[2], o.v[0], o.v[1], o.v[2]][idx(0)],
                    oracle.abs(),
                )
            }
            "cr3bp_time_to_si" => (cr3bp_time_to_si(a[0], a[1]).unwrap(), oracle.abs()),
            "cr3bp_time_from_si" => (cr3bp_time_from_si(a[0], a[1]).unwrap(), oracle.abs()),
            "propagate_covariance" | "propagate_covariance_with_noise" => {
                let mut p = [[0.0; 6]; 6];
                for (i, d) in [1e-6, 2e-6, 1.5e-6, 1e-12, 3e-12, 2e-12].iter().enumerate() {
                    p[i][i] = *d;
                }
                p[0][3] = 3e-10;
                p[3][0] = 3e-10;
                p[1][4] = -5e-10;
                p[4][1] = -5e-10;
                let c = if f[0] == "propagate_covariance" {
                    propagate_covariance(state(&a), p, a[6], a[7]).unwrap()
                } else {
                    propagate_covariance_with_noise(state(&a), p, p, a[6], a[7]).unwrap()
                };
                (c[idx(0)][idx(1)], scale)
            }
            other => panic!("unknown function {other}"),
        };
        let ratio = (got - oracle).abs() / (f64::EPSILON * bound_scale);
        worst = worst.max(ratio);
        assert!(
            ratio <= 64.0,
            "{} {} got {got} oracle {oracle} ratio {ratio}",
            f[0],
            f[1]
        );
        rows += 1;
    }
    assert!(rows > 500);
    println!("worst error in eps * scale: {worst}");
}

#[test]
fn task_text_check_values() {
    let p = lagrange_points(EARTH_MOON).unwrap();
    let near = |a: f64, b: f64| assert!((a - b).abs() <= 1e-11, "{a} {b}");
    near(p.l1[0], 0.836_915_125_772_357);
    near(p.l2[0], 1.155_682_165_444_88);
    near(p.l3[0], -1.005_062_645_810_28);
    let c = |q: [f64; 3]| jacobi_constant(q, [0.0; 3], EARTH_MOON).unwrap();
    near(c(p.l1), 3.188_341_117_75);
    near(c(p.l2), 3.172_160_460_97);
    near(c(p.l3), 3.012_147_150_68);
    near(c(p.l4), 2.987_997_051_121);
    near(c(p.l5), 2.987_997_051_121);
    assert_eq!(p.l4[0].to_bits(), (0.5 - EARTH_MOON).to_bits());
    // The acceleration is zero at each point.
    for q in [p.l1, p.l2, p.l3, p.l4, p.l5] {
        let a = cr3bp_acceleration(q, [0.0; 3], EARTH_MOON).unwrap();
        assert!(a.iter().all(|x| x.abs() < 1e-13), "{a:?}");
    }
}

#[test]
fn small_mass_ratio_keeps_digits() {
    let m = 3e-6_f64;
    let p = lagrange_points(m).unwrap();
    let a = cr3bp_acceleration(p.l1, [0.0; 3], m).unwrap();
    assert!(a[0].abs() < 1e-9);
    // The distance of L1 from body 2 is about (m / 3)^(1/3).
    let g = 1.0 - m - p.l1[0];
    assert!((g / (m / 3.0).cbrt() - 1.0).abs() < 0.05);
}

#[test]
fn jacobi_is_constant_along_a_short_path() {
    let m = EARTH_MOON;
    let (mut r, mut v) = ([0.5_f64, 0.3, 0.1], [0.2_f64, -0.1, 0.05]);
    let c0 = jacobi_constant(r, v, m).unwrap();
    let h = 1e-4;
    for _ in 0..2000 {
        // Classical fourth-order Runge-Kutta step.
        let f = |r: [f64; 3], v: [f64; 3]| (v, cr3bp_acceleration(r, v, m).unwrap());
        let add =
            |a: [f64; 3], b: [f64; 3], s: f64| [a[0] + s * b[0], a[1] + s * b[1], a[2] + s * b[2]];
        let (k1r, k1v) = f(r, v);
        let (k2r, k2v) = f(add(r, k1r, h / 2.0), add(v, k1v, h / 2.0));
        let (k3r, k3v) = f(add(r, k2r, h / 2.0), add(v, k2v, h / 2.0));
        let (k4r, k4v) = f(add(r, k3r, h), add(v, k3v, h));
        for i in 0..3 {
            r[i] += h / 6.0 * (k1r[i] + 2.0 * k2r[i] + 2.0 * k3r[i] + k4r[i]);
            v[i] += h / 6.0 * (k1v[i] + 2.0 * k2v[i] + 2.0 * k3v[i] + k4v[i]);
        }
    }
    let c1 = jacobi_constant(r, v, m).unwrap();
    assert!((c1 - c0).abs() < 1e-9, "{c0} {c1}");
}

#[test]
fn mass_ratio_and_unit_changes() {
    assert_eq!(cr3bp_mass_ratio(1.0_f64, 1.0).unwrap(), 0.5);
    let n = cr3bp_angular_rate(3.986e14_f64 + 4.9e12, 3.844e8).unwrap();
    assert!((n - 2.665e-6).abs() < 1e-8);
    let s = State {
        r: [0.2_f64, -0.3, 0.1],
        v: [0.4, 0.5, -0.6],
    };
    let si = cr3bp_to_si(s, 3.844e8, n).unwrap();
    let back = cr3bp_from_si(si, 3.844e8, n).unwrap();
    for i in 0..3 {
        assert!((back.r[i] - s.r[i]).abs() < 1e-15 && (back.v[i] - s.v[i]).abs() < 1e-15);
    }
    let t = cr3bp_time_to_si(2.0_f64, n).unwrap();
    assert!((cr3bp_time_from_si(t, n).unwrap() - 2.0).abs() < 1e-15);
}

#[test]
fn invalid_inputs_name_the_argument() {
    let r = [0.2, 0.1, 0.0];
    let z = [0.0; 3];
    let m = 0.1;
    let nan = f64::NAN;
    assert_eq!(name_of(&cr3bp_mass_ratio(0.0, 1.0).unwrap_err()), "m1");
    assert_eq!(name_of(&cr3bp_mass_ratio(1.0, -1.0).unwrap_err()), "m2");
    assert_eq!(name_of(&cr3bp_mass_ratio(1.0, 2.0).unwrap_err()), "m2");
    for bad in [0.0, -0.1, 0.51, nan, f64::INFINITY] {
        assert_eq!(name_of(&lagrange_points(bad).unwrap_err()), "m");
        assert_eq!(name_of(&jacobi_constant(r, z, bad).unwrap_err()), "m");
        assert_eq!(name_of(&cr3bp_acceleration(r, z, bad).unwrap_err()), "m");
    }
    assert_eq!(
        name_of(&jacobi_constant([nan, 0.0, 0.0], z, m).unwrap_err()),
        "r"
    );
    assert_eq!(
        name_of(&jacobi_constant(r, [0.0, nan, 0.0], m).unwrap_err()),
        "v"
    );
    // A position at a body.
    assert_eq!(
        name_of(&jacobi_constant([-m, 0.0, 0.0], z, m).unwrap_err()),
        "r"
    );
    assert_eq!(
        name_of(&cr3bp_acceleration([0.5, 0.0, 0.0], z, 0.5).unwrap_err()),
        "r"
    );
    let s = State { r, v: z };
    assert_eq!(name_of(&cr3bp_to_si(s, 0.0, 1.0).unwrap_err()), "a");
    assert_eq!(name_of(&cr3bp_to_si(s, 1.0, -1.0).unwrap_err()), "n");
    assert_eq!(name_of(&cr3bp_from_si(s, nan, 1.0).unwrap_err()), "a");
    assert_eq!(
        name_of(&cr3bp_angular_rate(0.0, 1.0).unwrap_err()),
        "mu_total"
    );
    assert_eq!(name_of(&cr3bp_angular_rate(1.0, 0.0).unwrap_err()), "a");
    assert_eq!(name_of(&cr3bp_time_to_si(nan, 1.0).unwrap_err()), "t");
    assert_eq!(name_of(&cr3bp_time_from_si(1.0, 0.0).unwrap_err()), "n");
}

fn elliptic() -> State<f64> {
    State {
        r: [1.2, 0.1, -0.3],
        v: [-0.2, 0.7, 0.3],
    }
}

fn matmul(a: &Matrix6<f64>, b: &Matrix6<f64>) -> Matrix6<f64> {
    let mut c = [[0.0; 6]; 6];
    for i in 0..6 {
        for j in 0..6 {
            c[i][j] = (0..6).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    c
}

fn det(m: &Matrix6<f64>) -> f64 {
    // Gaussian elimination with partial pivoting.
    let mut a = *m;
    let mut d = 1.0;
    for c in 0..6 {
        let p = (c..6)
            .max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs()))
            .unwrap();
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
fn matrix_determinant_inverse_and_identity() {
    let s = elliptic();
    let dt = 4.1;
    let m = state_transition_matrix(s, dt, 1.0).unwrap();
    assert!((det(&m) - 1.0).abs() < 1e-10);
    let end = propagate(s, dt, 1.0).unwrap();
    let back = state_transition_matrix(end, -dt, 1.0).unwrap();
    let id = matmul(&back, &m);
    for (i, row) in id.iter().enumerate() {
        for (j, x) in row.iter().enumerate() {
            let want = if i == j { 1.0 } else { 0.0 };
            assert!((x - want).abs() < 1e-10, "{i} {j} {x}");
        }
    }
    let m0 = state_transition_matrix(s, 0.0, 1.0).unwrap();
    for (i, row) in m0.iter().enumerate() {
        for (j, x) in row.iter().enumerate() {
            assert_eq!(x.to_bits(), if i == j { 1.0_f64 } else { 0.0 }.to_bits());
        }
    }
    // f32 works through the type parameter.
    let s32 = State {
        r: [1.0_f32, 0.0, 0.0],
        v: [0.0, 1.0, 0.0],
    };
    let m32 = state_transition_matrix(s32, 1.0, 1.0).unwrap();
    assert!(m32.iter().flatten().all(|x| x.is_finite()));
}

#[test]
fn covariance_errors_and_symmetry() {
    let s = elliptic();
    let mut p = [[0.0; 6]; 6];
    for (i, row) in p.iter_mut().enumerate() {
        row[i] = 1e-6 * f64::from(u16::try_from(i + 1).unwrap());
    }
    p[0][4] = 2e-7;
    p[4][0] = 2e-7;
    let c = propagate_covariance(s, p, 3.0, 1.0).unwrap();
    for i in 0..6 {
        assert!(c[i][i] >= 0.0);
        for j in 0..6 {
            assert_eq!(c[i][j].to_bits(), c[j][i].to_bits());
        }
    }
    let q = propagate_covariance_with_noise(s, p, p, 3.0, 1.0).unwrap();
    for i in 0..6 {
        assert!((q[i][i] - c[i][i] - p[i][i]).abs() <= 1e-15 * q[i][i].abs());
    }
    let mut asym = p;
    asym[0][4] = 3e-7;
    assert_eq!(
        name_of(&propagate_covariance(s, asym, 3.0, 1.0).unwrap_err()),
        "cov"
    );
    let mut neg = p;
    neg[2][2] = -1.0;
    assert_eq!(
        name_of(&propagate_covariance(s, neg, 3.0, 1.0).unwrap_err()),
        "cov"
    );
    assert_eq!(
        name_of(&propagate_covariance_with_noise(s, p, neg, 3.0, 1.0).unwrap_err()),
        "noise"
    );
    let zero = State {
        r: [0.0; 3],
        v: [0.0, 1.0, 0.0],
    };
    assert_eq!(
        name_of(&state_transition_matrix(zero, 1.0, 1.0).unwrap_err()),
        "r"
    );
    let badv = State {
        r: [1.0, 0.0, 0.0],
        v: [f64::NAN, 1.0, 0.0],
    };
    assert_eq!(
        name_of(&state_transition_matrix(badv, 1.0, 1.0).unwrap_err()),
        "v"
    );
    assert_eq!(
        name_of(&state_transition_matrix(s, f64::NAN, 1.0).unwrap_err()),
        "dt"
    );
    assert_eq!(
        name_of(&state_transition_matrix(s, 1.0, 0.0).unwrap_err()),
        "mu"
    );
}

struct Lcg(u64);

impl Lcg {
    fn uniform(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (f64::from(u32::try_from(self.0 >> 32).unwrap()) * 2_097_152.0
            + f64::from(u32::try_from((self.0 >> 11) & 0x1F_FFFF).unwrap())
            + 0.5)
            / 9_007_199_254_740_992.0
    }
    fn normal(&mut self) -> f64 {
        let (u, v) = (self.uniform(), self.uniform());
        (-2.0 * u.ln()).sqrt() * (core::f64::consts::TAU * v).cos()
    }
}

/// Monte Carlo against `M P M^T` on a circular orbit, `orbits` revolutions.
fn monte_carlo(orbits: f64) {
    let s = State {
        r: [1.0, 0.0, 0.0],
        v: [0.0, 1.0, 0.0],
    };
    let sigma = [1e-6, 1e-6, 1e-6, 1e-6, 1e-6, 1e-6];
    let mut p = [[0.0; 6]; 6];
    for i in 0..6 {
        p[i][i] = sigma[i] * sigma[i];
    }
    let dt = orbits * core::f64::consts::TAU;
    let c = propagate_covariance(s, p, dt, 1.0).unwrap();
    let end = propagate(s, dt, 1.0).unwrap();
    let n = 20_000;
    let mut rng = Lcg(12345);
    let mut sum = [[0.0; 6]; 6];
    for _ in 0..n {
        let st = State {
            r: [
                s.r[0] + sigma[0] * rng.normal(),
                s.r[1] + sigma[1] * rng.normal(),
                s.r[2] + sigma[2] * rng.normal(),
            ],
            v: [
                s.v[0] + sigma[3] * rng.normal(),
                s.v[1] + sigma[4] * rng.normal(),
                s.v[2] + sigma[5] * rng.normal(),
            ],
        };
        let o = propagate(st, dt, 1.0).unwrap();
        let d = [
            o.r[0] - end.r[0],
            o.r[1] - end.r[1],
            o.r[2] - end.r[2],
            o.v[0] - end.v[0],
            o.v[1] - end.v[1],
            o.v[2] - end.v[2],
        ];
        for i in 0..6 {
            for j in 0..6 {
                sum[i][j] += d[i] * d[j] / f64::from(n);
            }
        }
    }
    for i in 0..6 {
        let rel = (sum[i][i] - c[i][i]).abs() / c[i][i];
        assert!(
            rel < 0.06,
            "orbits {orbits} diagonal {i}: mc {} first order {} rel {rel}",
            sum[i][i],
            c[i][i]
        );
    }
    let (i, j) = (0, 1);
    let corr_mc = sum[i][j] / (sum[i][i] * sum[j][j]).sqrt();
    let corr = c[i][j] / (c[i][i] * c[j][j]).sqrt();
    assert!((corr_mc - corr).abs() < 0.06, "{corr_mc} {corr}");
}

#[test]
fn monte_carlo_one_orbit() {
    monte_carlo(1.0);
}

#[test]
fn monte_carlo_ten_orbits() {
    monte_carlo(10.0);
}
