//! Given the element conversions `classical_to_equinoctial` and `equinoctial_to_classical`, when
//! their `_propagate` and `_u` forms run, then the value is the plain value, the gradient agrees
//! with a central difference, a correlation changes the standard deviation, a wrap seam makes the
//! output unavailable and a range end sets a near-limit warning.

use ricemath_orbit::equinoctial::{
    classical_to_equinoctial, classical_to_equinoctial_propagate, classical_to_equinoctial_u,
    equinoctial_to_classical, equinoctial_to_classical_propagate, equinoctial_to_classical_u,
};
use ricemath_orbit::uncertain::{Measured, UncertainError};
use ricemath_orbit::{Classical, Equinoctial};

const C: [f64; 6] = [1.2, 0.3, 0.9, 0.5, 1.1, 0.7];
const Q: [f64; 6] = [1.2, 0.1, 0.2, 0.3, 0.4, 1.0];

fn classical(v: [f64; 6]) -> Classical<f64> {
    Classical {
        p: v[0],
        e: v[1],
        i: v[2],
        raan: v[3],
        argp: v[4],
        nu: v[5],
    }
}

fn equinoctial(v: [f64; 6]) -> Equinoctial<f64> {
    Equinoctial {
        p: v[0],
        f: v[1],
        g: v[2],
        h: v[3],
        k: v[4],
        l: v[5],
    }
}

fn check_gradient(f: &dyn Fn([f64; 6]) -> f64, x: [f64; 6], g: [f64; 6]) {
    for (k, gk) in g.iter().enumerate() {
        let h = 1e-6 * (1.0 + x[k].abs());
        let (mut a, mut b) = (x, x);
        a[k] += h;
        b[k] -= h;
        let d = (f(a) - f(b)) / (2.0 * h);
        assert!(
            (d - *gk).abs() <= 1e-6 * (1.0 + d.abs()),
            "input {k}: {d} vs {gk}"
        );
    }
}

#[test]
fn classical_to_equinoctial_matches_plain_and_differences() {
    let q = classical_to_equinoctial_propagate(C, [0.01; 6], None).unwrap();
    let plain = classical_to_equinoctial(classical(C)).unwrap();
    let fields = [q.p, q.f, q.g, q.h, q.k, q.l];
    let get: [fn(Equinoctial<f64>) -> f64; 6] =
        [|e| e.p, |e| e.f, |e| e.g, |e| e.h, |e| e.k, |e| e.l];
    for (field, pick) in fields.iter().zip(get) {
        let r = field.unwrap();
        assert_eq!(r.output.value.to_bits(), pick(plain).to_bits());
        check_gradient(
            &|v| pick(classical_to_equinoctial(classical(v)).unwrap()),
            C,
            r.gradient,
        );
    }
}

#[test]
fn equinoctial_to_classical_matches_plain_and_differences() {
    let c = equinoctial_to_classical_propagate(Q, [0.01; 6], None).unwrap();
    let plain = equinoctial_to_classical(equinoctial(Q)).unwrap();
    let fields = [c.p, c.e, c.i, c.raan, c.argp, c.nu];
    let get: [fn(Classical<f64>) -> f64; 6] =
        [|e| e.p, |e| e.e, |e| e.i, |e| e.raan, |e| e.argp, |e| e.nu];
    for (field, pick) in fields.iter().zip(get) {
        let r = field.unwrap();
        assert_eq!(r.output.value.to_bits(), pick(plain).to_bits());
        check_gradient(
            &|v| pick(equinoctial_to_classical(equinoctial(v)).unwrap()),
            Q,
            r.gradient,
        );
    }
}

#[test]
fn correlation_changes_the_output_deviation() {
    let s = [0.0, 0.0, 0.0, 0.01, 0.01, 0.0];
    let mut corr = [[0.0; 6]; 6];
    for (i, row) in corr.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    let free = classical_to_equinoctial_propagate(C, s, Some(&corr)).unwrap();
    corr[3][4] = 0.9;
    corr[4][3] = 0.9;
    let tied = classical_to_equinoctial_propagate(C, s, Some(&corr)).unwrap();
    let (a, b) = (
        free.l.unwrap().output.std_dev,
        tied.l.unwrap().output.std_dev,
    );
    // l = raan + argp + nu: the variance is s^2 (2 + 2 * rho).
    assert!((a - 0.01 * 2.0_f64.sqrt()).abs() < 1e-12);
    assert!((b - 0.01 * (2.0_f64 + 1.8).sqrt()).abs() < 1e-12);
    let back = equinoctial_to_classical_propagate(Q, [0.0, 0.0, 0.0, 0.01, 0.01, 0.0], Some(&corr))
        .unwrap();
    assert!(back.raan.unwrap().output.std_dev > 0.0);
}

#[test]
fn u_form_equals_propagate_without_correlation() {
    let m = C.map(|v| Measured::new(v, 0.01).unwrap());
    let u = classical_to_equinoctial_u(m[0], m[1], m[2], m[3], m[4], m[5]).unwrap();
    let p = classical_to_equinoctial_propagate(C, [0.01; 6], None).unwrap();
    assert_eq!(
        u.h.unwrap().std_dev.to_bits(),
        p.h.unwrap().output.std_dev.to_bits()
    );
    let m = Q.map(|v| Measured::new(v, 0.01).unwrap());
    let u = equinoctial_to_classical_u(m[0], m[1], m[2], m[3], m[4], m[5]).unwrap();
    let p = equinoctial_to_classical_propagate(Q, [0.01; 6], None).unwrap();
    assert_eq!(
        u.argp.unwrap().std_dev.to_bits(),
        p.argp.unwrap().output.std_dev.to_bits()
    );
    // An exact input has no uncertainty.
    let z = C.map(Measured::exact);
    let u = classical_to_equinoctial_u(z[0], z[1], z[2], z[3], z[4], z[5]).unwrap();
    assert_eq!(u.f.unwrap().std_dev, 0.0);
}

#[test]
fn wrap_seam_makes_the_angle_unavailable() {
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    // raan = atan2(k, h) is 0.0005 above the wrap at 0 with a deviation of 0.01.
    let r = equinoctial_to_classical_u(
        m(1.0, 0.0),
        m(0.1, 0.0),
        m(0.2, 0.0),
        m(0.3, 0.0),
        m(0.00015, 0.01),
        m(1.0, 0.0),
    )
    .unwrap();
    assert!(r.raan.is_err());
    assert!(r.e.is_ok());
    // nu = l - lp lies at the pi seam.
    let lp = 0.2_f64.atan2(0.1);
    let r = equinoctial_to_classical_u(
        m(1.0, 0.0),
        m(0.1, 0.0),
        m(0.2, 0.0),
        m(0.3, 0.0),
        m(0.4, 0.0),
        m(lp + core::f64::consts::PI - 0.002, 0.01),
    )
    .unwrap();
    assert!(r.nu.is_err());
}

#[test]
fn range_ends_warn_and_the_origin_has_no_derivative() {
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    // The retrograde pole i = pi.
    let r = classical_to_equinoctial_u(
        m(1.0, 0.0),
        m(0.1, 0.0),
        m(3.1, 0.05),
        m(0.3, 0.0),
        m(0.4, 0.0),
        m(0.5, 0.0),
    )
    .unwrap();
    assert_eq!(r.h.unwrap().warning.map(|w| w.input), Some("i"));
    // A circular orbit: f = g = 0 has no unique derivative for the angles.
    let r = equinoctial_to_classical_u(
        m(1.0, 0.0),
        m(0.0, 0.01),
        m(0.0, 0.01),
        m(0.3, 0.0),
        m(0.4, 0.0),
        m(0.5, 0.0),
    )
    .unwrap();
    assert!(r.argp.is_err());
    // The plain error passes through.
    let bad = equinoctial_to_classical_propagate([-1.0, 0.1, 0.2, 0.3, 0.4, 1.0], [0.0; 6], None);
    assert!(matches!(bad, Err(UncertainError::Plain(_))));
    let bad = classical_to_equinoctial_propagate(C, [0.0, f64::NAN, 0.0, 0.0, 0.0, 0.0], None);
    assert!(matches!(bad, Err(UncertainError::BadStdDev { .. })));
}
