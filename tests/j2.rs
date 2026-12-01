//! Replay and route P tests of the first-order `J2` secular rates and the sun-synchronous
//! inclination.

mod common;

use ricemath_orbit::j2::{j2_rates, sun_synchronous_inclination};
use ricemath_orbit::{Error, J2Rates};

/// `(rows, error rows)` of `j2_rates` and `sun_synchronous_inclination`.
const COUNTS_F64: [(usize, usize); 2] = [(58, 22), (36, 25)];
const COUNTS_F32: [(usize, usize); 2] = [(56, 23), (36, 25)];

fn pick<T: Copy>(rates: &J2Rates<T>, field: &str) -> Result<T, Error> {
    match field {
        "raan_dot" => Ok(rates.raan_dot),
        "argp_dot" => Ok(rates.argp_dot),
        "mean_anomaly_dot" => Ok(rates.mean_anomaly_dot),
        _ => Err(Error::NoValue { reason: "field" }),
    }
}

#[test]
fn replay_f64() {
    let rates = common::replay::<f64, _>("j2_rates", |_, f, a| {
        j2_rates(a[0], a[1], a[2], a[3], a[4], a[5]).and_then(|j| pick(&j, f))
    })
    .unwrap();
    let incl = common::replay::<f64, _>("sun_synchronous_inclination", |_, _, a| {
        sun_synchronous_inclination(a[0], a[1], a[2], a[3], a[4], a[5])
    })
    .unwrap();
    assert_eq!(
        [(rates.rows, rates.error_rows), (incl.rows, incl.error_rows)],
        COUNTS_F64
    );
}

#[test]
fn replay_f32() {
    let rates = common::replay::<f32, _>("j2_rates", |_, f, a| {
        j2_rates(a[0], a[1], a[2], a[3], a[4], a[5]).and_then(|j| pick(&j, f))
    })
    .unwrap();
    let incl = common::replay::<f32, _>("sun_synchronous_inclination", |_, _, a| {
        sun_synchronous_inclination(a[0], a[1], a[2], a[3], a[4], a[5])
    })
    .unwrap();
    assert_eq!(
        [(rates.rows, rates.error_rows), (incl.rows, incl.error_rows)],
        COUNTS_F32
    );
}

/// Route P inputs of the work step: `mu`, `j2`, `r_eq` and `a`.
fn sample(i: f64, e: f64, j2: f64) -> J2Rates<f64> {
    let mu = 398600.4418;
    let r_eq = 6378.137;
    let a = 7000.0;
    j2_rates(a, e, i, mu, j2, r_eq).unwrap()
}

/// Route P: `raan_dot` changes sign across `i = pi / 2`, and is negligible there.
#[test]
fn nodal_rate_sign() {
    let j2 = 1.08263e-3;
    let low = sample(0.5, 0.0, j2).raan_dot;
    let high = sample(2.0, 0.0, j2).raan_dot;
    let at_zero = sample(0.0, 0.0, j2).raan_dot;
    let at_equator = sample(core::f64::consts::PI / 2.0, 0.0, j2).raan_dot;
    assert!(low < 0.0, "{low}");
    assert!(high > 0.0, "{high}");
    assert!(
        at_equator.abs() < 1e-15 * at_zero.abs(),
        "{at_equator} {at_zero}"
    );
}

/// Route P: the nodal and apsidal rates are linear in `j2` (the product is exact in bits).
#[test]
fn rates_double_with_j2() {
    let j2 = 1.08263e-3;
    for i in [0.5_f64, 2.0] {
        for e in [0.0_f64, 0.01] {
            let once = sample(i, e, j2);
            let twice = sample(i, e, j2 * 2.0);
            assert_eq!(
                (once.raan_dot * 2.0).to_bits(),
                twice.raan_dot.to_bits(),
                "raan i={i} e={e}"
            );
            assert_eq!(
                (once.argp_dot * 2.0).to_bits(),
                twice.argp_dot.to_bits(),
                "argp i={i} e={e}"
            );
        }
    }
}

/// Route P: `argp_dot` is 0 at the critical inclination, within the stated bound.
#[test]
fn critical_inclination() {
    let i = (1.0 / 5.0_f64.sqrt()).acos();
    let rates = sample(i, 0.0, 1.08263e-3);
    assert!(rates.argp_dot.abs() <= 1e-12 * rates.raan_dot.abs());
}

/// Route P: the sun-synchronous inclination gives back the inclination of a nodal rate.
#[test]
fn sun_synchronous_round_trip() {
    let mu = 398600.4418;
    let j2 = 1.08263e-3;
    let r_eq = 6378.137;
    let a = 7000.0;
    for i in [1.7_f64, 1.75, 1.9, 2.5] {
        for e in [0.0_f64, 0.01] {
            let rate = j2_rates(a, e, i, mu, j2, r_eq).unwrap().raan_dot;
            let back = sun_synchronous_inclination(a, e, rate, mu, j2, r_eq).unwrap();
            assert!((back - i).abs() <= 1e-12, "i={i} e={e}: {back}");
        }
    }
}

/// Route P: a nodal rate no inclination can have, `j2 = 0`, and `e = 1`.
#[test]
fn rejected_inputs() {
    let mu = 398600.4418;
    let j2 = 1.08263e-3;
    let r_eq = 6378.137;
    let a = 7000.0;
    assert!(matches!(
        sun_synchronous_inclination(a, 0.0, 1.0, mu, j2, r_eq),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        sun_synchronous_inclination(a, 0.0, 1.991e-7, mu, 0.0, r_eq),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        sun_synchronous_inclination(a, 1.0, 1.991e-7, mu, j2, r_eq),
        Err(Error::InvalidInput { name: "e", .. })
    ));
    assert!(matches!(
        j2_rates(a, 1.0, 0.5, mu, j2, r_eq),
        Err(Error::InvalidInput { name: "e", .. })
    ));
}
