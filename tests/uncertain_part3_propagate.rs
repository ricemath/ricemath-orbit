//! Tests of the `_u` and `_propagate` forms of `universal_anomaly` and `propagate_j2_secular`.
//! A central difference of the plain function checks each gradient.

use ricemath_orbit::Classical;
use ricemath_orbit::propagate::{
    propagate_j2_secular, propagate_j2_secular_propagate, propagate_j2_secular_u,
    universal_anomaly, universal_anomaly_propagate, universal_anomaly_u,
};
use ricemath_orbit::uncertain::{Measured, UncertainError};

fn check_gradient<const N: usize>(f: &dyn Fn([f64; N]) -> f64, x: [f64; N], g: [f64; N], rel: f64) {
    for (k, gk) in g.iter().enumerate() {
        let h = 1e-6 * (1.0 + x[k].abs());
        let (mut a, mut b) = (x, x);
        a[k] += h;
        b[k] -= h;
        let d = (f(a) - f(b)) / (2.0 * h);
        let scale = d.abs().max(gk.abs()).max(1e-300);
        assert!(
            (d - *gk).abs() <= rel * scale + 1e-9 * (d - *gk).abs().min(1.0) * 0.0 + 1e-12,
            "input {k}: finite difference {d}, gradient {}",
            *gk
        );
    }
}

#[test]
fn universal_anomaly_uses_the_implicit_derivative() {
    // Elliptic, parabolic-like and hyperbolic cases.
    for alpha in [1.0_f64, 0.0, -0.4] {
        let x = [1.0_f64, 0.3, alpha, 0.7, 1.0];
        let f = |v: [f64; 5]| universal_anomaly(v[0], v[1], v[2], v[3], v[4]).unwrap();
        let p = universal_anomaly_propagate(x, [0.01; 5], None).unwrap();
        assert_eq!(p.output.value.to_bits(), f(x).to_bits());
        check_gradient(&f, x, p.gradient, 1e-6);
    }
    let m = [1.0_f64, 0.3, 1.0, 0.7, 1.0].map(|v| Measured::new(v, 0.01).unwrap());
    let u = universal_anomaly_u(m[0], m[1], m[2], m[3], m[4]).unwrap();
    let p = universal_anomaly_propagate([1.0_f64, 0.3, 1.0, 0.7, 1.0], [0.01; 5], None).unwrap();
    assert_eq!(u.std_dev.to_bits(), p.output.std_dev.to_bits());
    // dt = 0 is the plain early return; the slope is sqrt(mu) / r0.
    let p = universal_anomaly_propagate(
        [2.0_f64, 0.3, 1.0, 0.0, 4.0],
        [0.0, 0.0, 0.0, 0.1, 0.0],
        None,
    )
    .unwrap();
    assert_eq!(p.output.value, 0.0);
    assert!((p.gradient[3] - 1.0).abs() < 1e-12);
    let exact = [1.0_f64, 0.3, 1.0, 0.7, 1.0].map(Measured::exact);
    assert_eq!(
        universal_anomaly_u(exact[0], exact[1], exact[2], exact[3], exact[4])
            .unwrap()
            .std_dev,
        0.0
    );
    let bad = universal_anomaly_propagate(
        [1.0_f64, 0.3, 1.0, 0.7, 1.0],
        [0.0, 0.0, 0.0, -1.0, 0.0],
        None,
    );
    assert!(bad.unwrap_err().to_string().contains("dt"));
}

#[test]
fn j2_secular_matches_plain_and_differences() {
    let x = [
        1.2e7_f64, 0.1, 0.9, 0.5, 0.3, 0.4, 3600.0, 3.986e14, 1.08e-3, 6.378e6,
    ];
    let mut s = [0.0; 10];
    s[0] = 1.0e3;
    s[1] = 1e-3;
    s[5] = 1e-3;
    s[6] = 1.0;
    let plain = |v: [f64; 10]| {
        propagate_j2_secular(
            Classical {
                p: v[0],
                e: v[1],
                i: v[2],
                raan: v[3],
                argp: v[4],
                nu: v[5],
            },
            v[6],
            v[7],
            v[8],
            v[9],
        )
        .unwrap()
    };
    let p = propagate_j2_secular_propagate(x, s, None).unwrap();
    let pl = plain(x);
    let outs = [
        (p.p, pl.p, 0),
        (p.e, pl.e, 1),
        (p.i, pl.i, 2),
        (p.raan, pl.raan, 3),
        (p.argp, pl.argp, 4),
        (p.nu, pl.nu, 5),
    ];
    for (o, v, which) in outs {
        let o = o.unwrap();
        assert_eq!(o.output.value.to_bits(), v.to_bits());
        let f = move |q: [f64; 10]| {
            let r = plain(q);
            [r.p, r.e, r.i, r.raan, r.argp, r.nu][which]
        };
        // The step of the difference is relative: a loose bound for the large inputs.
        check_gradient(&f, x, o.gradient, 1e-4);
    }
    let m = x.map(Measured::exact);
    let u =
        propagate_j2_secular_u(m[0], m[1], m[2], m[3], m[4], m[5], m[6], m[7], m[8], m[9]).unwrap();
    assert_eq!(u.nu.unwrap().std_dev, 0.0);
}

#[test]
fn j2_secular_wrap_is_a_jump_for_that_output_only() {
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    // raan = 0.0 after a zero step sits on the wrap: only raan is unavailable.
    let r = propagate_j2_secular_u(
        m(1.2e7, 0.0),
        m(0.1, 0.0),
        m(0.9, 0.0),
        m(0.001, 0.01),
        m(0.3, 0.0),
        m(0.4, 0.0),
        m(0.0, 0.0),
        m(3.986e14, 0.0),
        m(1.08e-3, 0.0),
        m(6.378e6, 0.0),
    )
    .unwrap();
    assert!(r.raan.is_err());
    assert!(r.argp.is_ok() && r.nu.is_ok());
    // e near 1: warning, not a failure.
    let r = propagate_j2_secular_u(
        m(1.2e7, 0.0),
        m(0.99, 0.01),
        m(0.9, 0.0),
        m(0.5, 0.0),
        m(0.3, 0.0),
        m(0.4, 0.0),
        m(3600.0, 0.0),
        m(3.986e14, 0.0),
        m(1.08e-3, 0.0),
        m(6.378e6, 0.0),
    )
    .unwrap();
    assert!(r.nu.unwrap().warning.is_some());
    let bad = universal_anomaly_propagate(
        [1.0_f64, 0.0, 1.0, 0.5, 1.0],
        [0.0, 0.0, 0.0, f64::NAN, 0.0],
        None,
    );
    assert!(matches!(bad, Err(UncertainError::BadStdDev { .. })));
}
