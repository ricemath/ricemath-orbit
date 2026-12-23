//! Tests of the `_u` and `_propagate` forms of part 3 (classical conic functions, Delaunay,
//! equinoctial and propagate). A central difference of the plain function checks each gradient.

use ricemath_orbit::Classical;
use ricemath_orbit::classical::Delaunay;
use ricemath_orbit::classical::{
    classical_to_delaunay, classical_to_delaunay_propagate, classical_to_delaunay_u,
    delaunay_to_classical, delaunay_to_classical_propagate, delaunay_to_classical_u,
    flight_path_angle, flight_path_angle_propagate, flight_path_angle_u, radius_at_true,
    radius_at_true_propagate, radius_at_true_u, speed_at_true, speed_at_true_propagate,
    speed_at_true_u, true_at_radius, true_at_radius_propagate, true_at_radius_u,
};
use ricemath_orbit::uncertain::Measured;

fn central<const N: usize>(f: &dyn Fn([f64; N]) -> f64, x: [f64; N], k: usize) -> f64 {
    let h = 1e-6 * (1.0 + x[k].abs());
    let (mut a, mut b) = (x, x);
    a[k] += h;
    b[k] -= h;
    (f(a) - f(b)) / (2.0 * h)
}

fn check_gradient<const N: usize>(f: &dyn Fn([f64; N]) -> f64, x: [f64; N], g: [f64; N]) {
    for (k, gk) in g.iter().enumerate() {
        let d = central(f, x, k);
        assert!(
            (d - *gk).abs() <= 1e-6 * (1.0 + d.abs()),
            "input {k}: finite difference {d}, gradient {}",
            *gk
        );
    }
}

#[test]
fn simple_conic_functions_match_plain_and_differences() {
    let x2 = [0.3_f64, 0.4];
    let f = |v: [f64; 2]| flight_path_angle(v[0], v[1]).unwrap();
    let p = flight_path_angle_propagate(x2, [0.0; 2], None).unwrap();
    assert_eq!(p.output.value.to_bits(), f(x2).to_bits());
    assert_eq!(p.output.std_dev, 0.0);
    check_gradient(&f, x2, p.gradient);
    let u = flight_path_angle_u(Measured::exact(0.3_f64), Measured::exact(0.4)).unwrap();
    assert_eq!(u.std_dev, 0.0);

    let x3 = [1.2_f64, 0.3, 0.4];
    let f = |v: [f64; 3]| radius_at_true(v[0], v[1], v[2]).unwrap();
    let p = radius_at_true_propagate(x3, [0.01, 0.0, 0.0], None).unwrap();
    assert_eq!(p.output.value.to_bits(), f(x3).to_bits());
    check_gradient(&f, x3, p.gradient);
    let u = radius_at_true_u(
        Measured::new(1.2_f64, 0.01).unwrap(),
        Measured::exact(0.3),
        Measured::exact(0.4),
    )
    .unwrap();
    assert_eq!(u.std_dev.to_bits(), p.output.std_dev.to_bits());

    let x4 = [1.2_f64, 0.3, 0.4, 2.0];
    let f = |v: [f64; 4]| speed_at_true(v[0], v[1], v[2], v[3]).unwrap();
    let p = speed_at_true_propagate(x4, [0.01, 0.01, 0.01, 0.01], None).unwrap();
    assert_eq!(p.output.value.to_bits(), f(x4).to_bits());
    check_gradient(&f, x4, p.gradient);
    let u = speed_at_true_u(
        Measured::new(1.2_f64, 0.01).unwrap(),
        Measured::new(0.3, 0.01).unwrap(),
        Measured::new(0.4, 0.01).unwrap(),
        Measured::new(2.0, 0.01).unwrap(),
    )
    .unwrap();
    assert_eq!(u.std_dev.to_bits(), p.output.std_dev.to_bits());

    let r3 = [1.0_f64, 0.5, 1.2];
    let f = |v: [f64; 3]| true_at_radius(v[0], v[1], v[2]).unwrap();
    let p = true_at_radius_propagate(r3, [0.01, 0.01, 0.01], None).unwrap();
    assert_eq!(p.output.value.to_bits(), f(r3).to_bits());
    check_gradient(&f, r3, p.gradient);
    assert!(p.output.warning.is_none());
    let u = true_at_radius_u(
        Measured::exact(1.0),
        Measured::exact(0.5),
        Measured::exact(1.2),
    )
    .unwrap();
    assert_eq!(u.std_dev, 0.0);
}

#[test]
fn conic_limits_warn_and_edges_are_unavailable() {
    // Near the asymptote 1 + e cos(nu) = 0.
    let w = radius_at_true_u(
        Measured::exact(1.0),
        Measured::exact(2.0),
        Measured::new(2.0, 0.05).unwrap(),
    )
    .unwrap();
    assert_eq!(w.warning.map(|w| w.input), Some("nu"));
    // Edge of the reachable radii: the true anomaly is 0 at r = p / (1 + e).
    let edge = true_at_radius_u(
        Measured::exact(1.0),
        Measured::exact(0.5),
        Measured::new(1.0 / 1.5, 0.01).unwrap(),
    );
    assert!(matches!(
        edge,
        Err(ricemath_orbit::uncertain::UncertainError::Unavailable(_))
    ));
    let near = true_at_radius_u(
        Measured::exact(1.0),
        Measured::exact(0.5),
        Measured::new(0.67, 0.01).unwrap(),
    )
    .unwrap();
    assert_eq!(near.warning.map(|w| w.input), Some("r"));
    // A bad std_dev names the input.
    let bad = flight_path_angle_propagate([0.3, 0.4], [0.0, -1.0], None);
    assert!(bad.unwrap_err().to_string().contains("nu"));
}

#[test]
fn delaunay_forms_match_plain_and_differences() {
    let x = [1.3, 0.2, 0.7, 0.5, 0.9, 1.1, 1.0];
    let s = [0.01; 7];
    let plain = |v: [f64; 7]| {
        classical_to_delaunay(
            Classical {
                p: v[0],
                e: v[1],
                i: v[2],
                raan: v[3],
                argp: v[4],
                nu: v[5],
            },
            v[6],
        )
        .unwrap()
    };
    let d = classical_to_delaunay_propagate(x, s, None).unwrap();
    let pl = plain(x);
    let outs = [
        (d.big_l, pl.big_l, 0),
        (d.big_g, pl.big_g, 1),
        (d.big_h, pl.big_h, 2),
        (d.l, pl.l, 3),
        (d.g, pl.g, 4),
        (d.h, pl.h, 5),
    ];
    for (o, v, which) in outs {
        let o = o.unwrap();
        assert_eq!(o.output.value.to_bits(), v.to_bits());
        let f = move |q: [f64; 7]| {
            let r = plain(q);
            [r.big_l, r.big_g, r.big_h, r.l, r.g, r.h][which]
        };
        check_gradient(&f, x, o.gradient);
    }
    let m = x.map(|v| Measured::new(v, 0.01).unwrap());
    let u = classical_to_delaunay_u(m[0], m[1], m[2], m[3], m[4], m[5], m[6]).unwrap();
    assert_eq!(
        u.l.unwrap().std_dev.to_bits(),
        d.l.unwrap().output.std_dev.to_bits()
    );
    let z = x.map(Measured::exact);
    let u = classical_to_delaunay_u(z[0], z[1], z[2], z[3], z[4], z[5], z[6]).unwrap();
    assert_eq!(u.big_l.unwrap().std_dev, 0.0);
}

#[test]
fn delaunay_inverse_matches_plain_and_differences() {
    let s = [0.01; 7];
    let y = [1.4, 1.2, 0.5, 0.8, 0.3, 0.6, 1.0];
    let inv = |v: [f64; 7]| {
        delaunay_to_classical(
            Delaunay {
                big_l: v[0],
                big_g: v[1],
                big_h: v[2],
                l: v[3],
                g: v[4],
                h: v[5],
            },
            v[6],
        )
        .unwrap()
    };
    let c = delaunay_to_classical_propagate(y, s, None).unwrap();
    let pl = inv(y);
    let outs = [
        (c.p, pl.p, 0),
        (c.e, pl.e, 1),
        (c.i, pl.i, 2),
        (c.raan, pl.raan, 3),
        (c.argp, pl.argp, 4),
        (c.nu, pl.nu, 5),
    ];
    for (o, v, which) in outs {
        let o = o.unwrap();
        assert_eq!(o.output.value.to_bits(), v.to_bits());
        let f = move |q: [f64; 7]| {
            let r = inv(q);
            [r.p, r.e, r.i, r.raan, r.argp, r.nu][which]
        };
        check_gradient(&f, y, o.gradient);
    }
    let m = y.map(|v| Measured::new(v, 0.01).unwrap());
    let u = delaunay_to_classical_u(m[0], m[1], m[2], m[3], m[4], m[5], m[6]).unwrap();
    assert_eq!(
        u.nu.unwrap().std_dev.to_bits(),
        c.nu.unwrap().output.std_dev.to_bits()
    );
}

#[test]
fn delaunay_circular_edge_is_unavailable_only_for_uncertain_inputs() {
    // G = L: e = 0, a square root at 0.
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r = delaunay_to_classical_u(
        m(1.0, 0.01),
        m(1.0, 0.0),
        m(0.5, 0.0),
        m(0.1, 0.0),
        m(0.2, 0.0),
        m(0.3, 0.0),
        m(1.0, 0.0),
    )
    .unwrap();
    assert!(r.e.is_err());
    assert!(r.raan.is_ok());
    let r = delaunay_to_classical_u(
        m(1.0, 0.0),
        m(1.0, 0.0),
        m(0.5, 0.0),
        m(0.1, 0.0),
        m(0.2, 0.0),
        m(0.3, 0.0),
        m(1.0, 0.0),
    )
    .unwrap();
    assert_eq!(r.e.unwrap().std_dev, 0.0);
    // Inside the range near the edge: normal result with the warning.
    let r = delaunay_to_classical_u(
        m(1.0, 0.01),
        m(0.999, 0.0),
        m(0.5, 0.0),
        m(0.1, 0.0),
        m(0.2, 0.0),
        m(0.3, 0.0),
        m(1.0, 0.0),
    )
    .unwrap();
    assert!(r.e.unwrap().warning.is_some());
}
