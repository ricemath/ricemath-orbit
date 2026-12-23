//! Tests of the `_u` and `_propagate` forms of the equinoctial functions. A central difference of
//! the plain function checks each gradient.

use ricemath_orbit::Equinoctial;
use ricemath_orbit::equinoctial::{
    eccentric_longitude_from_mean, eccentric_longitude_from_mean_propagate,
    eccentric_longitude_from_mean_u, equinoctial_to_state, equinoctial_to_state_propagate,
    equinoctial_to_state_u, mean_longitude_from_true, mean_longitude_from_true_propagate,
    mean_longitude_from_true_u, true_longitude_from_mean, true_longitude_from_mean_propagate,
    true_longitude_from_mean_u,
};
use ricemath_orbit::uncertain::{Measured, UncertainError};

fn check_gradient<const N: usize>(f: &dyn Fn([f64; N]) -> f64, x: [f64; N], g: [f64; N]) {
    for (k, gk) in g.iter().enumerate() {
        let h = 1e-6 * (1.0 + x[k].abs());
        let (mut a, mut b) = (x, x);
        a[k] += h;
        b[k] -= h;
        let d = (f(a) - f(b)) / (2.0 * h);
        assert!(
            (d - *gk).abs() <= 1e-6 * (1.0 + d.abs()),
            "input {k}: finite difference {d}, gradient {}",
            *gk
        );
    }
}

#[test]
fn longitudes_match_plain_and_differences() {
    let x = [0.1_f64, 0.2, 1.0];
    let s = [0.01; 3];
    let f = |v: [f64; 3]| mean_longitude_from_true(v[0], v[1], v[2]).unwrap();
    let p = mean_longitude_from_true_propagate(x, s, None).unwrap();
    assert_eq!(p.output.value.to_bits(), f(x).to_bits());
    check_gradient(&f, x, p.gradient);
    let f = |v: [f64; 3]| eccentric_longitude_from_mean(v[0], v[1], v[2]).unwrap();
    let p = eccentric_longitude_from_mean_propagate(x, s, None).unwrap();
    assert_eq!(p.output.value.to_bits(), f(x).to_bits());
    check_gradient(&f, x, p.gradient);
    let f = |v: [f64; 3]| true_longitude_from_mean(v[0], v[1], v[2]).unwrap();
    let p = true_longitude_from_mean_propagate(x, s, None).unwrap();
    assert_eq!(p.output.value.to_bits(), f(x).to_bits());
    check_gradient(&f, x, p.gradient);
    let m = x.map(|v| Measured::new(v, 0.01).unwrap());
    let u = true_longitude_from_mean_u(m[0], m[1], m[2]).unwrap();
    assert_eq!(u.std_dev.to_bits(), p.output.std_dev.to_bits());
    let u = mean_longitude_from_true_u(m[0], m[1], m[2]).unwrap();
    assert!(u.std_dev > 0.0);
    let z = x.map(Measured::exact);
    assert_eq!(
        eccentric_longitude_from_mean_u(z[0], z[1], z[2])
            .unwrap()
            .std_dev,
        0.0
    );
    // The circular case has a smooth slope.
    let c = [0.0_f64, 0.0, 1.0];
    let p = true_longitude_from_mean_propagate(c, s, None).unwrap();
    assert!((p.gradient[2] - 1.0).abs() < 1e-12);
    check_gradient(&f, c, p.gradient);
}

#[test]
fn wrap_is_a_jump_and_eccentricity_limit_warns() {
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r = true_longitude_from_mean_u(m(0.0, 0.0), m(0.0, 0.0), m(0.005, 0.01));
    assert!(matches!(r, Err(UncertainError::Unavailable(_))));
    let r = mean_longitude_from_true_u(m(0.0, 0.0), m(0.0, 0.0), m(6.27, 0.01));
    assert!(matches!(r, Err(UncertainError::Unavailable(_))));
    let r = mean_longitude_from_true_u(m(0.9, 0.04), m(0.2, 0.0), m(1.0, 0.0)).unwrap();
    assert_eq!(r.warning.map(|w| w.input), Some("f"));
    let bad = mean_longitude_from_true_propagate([0.1_f64, 0.2, 1.0], [0.0, f64::NAN, 0.0], None);
    assert!(bad.unwrap_err().to_string().contains('g'));
}

#[test]
fn state_matches_plain_and_differences() {
    let x = [1.0_f64, 0.1, 0.2, 0.05, 0.03, 0.7, 1.0];
    let s = [0.01; 7];
    let plain = |v: [f64; 7]| {
        equinoctial_to_state(
            Equinoctial {
                p: v[0],
                f: v[1],
                g: v[2],
                h: v[3],
                k: v[4],
                l: v[5],
            },
            v[6],
        )
        .unwrap()
    };
    let p = equinoctial_to_state_propagate(x, s, None).unwrap();
    let pl = plain(x);
    for j in 0..3 {
        let r = p.r[j].unwrap();
        let v = p.v[j].unwrap();
        assert_eq!(r.output.value.to_bits(), pl.r[j].to_bits());
        assert_eq!(v.output.value.to_bits(), pl.v[j].to_bits());
        check_gradient(&move |q: [f64; 7]| plain(q).r[j], x, r.gradient);
        check_gradient(&move |q: [f64; 7]| plain(q).v[j], x, v.gradient);
    }
    let m = x.map(|v| Measured::new(v, 0.01).unwrap());
    let u = equinoctial_to_state_u(m[0], m[1], m[2], m[3], m[4], m[5], m[6]).unwrap();
    assert_eq!(
        u.v[2].unwrap().std_dev.to_bits(),
        p.v[2].unwrap().output.std_dev.to_bits()
    );
}
