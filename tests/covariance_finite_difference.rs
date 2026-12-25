//! Route X for the state transition matrix: central differences of the crate's own
//! `propagate` (float64, step 1e-6) agree with `state_transition_matrix` to about 1e-8.

use ricemath_orbit::{State, covariance::state_transition_matrix, propagate};

fn check(s: State<f64>, dt: f64, mu: f64) {
    let m = state_transition_matrix(s, dt, mu).unwrap();
    let h = 1e-6;
    let base = [s.r[0], s.r[1], s.r[2], s.v[0], s.v[1], s.v[2]];
    for j in 0..6 {
        let mk = |d: f64| {
            let mut b = base;
            b[j] += d;
            let o = propagate(
                State {
                    r: [b[0], b[1], b[2]],
                    v: [b[3], b[4], b[5]],
                },
                dt,
                mu,
            )
            .unwrap();
            [o.r[0], o.r[1], o.r[2], o.v[0], o.v[1], o.v[2]]
        };
        let (a, b) = (mk(h), mk(-h));
        for i in 0..6 {
            let fd = (a[i] - b[i]) / (2.0 * h);
            assert!(
                (m[i][j] - fd).abs() < 1e-6 * (1.0 + fd.abs()),
                "{i}{j} {} {fd}",
                m[i][j]
            );
        }
    }
}

#[test]
fn matches_central_differences() {
    check(
        State {
            r: [1.0, 0.0, 0.0],
            v: [0.0, 1.0, 0.0],
        },
        1.3,
        1.0,
    );
    check(
        State {
            r: [1.2, 0.1, -0.3],
            v: [-0.2, 0.7, 0.3],
        },
        4.1,
        1.0,
    );
    check(
        State {
            r: [1.0, 0.0, 0.0],
            v: [0.0, 1.5, 0.2],
        },
        2.5,
        1.0,
    );
    check(
        State {
            r: [1.1, 0.2, 0.1],
            v: [0.1, 0.6, -0.1],
        },
        -3.0,
        1.0,
    );
}
