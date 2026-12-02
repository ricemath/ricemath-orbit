//! Given elliptic mean elements, secular propagation meets oracle bounds and reversible limits.

use core::str::FromStr;
use ricemath_orbit::propagate::propagate_j2_secular;
use ricemath_orbit::{Classical, Error, Float, classical_to_state, propagate};

fn elements<T: Float>() -> Classical<T> {
    Classical {
        p: T::from(2),
        e: T::ONE / T::from(5),
        i: T::ONE,
        raan: T::ONE,
        argp: T::TWO,
        nu: T::ONE / T::TWO,
    }
}

fn parts<T: Float>(c: Classical<T>) -> [T; 6] {
    [c.p, c.e, c.i, c.raan, c.argp, c.nu]
}

fn replay<T: Float + FromStr>(text: &str)
where
    <T as FromStr>::Err: core::fmt::Debug,
{
    let mut counts = [0_usize; 6];
    let mut errors = 0;
    for line in text.lines().filter(|line| !line.starts_with('#')) {
        let fields: Vec<_> = line.split_whitespace().collect();
        assert_eq!(fields.len(), 17, "malformed row: {line}");
        assert_eq!(fields[0], "propagate_j2_secular");
        let args: Vec<T> = fields[2..12].iter().map(|s| s.parse().unwrap()).collect();
        let [p, e, i, raan, argp, nu, dt, mu, j2, radius] = args.try_into().unwrap();
        let c = Classical {
            p,
            e,
            i,
            raan,
            argp,
            nu,
        };
        let result = propagate_j2_secular(c, dt, mu, j2, radius);
        if fields[12] != "-" {
            errors += 1;
            assert!(
                matches!(result, Err(Error::InvalidInput { name, .. }) if name == fields[12]),
                "{line}: {result:?}"
            );
            continue;
        }
        let index = ["p", "e", "i", "raan", "argp", "nu"]
            .iter()
            .position(|s| *s == fields[1])
            .unwrap();
        counts[index] += 1;
        let out = result.unwrap();
        assert!(out.raan >= T::ZERO && out.raan < T::TAU);
        assert!(out.argp >= T::ZERO && out.argp < T::TAU);
        assert!(out.nu > -T::PI && out.nu <= T::PI);
        for (before, after) in [c.p, c.e, c.i].into_iter().zip([out.p, out.e, out.i]) {
            assert_eq!(before.to_f64().to_bits(), after.to_f64().to_bits());
        }
        let got = parts(out)[index].to_f64();
        let want = fields[13].parse::<f64>().unwrap();
        let scale = fields[14].parse::<f64>().unwrap();
        let bound = fields[15].parse::<f64>().unwrap() * T::EPSILON.to_f64() * scale;
        assert!(
            (got - want).abs() <= bound,
            "{line}: got {got}, bound {bound}"
        );
        let cross = fields[16].parse::<f64>().unwrap();
        assert!((cross - want).abs() <= 1e-6 * scale, "route X: {line}");
    }
    assert_eq!(counts, [30; 6]);
    assert_eq!(errors, 41);
}

#[test]
fn given_f64_oracle_when_replayed_then_all_bounds_and_errors_hold() {
    replay::<f64>(include_str!("data/j2_propagation.tsv"));
}

#[test]
fn given_f32_oracle_when_replayed_then_all_bounds_and_errors_hold() {
    replay::<f32>(include_str!("data/j2_propagation_f32.tsv"));
}

fn advance<T: Float>(c: Classical<T>, dt: T, j2: T) -> Classical<T> {
    propagate_j2_secular(c, dt, T::ONE, j2, T::ONE).unwrap()
}

fn near<T: Float>(got: T, want: T, scale: f64) {
    assert!(
        (got - want).to_f64().abs() <= 128.0 * T::EPSILON.to_f64() * scale,
        "{got} versus {want}, scale {scale}"
    );
}

fn properties<T: Float>() {
    let j = T::ONE / T::from(1000);
    for e in [T::ZERO, T::ONE / T::from(5), T::from(4) / T::from(5)] {
        let mut c = elements();
        c.e = e;
        c.raan = -T::ONE;
        c.argp = T::TAU + T::TWO;
        let zero = advance(c, T::ZERO, j);
        let mut expected = c;
        expected.raan = T::TAU - T::ONE;
        expected.argp = T::TWO;
        for (got, want) in parts(zero).into_iter().zip(parts(expected)) {
            near(got, want, 1.0 + want.to_f64().abs());
        }
        for dt in [-T::from(50), -T::ONE, T::ONE / T::from(10), T::from(50)] {
            let a = c.p / ((T::ONE - e) * (T::ONE + e));
            // Phase accumulation and the elliptic anomaly map amplify rounding.
            let condition =
                (1.0 + (dt / (a * a.sqrt())).to_f64().abs()) / (1.0 - e.to_f64()).powi(2);
            for j2 in [-j, T::ZERO, j] {
                let back = advance(advance(c, dt, j2), -dt, j2);
                for (got, want) in parts(back).into_iter().zip(parts(zero)) {
                    let d = got - want;
                    near(d.sin().atan2(d.cos()), T::ZERO, condition);
                }
            }
            let got = classical_to_state(advance(c, dt, T::ZERO), T::ONE).unwrap();
            let want = propagate(classical_to_state(c, T::ONE).unwrap(), dt, T::ONE).unwrap();
            let scales = [
                a.to_f64() * (1.0 + e.to_f64()),
                ((T::ONE + e) / c.p.sqrt()).to_f64(),
            ];
            for ((left, right), scale) in [(got.r, want.r), (got.v, want.v)].into_iter().zip(scales)
            {
                for (y, o) in left.into_iter().zip(right) {
                    near(y, o, condition * scale);
                }
            }
        }
    }
}

#[test]
fn given_mean_elements_when_zero_j2_zero_time_or_reversed_then_limits_hold() {
    properties::<f64>();
    properties::<f32>();
}

fn edges<T: Float>() {
    let mut c = elements();
    for (dt, mu, j2, name) in [
        (T::NAN, T::ZERO, T::NAN, "dt"),
        (T::ZERO, T::ZERO, T::NAN, "mu"),
        (T::ZERO, T::ONE, T::NAN, "j2"),
    ] {
        assert!(matches!(propagate_j2_secular(c, dt, mu, j2, T::ZERO),
            Err(Error::InvalidInput { name: got, .. }) if got == name));
    }
    c.p = -T::ONE;
    c.e = T::NAN;
    assert!(matches!(
        propagate_j2_secular(c, T::NAN, T::ZERO, T::NAN, T::ZERO),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    c = elements();
    assert!(matches!(
        propagate_j2_secular(c, T::MAX, T::ONE, T::MAX, T::ONE),
        Err(Error::NoValue { .. })
    ));
    c.p = T::MAX;
    assert!(matches!(
        propagate_j2_secular(c, T::ONE, T::ONE, T::ZERO, T::ONE),
        Err(Error::NoValue { .. })
    ));
    c = elements();
    c.e = T::ZERO;
    c.raan = T::TAU;
    c.argp = -T::TAU;
    c.nu = -T::PI;
    let out = advance(c, T::ZERO, T::ZERO);
    assert_eq!(out.raan.to_f64().to_bits(), 0.0_f64.to_bits());
    assert_eq!(out.argp.to_f64().to_bits(), 0.0_f64.to_bits());
    assert_eq!(out.nu.to_f64().to_bits(), T::PI.to_f64().to_bits());
    c.raan = T::MAX / T::from(7);
    c.argp = -c.raan;
    let out = advance(c, T::ZERO, T::ZERO);
    for (got, input) in [(out.raan, c.raan), (out.argp, c.argp)] {
        assert!(got >= T::ZERO && got < T::TAU);
        near(got.sin(), input.sin(), 1.0);
        near(got.cos(), input.cos(), 1.0);
    }
}

#[test]
fn given_extreme_inputs_when_propagated_then_errors_and_wrap_edges_hold() {
    edges::<f64>();
    edges::<f32>();
}
