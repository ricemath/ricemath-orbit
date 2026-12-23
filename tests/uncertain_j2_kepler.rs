//! Given the `_u` forms of the `j2` and `kepler` functions, when they run, then the value has the
//! bits of the plain call and the gradient agrees with a central difference of the plain call.

use ricemath_orbit::j2::{
    apsidal_period, apsidal_period_propagate, apsidal_period_u, j2_rates, j2_rates_propagate,
    j2_rates_u, nodal_period, nodal_period_propagate, nodal_period_u, sun_synchronous_inclination,
    sun_synchronous_inclination_propagate, sun_synchronous_semi_major_axis,
    sun_synchronous_semi_major_axis_propagate,
};
use ricemath_orbit::kepler::{
    eccentric_from_mean, eccentric_from_mean_propagate, eccentric_from_mean_u,
    hyperbolic_from_mean, hyperbolic_from_mean_propagate, parabolic_mean_from_true,
    parabolic_mean_from_true_propagate, true_from_parabolic_mean,
    true_from_parabolic_mean_propagate,
};
use ricemath_orbit::uncertain::Measured;

/// Checks a gradient against central differences of a plain function.
fn check<const N: usize>(v: [f64; N], g: [f64; N], f: impl Fn([f64; N]) -> f64) {
    for k in 0..N {
        let h = 1e-6 * v[k].abs().max(1e-3);
        let (mut p, mut m) = (v, v);
        p[k] += h;
        m[k] -= h;
        let d = (f(p) - f(m)) / (2.0 * h);
        assert!(
            (d - g[k]).abs() <= 1e-5 * d.abs().max(g[k].abs()).max(1e-9),
            "slot {k}: {d} vs {}",
            g[k]
        );
    }
}

const S6: [f64; 6] = [0.01, 0.0, 0.0, 0.0, 0.0, 0.0];
const J2V: [f64; 6] = [1.3, 0.1, 0.5, 1.0, 1e-3, 0.7];

#[test]
fn j2_rates_gradients_match_differences() {
    let p = j2_rates_propagate(J2V, S6, None).unwrap();
    let f = |w: [f64; 6], k: usize| {
        let r = j2_rates(w[0], w[1], w[2], w[3], w[4], w[5]).unwrap();
        [r.raan_dot, r.argp_dot, r.mean_anomaly_dot][k]
    };
    check(J2V, p.raan_dot.gradient, |w| f(w, 0));
    check(J2V, p.argp_dot.gradient, |w| f(w, 1));
    check(J2V, p.mean_anomaly_dot.gradient, |w| f(w, 2));
    let r = j2_rates(1.3_f64, 0.1, 0.5, 1.0, 1e-3, 0.7).unwrap();
    assert_eq!(p.raan_dot.output.value.to_bits(), r.raan_dot.to_bits());
}

#[test]
fn periods_and_axis_gradients_match_differences() {
    let n = nodal_period_propagate(J2V, S6, None).unwrap();
    check(J2V, n.gradient, |w| {
        nodal_period(w[0], w[1], w[2], w[3], w[4], w[5]).unwrap()
    });
    let a = apsidal_period_propagate(J2V, S6, None).unwrap();
    check(J2V, a.gradient, |w| {
        apsidal_period(w[0], w[1], w[2], w[3], w[4], w[5]).unwrap()
    });
    let ss = [1.3, 0.1, -1e-4, 1.0, 1e-3, 0.7];
    let i = sun_synchronous_inclination_propagate(ss, S6, None).unwrap();
    check(ss, i.gradient, |w| {
        sun_synchronous_inclination(w[0], w[1], w[2], w[3], w[4], w[5]).unwrap()
    });
    let ax = [0.1, 2.0, 1e-3, 1.0, 1e-3, 1.0];
    let p = sun_synchronous_semi_major_axis_propagate(ax, S6, None).unwrap();
    check(ax, p.gradient, |w| {
        sun_synchronous_semi_major_axis(w[0], w[1], w[2], w[3], w[4], w[5]).unwrap()
    });
}

#[test]
fn kepler_gradients_match_differences() {
    for (m, e) in [(1.0, 0.5), (-2.5, 0.9), (7.0, 0.1), (0.3, 0.05)] {
        let p = eccentric_from_mean_propagate([m, e], [0.01, 0.01], None).unwrap();
        check([m, e], p.gradient, |w| {
            eccentric_from_mean(w[0], w[1]).unwrap()
        });
    }
    let p = hyperbolic_from_mean_propagate([1.0, 2.0], [0.01, 0.01], None).unwrap();
    check([1.0, 2.0], p.gradient, |w| {
        hyperbolic_from_mean(w[0], w[1]).unwrap()
    });
    let p = true_from_parabolic_mean_propagate([1.0], [0.01], None).unwrap();
    check([1.0], p.gradient, |w| {
        true_from_parabolic_mean(w[0]).unwrap()
    });
    let p = parabolic_mean_from_true_propagate([1.0], [0.01], None).unwrap();
    check([1.0], p.gradient, |w| {
        parabolic_mean_from_true(w[0]).unwrap()
    });
}

#[test]
fn exact_inputs_bits_warnings_and_matrix() {
    let m = Measured::exact(1.0_f64);
    let e = Measured::exact(0.5_f64);
    let r = eccentric_from_mean_u(m, e).unwrap();
    assert_eq!(r.std_dev, 0.0);
    assert_eq!(
        r.value.to_bits(),
        eccentric_from_mean(1.0_f64, 0.5).unwrap().to_bits()
    );
    // e within 2 std_dev of 1: the full result with a warning.
    let near = eccentric_from_mean_u(m, Measured::new(0.99, 0.01).unwrap()).unwrap();
    assert!(near.warning.is_some() && near.std_dev > 0.0);
    // A nominal e outside its range is an error, as in the plain call.
    assert!(eccentric_from_mean_u(m, Measured::exact(1.5)).is_err());
    assert!(Measured::new(1.0_f64, -1.0).is_err());
    let bad = [[1.0, 0.5], [0.4, 1.0]];
    assert!(eccentric_from_mean_propagate([1.0, 0.5], [0.1, 0.1], Some(&bad)).is_err());
}

#[test]
fn period_pole_is_unavailable_and_rates_fields_work() {
    // At the critical inclination argp_dot is 0.
    let ic = (2.0_f64 / 5.0_f64.sqrt()).asin();
    let x = Measured::exact;
    let i = Measured::new(ic, 0.01).unwrap();
    let t = apsidal_period_u(x(1.3), x(0.1), i, x(1.0), x(1e-3), x(0.7));
    assert!(t.is_err(), "a pole within 2 std_dev must be unavailable");
    let i = Measured::new(0.5, 0.01).unwrap();
    let r = j2_rates_u(x(1.3), x(0.1), i, x(1.0), x(1e-3), x(0.7)).unwrap();
    assert!(r.raan_dot.is_ok() && r.argp_dot.is_ok() && r.mean_anomaly_dot.is_ok());
    let n = nodal_period_u(x(1.3), x(0.1), x(0.5), x(1.0), x(1e-3), x(0.7)).unwrap();
    assert_eq!(n.std_dev, 0.0);
}
