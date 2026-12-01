//! Independent oracle replay (O and X), input errors, and maneuver limit properties (P).

use core::str::FromStr;
use ricemath_orbit::maneuver::{departure_delta_v, phasing, rendezvous_phase_angle};
use ricemath_orbit::{Error, Float};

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
            variant,
            r,
            second,
            third,
            fourth,
            error,
            oracle,
            scale,
            k,
            cross,
        ] = fields.as_slice()
        else {
            assert_eq!(fields.len(), 11, "malformed row: {line}");
            continue;
        };
        let a = r.parse::<T>().unwrap();
        let b = second.parse::<T>().unwrap();
        let (index, result) = match *function {
            "departure_delta_v" => (0, departure_delta_v(a, b, third.parse::<T>().unwrap())),
            "phasing" => (
                1,
                phasing(a, b, third.parse().unwrap(), fourth.parse::<T>().unwrap()).map(|h| {
                    match *variant {
                        "dv1" => h.dv1,
                        "dv2" => h.dv2,
                        "tof" => h.tof,
                        _ => T::NAN,
                    }
                }),
            ),
            "rendezvous_phase_angle" => {
                (2, rendezvous_phase_angle(a, b, third.parse::<T>().unwrap()))
            }
            _ => {
                assert_eq!(*function, "known function", "unknown function: {line}");
                continue;
            }
        };
        counts[index] += 1;
        if *error != "-" {
            errors[index] += 1;
            assert!(
                matches!(result, Err(Error::InvalidInput { name, .. }) if name == *error),
                "{line}: {result:?}"
            );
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
    assert_eq!(counts, [41, 115, 42]);
    assert_eq!(errors, [11, 16, 12]);
    assert!(cross_counts.into_iter().all(|count| count >= 30));
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/phasing.tsv"));
}

#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/phasing_f32.tsv"));
}

fn limits<T: Float>() {
    let r = T::from(7000);
    let mu = T::from(60000);
    for revs in [1, 2, 5] {
        let h = phasing(r, T::ZERO, revs, mu).unwrap();
        assert_eq!(h.dv1.to_f64().to_bits(), 0.0_f64.to_bits());
        assert_eq!(h.dv2.to_f64().to_bits(), 0.0_f64.to_bits());
        let period = T::TAU * r * (r / mu).sqrt();
        let expected = f64::from(revs) * period.to_f64();
        assert!((h.tof.to_f64() - expected).abs() <= 32.0 * T::EPSILON.to_f64() * expected);
    }
    let dv = departure_delta_v(r, T::ZERO, mu).unwrap();
    let expected = (T::TWO.sqrt() - T::ONE) * (mu / r).sqrt();
    assert!((dv - expected).abs() <= T::from(32) * T::EPSILON * expected);
    assert_eq!(
        rendezvous_phase_angle(r, r, mu)
            .unwrap()
            .abs()
            .to_f64()
            .to_bits(),
        0.0_f64.to_bits()
    );
}

#[test]
fn physical_limits() {
    limits::<f64>();
    limits::<f32>();
}
