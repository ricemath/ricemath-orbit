//! Given the `_u` forms of `true_from_mean`, `time_of_flight`, `true_at_time` and
//! `classical_to_state`, when they run at ordinary points, then the value has the bits of the
//! plain result, the gradient agrees with a central difference of the plain call, an exact
//! input gives `std_dev` 0, and a jump is unavailable.

use ricemath_orbit::classical::{classical_to_state_propagate, classical_to_state_u};
use ricemath_orbit::kepler::{
    time_of_flight, time_of_flight_propagate, time_of_flight_u, true_at_time,
    true_at_time_propagate, true_at_time_u, true_from_mean, true_from_mean_propagate,
    true_from_mean_u,
};
use ricemath_orbit::uncertain::{Measured, UncertainError};
use ricemath_orbit::{Classical, classical_to_state};

/// Central difference of `f` along input `i`.
fn diff<const N: usize>(f: impl Fn([f64; N]) -> f64, x: [f64; N], i: usize) -> f64 {
    let h = 1e-6 * x[i].abs().max(1.0);
    let (mut a, mut b) = (x, x);
    a[i] += h;
    b[i] -= h;
    (f(a) - f(b)) / (2.0 * h)
}

fn close(got: f64, want: f64) {
    assert!(
        (got - want).abs() <= 1e-6 * want.abs().max(1.0),
        "got {got} want {want}"
    );
}

#[test]
fn true_from_mean_gradient_and_bits() {
    for x in [[1.0_f64, 0.5], [2.0, 1.5], [0.7, 0.01], [1.0, 1.0]] {
        let strict = x[1].to_bits() != 1.0_f64.to_bits();
        let f = |v: [f64; 2]| true_from_mean(v[0], v[1]).unwrap();
        let plain = f(x);
        let r =
            true_from_mean_u(Measured::new(x[0], 0.01).unwrap(), Measured::exact(x[1])).unwrap();
        assert_eq!(r.value.to_bits(), plain.to_bits());
        close(r.std_dev, 0.01 * diff(f, x, 0).abs());
        if strict {
            let g = true_from_mean_propagate(x, [0.0; 2], None).unwrap();
            close(g.gradient[1], diff(f, x, 1));
            assert_eq!(g.output.std_dev, 0.0);
        } else {
            assert!(true_from_mean_propagate(x, [0.0; 2], None).is_err());
        }
    }
}

#[test]
fn time_of_flight_gradient_and_bits() {
    for x in [
        [1.3_f64, 0.3, 0.2, 1.0, 1.1],
        [1.3, 0.01, 0.2, 1.0, 1.1],
        [1.3, 2.0, 0.2, 1.0, 1.1],
        [1.3, 1.0, 0.2, 1.0, 1.1],
        [1.3, 0.6, 2.0, 1.0, 1.1],
    ] {
        let f = |v: [f64; 5]| time_of_flight(v[0], v[1], v[2], v[3], v[4]).unwrap();
        let m = x.map(|v| Measured::new(v, 0.001).unwrap());
        let m = if x[1].to_bits() == 1.0_f64.to_bits() {
            [m[0], Measured::exact(1.0), m[2], m[3], m[4]]
        } else {
            m
        };
        let r = time_of_flight_u(m[0], m[1], m[2], m[3], m[4]).unwrap();
        assert_eq!(r.value.to_bits(), f(x).to_bits());
        if x[1].to_bits() != 1.0_f64.to_bits() {
            let g = time_of_flight_propagate(x, [0.0; 5], None)
                .unwrap()
                .gradient;
            for (i, gi) in g.iter().enumerate() {
                close(*gi, diff(f, x, i));
            }
        }
    }
}

#[test]
fn true_at_time_gradient_and_bits() {
    for x in [
        [1.3_f64, 0.3, 0.2, 0.5, 1.1],
        [1.3, 2.0, 0.2, 0.5, 1.1],
        [1.3, 0.01, 0.2, 2.5, 1.1],
    ] {
        let f = |v: [f64; 5]| true_at_time(v[0], v[1], v[2], v[3], v[4]).unwrap();
        let m = x.map(|v| Measured::new(v, 0.001).unwrap());
        let r = true_at_time_u(m[0], m[1], m[2], m[3], m[4]).unwrap();
        assert_eq!(r.value.to_bits(), f(x).to_bits());
        let g = true_at_time_propagate(x, [0.0; 5], None).unwrap().gradient;
        for (i, gi) in g.iter().enumerate() {
            close(*gi, diff(f, x, i));
        }
    }
}

#[test]
fn ellipse_wrap_is_a_jump() {
    // The time of flight of a full turn minus a little: the wrap at one period is near.
    let period = core::f64::consts::TAU;
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r = time_of_flight_u(
        Measured::exact(1.0),
        Measured::exact(0.0),
        Measured::exact(0.0),
        m(period - 0.001, 0.01),
        Measured::exact(1.0),
    );
    assert!(matches!(r, Err(UncertainError::Unavailable(_))), "{r:?}");
    let r = true_at_time_u(
        Measured::exact(1.0),
        Measured::exact(0.0),
        Measured::exact(0.0),
        m(core::f64::consts::PI, 0.01),
        Measured::exact(1.0),
    );
    assert!(matches!(r, Err(UncertainError::Unavailable(_))), "{r:?}");
}

#[test]
fn classical_to_state_gradient_and_bits() {
    let x = [1.3, 0.2, 0.7, 0.4, 0.9, 1.1, 1.2];
    let el = |v: [f64; 7]| Classical {
        p: v[0],
        e: v[1],
        i: v[2],
        raan: v[3],
        argp: v[4],
        nu: v[5],
    };
    let plain = classical_to_state(el(x), x[6]).unwrap();
    let m = x.map(|v| Measured::new(v, 0.001).unwrap());
    let r = classical_to_state_u(m[0], m[1], m[2], m[3], m[4], m[5], m[6]).unwrap();
    let g = classical_to_state_propagate(x, [0.0; 7], None).unwrap();
    for j in 0..3 {
        assert_eq!(r.r[j].unwrap().value.to_bits(), plain.r[j].to_bits());
        assert_eq!(r.v[j].unwrap().value.to_bits(), plain.v[j].to_bits());
        let fr = |v: [f64; 7]| classical_to_state(el(v), v[6]).unwrap().r[j];
        let fv = |v: [f64; 7]| classical_to_state(el(v), v[6]).unwrap().v[j];
        for i in 0..7 {
            close(g.r[j].unwrap().gradient[i], diff(fr, x, i));
            close(g.v[j].unwrap().gradient[i], diff(fv, x, i));
        }
    }
    let exact = classical_to_state_u(
        Measured::exact(1.3),
        Measured::exact(0.2),
        Measured::exact(0.7),
        Measured::exact(0.4),
        Measured::exact(0.9),
        Measured::exact(1.1),
        Measured::exact(1.2),
    )
    .unwrap();
    assert_eq!(exact.r[0].unwrap().std_dev, 0.0);
}
