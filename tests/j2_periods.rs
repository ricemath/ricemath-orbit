//! Oracle replay (O and X), input errors, and J2 round-trip and Kepler limits (P) for the periods.

use core::str::FromStr;
use ricemath_orbit::j2::{apsidal_period, nodal_period, sun_synchronous_semi_major_axis};
use ricemath_orbit::{Error, Float, j2_rates, sun_synchronous_inclination};

fn replay<T: Float + FromStr>(text: &str)
where
    <T as FromStr>::Err: core::fmt::Debug,
{
    let mut counts = [0_usize; 3];
    let mut errors = [0_usize; 3];
    let mut cross_counts = [0_usize; 3];
    for line in text.lines().filter(|line| !line.starts_with('#')) {
        let fields: Vec<_> = line.split_whitespace().collect();
        let [
            function,
            _,
            a1,
            a2,
            a3,
            a4,
            a5,
            a6,
            error,
            oracle,
            scale,
            k,
            cross,
        ] = fields.as_slice()
        else {
            assert_eq!(fields.len(), 13, "malformed row: {line}");
            continue;
        };
        let x = |s: &str| s.parse::<T>().unwrap();
        let args = (x(a1), x(a2), x(a3), x(a4), x(a5), x(a6));
        let (index, result) = match *function {
            "nodal_period" => (
                0,
                nodal_period(args.0, args.1, args.2, args.3, args.4, args.5),
            ),
            "apsidal_period" => (
                1,
                apsidal_period(args.0, args.1, args.2, args.3, args.4, args.5),
            ),
            "sun_synchronous_semi_major_axis" => (
                2,
                sun_synchronous_semi_major_axis(args.0, args.1, args.2, args.3, args.4, args.5),
            ),
            _ => {
                assert_eq!(*function, "known function", "unknown function: {line}");
                continue;
            }
        };
        counts[index] += 1;
        if *error != "-" {
            errors[index] += 1;
            let ok = if *error == "NoValue" {
                matches!(result, Err(Error::NoValue { .. }))
            } else {
                matches!(result, Err(Error::InvalidInput { name, .. }) if name == *error)
            };
            assert!(ok, "{line}: {result:?}");
            continue;
        }
        let got = result.unwrap().to_f64();
        let want = oracle.parse::<f64>().unwrap();
        let scale = scale.parse::<f64>().unwrap();
        let bound = k.parse::<f64>().unwrap() * T::EPSILON.to_f64() * scale;
        assert!(
            (got - want).abs() <= bound,
            "{line}: got {got}, bound {bound}"
        );
        if *cross != "-" {
            cross_counts[index] += 1;
            let cross = cross.parse::<f64>().unwrap();
            assert!((cross - want).abs() <= 1e-6 * scale, "route X: {line}");
        }
    }
    assert_eq!(counts, [50, 51, 42]);
    assert_eq!(errors, [20, 21, 21]);
    assert!(cross_counts.into_iter().all(|count| count >= 20));
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/j2_periods.tsv"));
}

#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/j2_periods_f32.tsv"));
}

fn round_trip<T: Float>() {
    let (mu, j2, r_eq) = (T::from(60000), T::from(1) / T::from(1000), T::from(6000));
    let eps = T::EPSILON.to_f64();
    for (a_f, e_f, i_f) in [(2, 0, 1700), (3, 1, 2000), (5, 3, 1000), (8, 5, 2500)] {
        let a = T::from(a_f) * r_eq;
        let e = T::from(e_f) / T::from(10);
        let i = T::from(i_f) / T::from(1000);
        let raan_dot = j2_rates(a, e, i, mu, j2, r_eq).unwrap().raan_dot;
        let got = sun_synchronous_semi_major_axis(e, i, raan_dot, mu, j2, r_eq).unwrap();
        let rel = ((got - a) / a).to_f64().abs();
        assert!(rel <= 512.0 * eps, "axis: {rel}");
        let back = sun_synchronous_inclination(got, e, raan_dot, mu, j2, r_eq).unwrap();
        let cot = (i.cos() / i.sin()).to_f64().abs();
        assert!(
            (back - i).to_f64().abs() <= 512.0 * eps * (1.0 + cot),
            "inclination"
        );
    }
}

#[test]
fn sun_synchronous_round_trip() {
    round_trip::<f64>();
    round_trip::<f32>();
}

fn kepler<T: Float>() {
    let (a, mu) = (T::from(7000), T::from(60000));
    let want = (T::TAU * a * (a / mu).sqrt()).to_f64();
    let bound = 32.0 * T::EPSILON.to_f64() * want;
    for i in [T::ZERO, T::from(1), T::from(2)] {
        let got = nodal_period(a, T::ZERO, i, mu, T::ZERO, T::from(6000)).unwrap();
        assert!((got.to_f64() - want).abs() <= bound);
    }
}

#[test]
fn zero_j2_gives_the_kepler_period() {
    kepler::<f64>();
    kepler::<f32>();
}
