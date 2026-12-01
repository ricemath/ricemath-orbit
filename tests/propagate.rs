//! Replay and route P tests of the universal anomaly and Kepler propagation.

mod common;

use ricemath_orbit::propagate::{propagate, universal_anomaly};
use ricemath_orbit::vector::{cross, dot, norm};
use ricemath_orbit::{Error, State};

/// `(rows, error rows)` of `universal_anomaly` and `propagate`.
const COUNTS_F64: [(usize, usize); 2] = [(38, 17), (152, 26)];
const COUNTS_F32: [(usize, usize); 2] = [(38, 17), (152, 26)];

/// Route P: `mu = 1` and `r = [1, 0, 0]`.
const MU: f64 = 1.0;
const SPEEDS: [[f64; 3]; 4] = [
    [0.0, 1.0, 0.0],
    [0.3, 1.1, 0.2],
    [0.0, 1.414_213_562_373_095_1, 0.0],
    [0.5, 2.0, 0.1],
];

fn pick<T: Copy>(state: &State<T>, field: &str) -> Result<T, Error> {
    let [r_x, r_y, r_z] = state.r;
    let [v_x, v_y, v_z] = state.v;
    match field {
        "r_x" => Ok(r_x),
        "r_y" => Ok(r_y),
        "r_z" => Ok(r_z),
        "v_x" => Ok(v_x),
        "v_y" => Ok(v_y),
        "v_z" => Ok(v_z),
        _ => Err(Error::NoValue { reason: "field" }),
    }
}

fn at(v: [f64; 3], dt: f64) -> State<f64> {
    propagate(
        State {
            r: [1.0, 0.0, 0.0],
            v,
        },
        dt,
        MU,
    )
    .unwrap()
}

fn within(a: &State<f64>, b: &State<f64>, tol: f64) -> bool {
    let [a_x, a_y, a_z] = a.r;
    let [b_x, b_y, b_z] = b.r;
    let [a_vx, a_vy, a_vz] = a.v;
    let [b_vx, b_vy, b_vz] = b.v;
    (a_x - b_x).abs() <= tol
        && (a_y - b_y).abs() <= tol
        && (a_z - b_z).abs() <= tol
        && (a_vx - b_vx).abs() <= tol
        && (a_vy - b_vy).abs() <= tol
        && (a_vz - b_vz).abs() <= tol
}

fn same_bits(a: &State<f64>, b: &State<f64>) -> bool {
    let [a_x, a_y, a_z] = a.r;
    let [b_x, b_y, b_z] = b.r;
    let [a_vx, a_vy, a_vz] = a.v;
    let [b_vx, b_vy, b_vz] = b.v;
    a_x.to_bits() == b_x.to_bits()
        && a_y.to_bits() == b_y.to_bits()
        && a_z.to_bits() == b_z.to_bits()
        && a_vx.to_bits() == b_vx.to_bits()
        && a_vy.to_bits() == b_vy.to_bits()
        && a_vz.to_bits() == b_vz.to_bits()
}

/// Specific energy `v.v / 2 - mu / |r|`.
fn energy(s: &State<f64>) -> f64 {
    dot(s.v, s.v) * 0.5 - MU / norm(s.r)
}

/// Relative to `scale`, and absolute `1e-12` when the reference is a zero (a parabola).
fn close_rel(got: f64, reference: f64) -> bool {
    let scale = got.abs().max(reference.abs());
    let diff = (got - reference).abs();
    diff <= 1e-12 * scale || (diff <= 1e-12 && scale <= 1e-12)
}

fn ang_kept(got: [f64; 3], reference: [f64; 3]) -> bool {
    let scale = norm(got).max(norm(reference));
    let [g_x, g_y, g_z] = got;
    let [r_x, r_y, r_z] = reference;
    let tol = 1e-12 * scale;
    (g_x - r_x).abs() <= tol && (g_y - r_y).abs() <= tol && (g_z - r_z).abs() <= tol
}

#[test]
fn replay_f64() {
    let chi = common::replay::<f64, _>("universal_anomaly", |_, _, a| {
        universal_anomaly(a[0], a[1], a[2], a[3], a[4])
    })
    .unwrap();
    let prop = common::replay::<f64, _>("propagate", |_, f, a| {
        propagate(
            State {
                r: [a[0], a[1], a[2]],
                v: [a[3], a[4], a[5]],
            },
            a[6],
            a[7],
        )
        .and_then(|s| pick(&s, f))
    })
    .unwrap();
    assert_eq!(
        [(chi.rows, chi.error_rows), (prop.rows, prop.error_rows)],
        COUNTS_F64
    );
}

#[test]
fn replay_f32() {
    let chi = common::replay::<f32, _>("universal_anomaly", |_, _, a| {
        universal_anomaly(a[0], a[1], a[2], a[3], a[4])
    })
    .unwrap();
    let prop = common::replay::<f32, _>("propagate", |_, f, a| {
        propagate(
            State {
                r: [a[0], a[1], a[2]],
                v: [a[3], a[4], a[5]],
            },
            a[6],
            a[7],
        )
        .and_then(|s| pick(&s, f))
    })
    .unwrap();
    assert_eq!(
        [(chi.rows, chi.error_rows), (prop.rows, prop.error_rows)],
        COUNTS_F32
    );
}

/// Route P: `dt = 0` returns the same bits.
#[test]
fn dt_zero_is_the_same_bits() {
    for v in SPEEDS {
        let start = State {
            r: [1.0, 0.0, 0.0],
            v,
        };
        let out = at(v, 0.0);
        assert!(same_bits(&out, &start), "{v:?}");
    }
}

/// Route P: `dt = 2.5` and then `-2.5` returns the start within `1e-12` per part.
#[test]
fn forward_then_back() {
    for v in SPEEDS {
        let start = State {
            r: [1.0, 0.0, 0.0],
            v,
        };
        let mid = at(v, 2.5);
        let back = propagate(mid, -2.5, MU).unwrap();
        assert!(within(&back, &start, 1e-12), "{v:?} {back:?}");
    }
}

/// Route P: energy and angular momentum stay within `1e-12` relative.
#[test]
fn energy_and_angular_momentum() {
    for v in SPEEDS {
        let start = at(v, 0.0);
        let e0 = energy(&start);
        let h0 = cross(start.r, start.v);
        for dt in [0.1_f64, 7.0, -3.0] {
            let got = at(v, dt);
            assert!(close_rel(energy(&got), e0), "energy {v:?} dt={dt}");
            assert!(ang_kept(cross(got.r, got.v), h0), "h {v:?} dt={dt}");
        }
    }
}

/// Route P: a step of 1.5 and then 2.0 matches one step of 3.5 within `1e-11`.
#[test]
fn time_adds() {
    for v in SPEEDS {
        let split = propagate(at(v, 1.5), 2.0, MU).unwrap();
        let once = at(v, 3.5);
        assert!(within(&split, &once, 1e-11), "{v:?}");
    }
}

/// Route P: a zero position is `"r"`; `mu = 0` is `"mu"`.
#[test]
fn rejected_inputs() {
    let zero = State {
        r: [0.0, 0.0, 0.0],
        v: [0.0, 1.0, 0.0],
    };
    assert!(matches!(
        propagate(zero, 1.0, MU),
        Err(Error::InvalidInput { name: "r", .. })
    ));
    assert!(matches!(
        universal_anomaly(1.0, 0.0, 1.0, 1.0, 0.0),
        Err(Error::InvalidInput { name: "mu", .. })
    ));
}
