//! Tests that kill the mutants of `src/classical.rs`, `src/j2.rs` and the other files of row 10
//! (equivalent mutants: `docs/mutants/10-equinoctial-propagate.md`).

use core::f64::consts::PI;
use ricemath_orbit::classical::{Delaunay, delaunay_to_classical};
use ricemath_orbit::j2::{apsidal_period, j2_rates, nodal_period};
use ricemath_orbit::{Classical, Error, State, classical_to_state, state_to_classical};

#[test]
fn apoapsis_true_anomaly_is_plus_pi() {
    // Equatorial ellipse, p = 1, e = 1/2, mu = 1, periapsis on +x: the apoapsis is at
    // r = p / (1 - e) = 2 on -x with speed h / r = 1/2. Every product here is exact.
    let state = State {
        r: [-2.0_f64, 0.0, 0.0],
        v: [0.0, -0.5, 0.0],
    };
    let el = state_to_classical(state, 1.0).unwrap();
    assert_eq!(el.e, 0.5);
    assert_eq!(el.argp, 0.0);
    // The true anomaly is in (-pi, pi]: the apoapsis is +pi, not -pi.
    assert_eq!(el.nu.to_bits(), PI.to_bits());
}

#[test]
fn classical_to_state_rejects_an_overflowed_position() {
    // At nu = pi with e = 1/2 the radius is p / (1 - e) = 2 p, above f64::MAX.
    let el = Classical {
        p: f64::MAX,
        e: 0.5,
        i: 0.0,
        raan: 0.0,
        argp: 0.0,
        nu: PI,
    };
    let got = classical_to_state(el, 1.0);
    assert!(matches!(got, Err(Error::NoValue { .. })), "{got:?}");
}

#[test]
fn delaunay_big_g_zero_is_invalid() {
    let d = Delaunay {
        big_l: 1.0_f64,
        big_g: 0.0,
        big_h: 0.0,
        l: 0.0,
        g: 0.0,
        h: 0.0,
    };
    assert_eq!(
        delaunay_to_classical(d, 1.0),
        Err(Error::InvalidInput {
            name: "big_g",
            reason: "must be finite and in (0, L]",
        })
    );
}

#[test]
fn apsidal_period_with_no_rotation_names_the_reason() {
    // j2 = 0: argp_dot is exactly 0.
    assert_eq!(
        apsidal_period(1.0_f64, 0.0, 0.0, 1.0, 0.0, 1.0),
        Err(Error::NoValue {
            reason: "the periapsis does not turn",
        })
    );
}

#[test]
fn nodal_period_with_a_zero_rate_names_the_reason() {
    // At i = pi/2 and e = 0 the rate of the argument of latitude is n (1 - 3 j2 q^2 / 2), which
    // is 0 near j2 = 2/3 (a = mu = r_eq = 1). Search the neighbours of 2/3 for an exact 0.
    let centre = (2.0_f64 / 3.0).to_bits();
    let mut found = false;
    for k in 0..64_u64 {
        for bits in [centre + k, centre - k] {
            let j2 = f64::from_bits(bits);
            let rates = j2_rates(1.0_f64, 0.0, PI / 2.0, 1.0, j2, 1.0).unwrap();
            if rates.mean_anomaly_dot + rates.argp_dot == 0.0 {
                found = true;
                assert_eq!(
                    nodal_period(1.0_f64, 0.0, PI / 2.0, 1.0, j2, 1.0),
                    Err(Error::NoValue {
                        reason: "the rate of the argument of latitude is not positive",
                    }),
                    "j2 {j2}"
                );
            }
        }
    }
    assert!(found, "no j2 near 2/3 gives a zero rate");
}
