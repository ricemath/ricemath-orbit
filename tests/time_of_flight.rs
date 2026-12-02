//! Oracle replay (O, X), input errors, and round-trip properties (P) of time of flight on a conic.

use core::str::FromStr;
use ricemath_orbit::kepler::{time_of_flight, true_at_time};
use ricemath_orbit::{Error, Float};

/// An angle difference goes to `[-pi, pi]`.
fn wrap(delta: f64) -> f64 {
    let tau = core::f64::consts::TAU;
    delta - tau * ((delta + core::f64::consts::PI) / tau).floor()
}

fn replay<T: Float + FromStr>(text: &str)
where
    <T as FromStr>::Err: core::fmt::Debug,
{
    let mut counts = [0_usize; 2];
    let mut errors = [0_usize; 2];
    let mut cross_counts = [0_usize; 2];
    for line in text.lines().filter(|line| !line.starts_with('#')) {
        let fields: Vec<_> = line.split_whitespace().collect();
        let [
            function,
            _variant,
            a1,
            a2,
            a3,
            a4,
            a5,
            error,
            oracle,
            scale,
            k,
            cross,
        ] = fields.as_slice()
        else {
            assert_eq!(fields.len(), 12, "malformed row: {line}");
            continue;
        };
        let [p, e, a, b, mu] = [a1, a2, a3, a4, a5].map(|s| s.parse::<T>().unwrap());
        let (index, result) = match *function {
            "time_of_flight" => (0, time_of_flight(p, e, a, b, mu)),
            "true_at_time" => (1, true_at_time(p, e, a, b, mu)),
            _ => {
                assert_eq!(*function, "known function", "unknown function: {line}");
                continue;
            }
        };
        counts[index] += 1;
        if *error != "-" {
            errors[index] += 1;
            let ok = match (&result, *error) {
                (Err(Error::NoValue { .. }), "NoValue") => true,
                (Err(Error::InvalidInput { name, .. }), wanted) => *name == wanted,
                _ => false,
            };
            assert!(ok, "{line}: {result:?}");
            continue;
        }
        let angle = index == 1;
        let got = result.unwrap().to_f64();
        let want = oracle.parse::<f64>().unwrap();
        let scale = scale.parse::<f64>().unwrap();
        let bound = k.parse::<f64>().unwrap() * T::EPSILON.to_f64() * scale;
        let gap = if angle { wrap(got - want) } else { got - want };
        assert!(gap.abs() <= bound, "{line}: got {got}, bound {bound}");
        if *cross != "-" {
            cross_counts[index] += 1;
            let cross = cross.parse::<f64>().unwrap();
            let gap = if angle {
                wrap(cross - want)
            } else {
                cross - want
            };
            assert!(gap.abs() <= 1e-6 * scale, "route X: {line}");
        }
    }
    assert_eq!(counts, [COUNTS.0, COUNTS.1]);
    assert_eq!(errors, [ERRORS.0, ERRORS.1]);
    assert!(cross_counts.into_iter().all(|count| count >= 30));
}

/// Rows per function in each data file, set by the generator.
const COUNTS: (usize, usize) = (0, 0);
/// Error rows per function in each data file, set by the generator.
const ERRORS: (usize, usize) = (0, 0);

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/time_of_flight.tsv"));
}

#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/time_of_flight_f32.tsv"));
}

/// A value given in hundredths.
fn hundredths<T: Float>(v: i16) -> T {
    let magnitude = T::from(v.unsigned_abs()) / T::from(100);
    if v < 0 { -magnitude } else { magnitude }
}

fn round_trips<T: Float>() {
    let mu = T::from(60000);
    let p = T::from(7000);
    let tolerance = T::from(512) * T::EPSILON;
    for (e, pairs) in [
        (0_i16, [(-250_i16, 100_i16), (50, 290)]),
        (30, [(-300, 300), (30, 200)]),
        (70, [(-200, 250), (100, -100)]),
        (100, [(-250, 100), (50, 290)]),
        (150, [(-100, 150), (20, 180)]),
        (300, [(-120, 100), (30, 150)]),
    ] {
        let e = hundredths::<T>(e);
        for (a, b) in pairs {
            let (nu1, nu2) = (hundredths::<T>(a), hundredths::<T>(b));
            let t = time_of_flight(p, e, nu1, nu2, mu).unwrap();
            let back = true_at_time(p, e, nu1, t, mu).unwrap();
            let gap = wrap((back - nu2).to_f64()).abs();
            assert!(
                gap <= tolerance.to_f64() * (1.0 + nu2.to_f64().abs()),
                "e {e:?}: {gap}"
            );
            if e < T::ONE {
                let there = time_of_flight(p, e, nu2, nu1, mu).unwrap();
                let q = (T::ONE - e) * (T::ONE + e);
                let n = (mu * q * q * q / (p * p * p)).sqrt();
                let period = T::TAU / n;
                assert!(((t + there) - period).abs() <= tolerance * period);
            }
        }
    }
}

#[test]
fn round_trip_and_period_sum() {
    round_trips::<f64>();
    round_trips::<f32>();
}
