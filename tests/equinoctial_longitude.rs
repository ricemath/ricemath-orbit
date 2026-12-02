//! Equinoctial longitude oracle replay and inverse properties.

use core::str::FromStr;
use ricemath_orbit::equinoctial::{
    eccentric_longitude_from_mean, mean_longitude_from_true, true_longitude_from_mean,
};
use ricemath_orbit::{Error, Float};

fn wrap(x: f64) -> f64 {
    x.sin().atan2(x.cos())
}

fn evaluate<T: Float>(function: &str, [f, g, angle]: [T; 3]) -> Result<T, Error> {
    match function {
        "mean_longitude_from_true" => mean_longitude_from_true(f, g, angle),
        "eccentric_longitude_from_mean" => eccentric_longitude_from_mean(f, g, angle),
        "true_longitude_from_mean" => true_longitude_from_mean(f, g, angle),
        _ => panic!("unknown function {function}"),
    }
}

fn replay<T: Float + FromStr>(text: &str)
where
    <T as FromStr>::Err: core::fmt::Debug,
{
    let mut counts = [0_usize; 3];
    let mut errors = [0_usize; 3];
    for line in text.lines().filter(|line| !line.starts_with('#')) {
        let fields: Vec<_> = line.split_whitespace().collect();
        let [function, f, g, angle, error, oracle, scale, k, cross] = fields.as_slice() else {
            panic!("malformed row: {line}");
        };
        let index = match *function {
            "mean_longitude_from_true" => 0,
            "eccentric_longitude_from_mean" => 1,
            "true_longitude_from_mean" => 2,
            _ => panic!("unknown function: {line}"),
        };
        let args = [f, g, angle].map(|x| x.parse::<T>().unwrap());
        let result = evaluate(function, args);
        if *error != "-" {
            errors[index] += 1;
            assert!(
                matches!(result, Err(Error::InvalidInput { name, .. }) if name == *error),
                "{line}: {result:?}"
            );
            continue;
        }
        counts[index] += 1;
        let got = result.unwrap().to_f64();
        assert!(got >= 0.0 && got < T::TAU.to_f64(), "range: {line}: {got}");
        let want = oracle.parse::<f64>().unwrap();
        let scale = scale.parse::<f64>().unwrap();
        let bound = k.parse::<f64>().unwrap() * T::EPSILON.to_f64() * scale;
        assert!(
            wrap(got - want).abs() <= bound,
            "{line}: got {got}, bound {bound}"
        );
        let cross = cross.parse::<f64>().unwrap();
        assert!(wrap(cross - want).abs() <= bound, "route X: {line}");
    }
    assert_eq!(counts, [32; 3]);
    assert_eq!(errors, [13; 3]);
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/equinoctial_longitude.tsv"));
}

#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/equinoctial_longitude_f32.tsv"));
}

fn properties<T: Float>() {
    let tolerance = (T::from(4096) * T::EPSILON).to_f64();
    for e in [
        T::ZERO,
        T::ONE / T::from(10000),
        T::HALF,
        T::from(95) / T::from(100),
    ] {
        for lp in [T::ZERO, T::ONE, T::from(3), -T::TWO] {
            let (f, g) = (e * lp.cos(), e * lp.sin());
            for angle in [T::ZERO, T::ONE, -T::TWO, T::from(3), T::from(15)] {
                let mean = mean_longitude_from_true(f, g, angle).unwrap();
                let back = true_longitude_from_mean(f, g, mean).unwrap();
                assert!(wrap((back - angle).to_f64()).abs() <= tolerance);
                let eccentric = eccentric_longitude_from_mean(f, g, mean).unwrap();
                let residual = eccentric - f * eccentric.sin() + g * eccentric.cos() - mean;
                assert!(wrap(residual.to_f64()).abs() <= tolerance);
                if lp == T::ZERO {
                    let classical = ricemath_orbit::kepler::true_from_mean(mean, e).unwrap();
                    assert!(wrap((back - classical).to_f64()).abs() <= tolerance);
                }
            }
        }
    }
}

#[test]
fn inverse_equation_and_classical_agreement() {
    properties::<f64>();
    properties::<f32>();
}

fn boundary_properties<T: Float>() {
    let tolerance = (T::from(512) * T::EPSILON).to_f64();
    for function in [
        "mean_longitude_from_true",
        "eccentric_longitude_from_mean",
        "true_longitude_from_mean",
    ] {
        for angle in [-T::ZERO, T::TAU, -T::TAU, T::MAX, -T::MAX] {
            let got = evaluate(function, [T::ZERO, -T::ZERO, angle]).unwrap();
            assert!(got >= T::ZERO && got < T::TAU);
            assert!(wrap((got.sin() - angle.sin()).to_f64()).abs() <= tolerance);
            assert!((got.cos() - angle.cos()).abs().to_f64() <= tolerance);
        }
        assert!(matches!(
            evaluate(function, [T::NAN, T::NAN, T::NAN]),
            Err(Error::InvalidInput { name: "f", .. })
        ));
        assert!(matches!(
            evaluate(function, [T::ONE, T::NAN, T::NAN]),
            Err(Error::InvalidInput { name: "g", .. })
        ));
        assert!(matches!(
            evaluate(function, [T::ONE, T::ZERO, T::NAN]),
            Err(Error::InvalidInput { name: "e", .. })
        ));
    }
    let e = T::ONE - T::EPSILON;
    for mean in [T::ZERO, T::EPSILON, T::ONE / T::from(100), T::PI, -T::ONE] {
        let eccentric = eccentric_longitude_from_mean(e, T::ZERO, mean).unwrap();
        let residual = eccentric - e * eccentric.sin() - mean;
        assert!(wrap(residual.to_f64()).abs() <= tolerance);
        let longitude = true_longitude_from_mean(e, T::ZERO, mean).unwrap();
        assert!(longitude >= T::ZERO && longitude < T::TAU);
    }
}

#[test]
fn circular_turns_extreme_angles_and_input_order() {
    boundary_properties::<f64>();
    boundary_properties::<f32>();
}
