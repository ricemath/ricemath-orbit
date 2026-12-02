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

#[test]
fn given_zero_time_when_propagated_then_elements_return() {
    let input = elements::<f64>();
    let out = propagate_j2_secular(input, 0.0, 1.0, 0.001, 1.0).unwrap();
    assert!((out.nu - input.nu).abs() <= 128.0 * f64::EPSILON);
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
        let [
            function,
            field,
            p,
            e,
            i,
            raan,
            argp,
            nu,
            dt,
            mu,
            j2,
            radius,
            error,
            oracle,
            scale,
            k,
            cross,
        ] = fields.as_slice()
        else {
            assert_eq!(fields.len(), 17, "malformed row: {line}");
            continue;
        };
        assert_eq!(*function, "propagate_j2_secular");
        let x = |s: &str| s.parse::<T>().unwrap();
        let c = Classical {
            p: x(p),
            e: x(e),
            i: x(i),
            raan: x(raan),
            argp: x(argp),
            nu: x(nu),
        };
        let result = propagate_j2_secular(c, x(dt), x(mu), x(j2), x(radius));
        if *error != "-" {
            errors += 1;
            assert!(
                matches!(result, Err(Error::InvalidInput { name, .. }) if name == *error),
                "{line}: {result:?}"
            );
            continue;
        }
        let index = ["p", "e", "i", "raan", "argp", "nu"]
            .iter()
            .position(|s| s == field)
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
        let want = oracle.parse::<f64>().unwrap();
        let scale = scale.parse::<f64>().unwrap();
        let bound = k.parse::<f64>().unwrap() * T::EPSILON.to_f64() * scale;
        assert!(
            (got - want).abs() <= bound,
            "{line}: got {got}, bound {bound}"
        );
        let cross = cross.parse::<f64>().unwrap();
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

fn properties<T: Float>() {
    let eps = T::EPSILON.to_f64();
    for e in [T::ZERO, T::ONE / T::from(5), T::from(4) / T::from(5)] {
        let c = Classical {
            e,
            raan: -T::ONE,
            argp: T::TAU + T::TWO,
            ..elements()
        };
        let zero =
            propagate_j2_secular(c, T::ZERO, T::ONE, T::ONE / T::from(1000), T::ONE).unwrap();
        for (got, want) in
            parts(zero)
                .into_iter()
                .zip([c.p, c.e, c.i, T::TAU - T::ONE, T::TWO, c.nu])
        {
            assert!((got - want).to_f64().abs() <= 128.0 * eps * (1.0 + want.to_f64().abs()));
        }
        for dt in [-T::from(50), -T::ONE, T::ONE / T::from(10), T::from(50)] {
            let a = c.p / ((T::ONE - e) * (T::ONE + e));
            let phase = (dt / (a * a.sqrt())).to_f64().abs();
            // Phase accumulation and the elliptic anomaly map amplify rounding.
            let condition = (1.0 + phase) / (1.0 - e.to_f64()).powi(2);
            for j2 in [-T::ONE / T::from(1000), T::ZERO, T::ONE / T::from(1000)] {
                let forward = propagate_j2_secular(c, dt, T::ONE, j2, T::ONE).unwrap();
                let back = propagate_j2_secular(forward, -dt, T::ONE, j2, T::ONE).unwrap();
                for (got, want) in parts(back).into_iter().zip(parts(zero)) {
                    let delta = (got - want).to_f64();
                    let angle_delta = delta.sin().atan2(delta.cos()).abs();
                    assert!(
                        angle_delta <= 128.0 * eps * condition,
                        "round trip: {delta}"
                    );
                }
            }
            let mean = propagate_j2_secular(c, dt, T::ONE, T::ZERO, T::ONE).unwrap();
            let got = classical_to_state(mean, T::ONE).unwrap();
            let want = propagate(classical_to_state(c, T::ONE).unwrap(), dt, T::ONE).unwrap();
            let radius_scale = a.to_f64() * (1.0 + e.to_f64());
            let speed_scale = ((T::ONE + e) / c.p.sqrt()).to_f64();
            for (left, right, scale) in
                [(got.r, want.r, radius_scale), (got.v, want.v, speed_scale)]
            {
                for (y, o) in left.into_iter().zip(right) {
                    assert!(
                        (y - o).to_f64().abs() <= 128.0 * eps * condition * scale,
                        "Kepler limit: {y} {o}"
                    );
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

fn errors<T: Float>() {
    let c = elements::<T>();
    for (input, dt, mu, j2, radius, name) in [
        (
            Classical {
                p: -T::ONE,
                e: T::NAN,
                ..c
            },
            T::NAN,
            T::ZERO,
            T::NAN,
            T::ZERO,
            "p",
        ),
        (c, T::NAN, T::ZERO, T::NAN, T::ZERO, "dt"),
        (c, T::ZERO, T::ZERO, T::NAN, T::ZERO, "mu"),
        (c, T::ZERO, T::ONE, T::NAN, T::ZERO, "j2"),
    ] {
        assert!(matches!(propagate_j2_secular(input, dt, mu, j2, radius),
            Err(Error::InvalidInput { name: got, .. }) if got == name));
    }
    for (input, dt, j2) in [
        (Classical { p: T::MAX, ..c }, T::ONE, T::ZERO),
        (c, T::MAX, T::MAX),
    ] {
        assert!(matches!(
            propagate_j2_secular(input, dt, T::ONE, j2, T::ONE),
            Err(Error::NoValue { .. })
        ));
    }
    let edges = Classical {
        e: T::ZERO,
        raan: T::TAU,
        argp: -T::TAU,
        nu: -T::PI,
        ..c
    };
    let out = propagate_j2_secular(edges, T::ZERO, T::ONE, T::ZERO, T::ONE).unwrap();
    assert_eq!(out.raan.to_f64().to_bits(), 0.0_f64.to_bits());
    assert_eq!(out.argp.to_f64().to_bits(), 0.0_f64.to_bits());
    assert_eq!(out.nu.to_f64().to_bits(), T::PI.to_f64().to_bits());
}

#[test]
fn given_invalid_or_extreme_inputs_when_propagated_then_ordered_errors_and_wrap_edges_hold() {
    errors::<f64>();
    errors::<f32>();
}

fn large_angles<T: Float>() {
    let angle = T::MAX / T::from(7);
    let c = Classical {
        raan: angle,
        argp: -angle,
        ..elements()
    };
    let out = propagate_j2_secular(c, T::ZERO, T::ONE, T::ZERO, T::ONE).unwrap();
    for (got, input) in [(out.raan, angle), (out.argp, -angle)] {
        assert!(got >= T::ZERO && got < T::TAU);
        assert!((got.sin() - input.sin()).to_f64().abs() <= 128.0 * T::EPSILON.to_f64());
        assert!((got.cos() - input.cos()).to_f64().abs() <= 128.0 * T::EPSILON.to_f64());
    }
}

#[test]
fn given_large_finite_angles_when_reduced_then_phase_and_ranges_hold() {
    large_angles::<f64>();
    large_angles::<f32>();
}
