//! Tests that kill the mutants of `src/stumpff.rs` and `src/propagate.rs` (equivalent mutants:
//! `docs/mutants/8-stumpff-propagate.md`).

use core::f64::consts::PI;
use ricemath_orbit::propagate::propagate_j2_secular;
use ricemath_orbit::{Classical, Error};

fn elements(i: f64) -> Classical<f64> {
    Classical {
        p: 1.0,
        e: 0.1,
        i,
        raan: 0.5,
        argp: 0.25,
        nu: 0.0,
    }
}

#[test]
fn j2_secular_inclination_bounds() {
    let want = Err(Error::InvalidInput {
        name: "i",
        reason: "must be finite and in [0, pi]",
    });
    // Finite but outside [0, pi]: each of the three conditions is needed.
    for i in [
        -0.5_f64,
        -f64::MIN_POSITIVE,
        3.5,
        2.0 * PI,
        f64::NAN,
        f64::NEG_INFINITY,
    ] {
        assert_eq!(
            propagate_j2_secular(elements(i), 1.0, 1.0, 1e-3, 1.0),
            want,
            "i {i}"
        );
    }
    // The two ends are in the range.
    for i in [0.0_f64, PI] {
        assert!(
            propagate_j2_secular(elements(i), 1.0, 1.0, 1e-3, 1.0).is_ok(),
            "i {i}"
        );
    }
}

#[test]
fn j2_secular_checks_inclination_before_raan() {
    // `i` is checked before `raan`: a bad `i` with a bad `raan` names `i`.
    let want = Err(Error::InvalidInput {
        name: "i",
        reason: "must be finite and in [0, pi]",
    });
    for i in [-0.5_f64, 3.5] {
        let mut el = elements(i);
        el.raan = f64::NAN;
        assert_eq!(propagate_j2_secular(el, 1.0, 1.0, 1e-3, 1.0), want, "i {i}");
    }
}
