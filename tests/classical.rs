//! Replay and independent properties of the classical element conversions.

mod common;

use ricemath_orbit::classical::{classical_to_state, state_to_classical};
use ricemath_orbit::vector::{dot, norm, sub};
use ricemath_orbit::{Classical, State};
use ricemath_orbit::{Error, Float};

fn pick_state<T: Float>(s: &State<T>, field: &str) -> Result<T, Error> {
    match field {
        "r_x" => Ok(s.r[0]),
        "r_y" => Ok(s.r[1]),
        "r_z" => Ok(s.r[2]),
        "v_x" => Ok(s.v[0]),
        "v_y" => Ok(s.v[1]),
        "v_z" => Ok(s.v[2]),
        _ => Err(Error::NoValue { reason: "field" }),
    }
}

fn pick_classical<T: Float>(c: &Classical<T>, field: &str) -> Result<T, Error> {
    match field {
        "p" => Ok(c.p),
        "e" => Ok(c.e),
        "i" => Ok(c.i),
        "raan" => Ok(c.raan),
        "argp" => Ok(c.argp),
        "nu" => Ok(c.nu),
        _ => Err(Error::NoValue { reason: "field" }),
    }
}

fn replay<T: Float + core::str::FromStr>(forward: (usize, usize), inverse: (usize, usize)) {
    let r = common::replay::<T, _>("classical_to_state", |_, f, a| {
        classical_to_state(
            Classical {
                p: a[0],
                e: a[1],
                i: a[2],
                raan: a[3],
                argp: a[4],
                nu: a[5],
            },
            a[6],
        )
        .and_then(|s| pick_state(&s, f))
    })
    .unwrap();
    assert_eq!((r.rows, r.error_rows), forward);
    let r = common::replay::<T, _>("state_to_classical", |_, f, a| {
        state_to_classical(
            State {
                r: [a[0], a[1], a[2]],
                v: [a[3], a[4], a[5]],
            },
            a[6],
        )
        .and_then(|c| pick_classical(&c, f))
    })
    .unwrap();
    assert_eq!((r.rows, r.error_rows), inverse);
}

#[test]
fn replay_f64() {
    replay::<f64>((102, 24), (144, 24));
}

#[test]
fn replay_f32() {
    replay::<f32>((97, 25), (138, 24));
}

fn cases<T: Float>() -> [Classical<T>; 8] {
    [
        (5, 2, 3, 4, 5),
        (15, 4, 8, 9, 11),
        (35, 8, 13, 14, 17),
        (55, 13, 19, 23, 24),
        (75, 21, 27, 31, 29),
        (95, 29, 41, 47, 35),
        (150, 7, 53, 58, 8),
        (300, 25, 61, 3, 9),
    ]
    .map(|(e, i, raan, argp, nu)| Classical {
        p: T::from(7),
        e: T::from(e) / T::from(100),
        i: T::from(i) / T::from(10),
        raan: T::from(raan) / T::from(10),
        argp: T::from(argp) / T::from(10),
        nu: T::from(nu) / T::from(10),
    })
}

fn close_state(a: State<f64>, b: State<f64>, bound: f64) {
    assert!(norm(sub(a.r, b.r)) <= bound * norm(a.r));
    assert!(norm(sub(a.v, b.v)) <= bound * norm(a.v));
}

#[test]
fn round_trips_and_energy() {
    let mu = 3.0;
    for c in cases::<f64>() {
        let s = classical_to_state(c, mu).unwrap();
        let recovered = state_to_classical(s, mu).unwrap();
        close_state(s, classical_to_state(recovered, mu).unwrap(), 1e-12);
        assert!((0.0..=core::f64::consts::PI).contains(&recovered.i));
        assert!((0.0..core::f64::consts::TAU).contains(&recovered.raan));
        assert!((0.0..core::f64::consts::TAU).contains(&recovered.argp));
        assert!(recovered.nu > -core::f64::consts::PI);
        assert!(recovered.nu <= core::f64::consts::PI);
        let expected = -mu * (1.0 - c.e * c.e) / (2.0 * c.p);
        let actual = dot(s.v, s.v) / 2.0 - mu / norm(s.r);
        assert!((expected - actual).abs() <= 1e-13 * expected.abs());
        let energy = -mu * (1.0 - recovered.e * recovered.e) / (2.0 * recovered.p);
        assert!((energy - actual).abs() <= 1e-13 * actual.abs());
    }
}

#[test]
fn f32_agrees_with_f64() {
    for (c32, c64) in cases::<f32>().into_iter().zip(cases::<f64>()) {
        let s32 = classical_to_state(c32, 3.0).unwrap();
        let s64 = classical_to_state(c64, 3.0).unwrap();
        close_state(
            s64,
            State {
                r: s32.r.map(f64::from),
                v: s32.v.map(f64::from),
            },
            1e-4,
        );
        let c = state_to_classical(s32, 3.0).unwrap();
        let round = classical_to_state(c, 3.0).unwrap();
        close_state(
            s64,
            State {
                r: round.r.map(f64::from),
                v: round.v.map(f64::from),
            },
            1e-4,
        );
    }
}

#[test]
fn circular_equatorial_and_retrograde() {
    for (vy, inclination) in [(1.0_f64, 0.0_f64), (-1.0, core::f64::consts::PI)] {
        let s = State {
            r: [1.0, 0.0, 0.0],
            v: [0.0, vy, 0.0],
        };
        let c = state_to_classical(s, 1.0).unwrap();
        assert!(c.e < 1e-15);
        assert!((c.i - inclination).abs() < 1e-15);
        assert_eq!(c.raan.to_bits(), 0.0_f64.to_bits());
        assert_eq!(c.argp.to_bits(), 0.0_f64.to_bits());
        assert!(c.nu.abs() < 1e-15);
        close_state(s, classical_to_state(c, 1.0).unwrap(), 1e-12);
    }
}

#[test]
fn asymptote_and_radial_orbits_have_no_value() {
    let c = Classical {
        p: 1.0_f64,
        e: 2.0,
        i: 0.5,
        raan: 0.0,
        argp: 0.0,
        nu: 3.0,
    };
    assert!(matches!(
        classical_to_state(c, 1.0),
        Err(Error::NoValue { .. })
    ));
    let s = State {
        r: [1.0_f64, 2.0, 3.0],
        v: [2.0, 4.0, 6.0],
    };
    assert!(matches!(
        state_to_classical(s, 1.0),
        Err(Error::NoValue { .. })
    ));
}
