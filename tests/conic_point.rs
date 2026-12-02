//! Conic-point oracle replay, domain checks, and Cartesian state properties.

use ricemath_orbit::classical::{flight_path_angle, radius_at_true, speed_at_true, true_at_radius};
use ricemath_orbit::{Classical, Error, Float, classical_to_state};

#[test]
fn circular_point() -> Result<(), Error> {
    assert_eq!(
        flight_path_angle(0.0_f64, 0.7)?.to_bits(),
        0.0_f64.to_bits()
    );
    assert_eq!(
        radius_at_true(2.0_f64, 0.0, 0.7)?.to_bits(),
        2.0_f64.to_bits()
    );
    assert_eq!(
        speed_at_true(2.0_f64, 0.0, 0.7, 8.0)?.to_bits(),
        2.0_f64.to_bits()
    );
    assert!(matches!(
        true_at_radius(2.0_f64, 0.0, 2.0),
        Err(Error::NoValue { .. })
    ));
    Ok(())
}

fn evaluate<T: Float>(function: &str, a: [T; 4]) -> Result<T, Error> {
    let [a1, a2, a3, a4] = a;
    match function {
        "flight_path_angle" => flight_path_angle(a1, a2),
        "radius_at_true" => radius_at_true(a1, a2, a3),
        "speed_at_true" => speed_at_true(a1, a2, a3, a4),
        "true_at_radius" => true_at_radius(a1, a2, a3),
        _ => panic!("unknown function {function}"),
    }
}

fn state_property<T: Float>(function: &str, a: [T; 4], y: T, bound: f64) -> Result<(), Error> {
    let [p, e, nu, mu] = if function == "flight_path_angle" {
        [T::from(3), a[0], a[1], T::from(7)]
    } else {
        a
    };
    let state = classical_to_state(
        Classical {
            p,
            e,
            nu,
            i: T::ONE / T::from(3),
            raan: T::HALF,
            argp: T::ONE,
        },
        if function == "radius_at_true" {
            T::ONE
        } else {
            mu
        },
    )?;
    let expected = match function {
        "flight_path_angle" => ricemath_orbit::vector::dot(state.r, state.v).atan2(
            ricemath_orbit::vector::norm(ricemath_orbit::vector::cross(state.r, state.v)),
        ),
        "radius_at_true" => ricemath_orbit::vector::norm(state.r),
        "speed_at_true" => ricemath_orbit::vector::norm(state.v),
        _ => panic!("unknown function {function}"),
    };
    assert!(
        (y.to_f64() - expected.to_f64()).abs() <= bound,
        "state property {function}: {a:?}: {y} vs {expected}, bound {bound}"
    );
    Ok(())
}

fn replay<T>(data: &str) -> Result<(), String>
where
    T: Float + core::str::FromStr,
    T::Err: core::fmt::Debug,
{
    let mut counts = [0_u16; 4];
    let mut errors = 0_u16;
    let mut crosschecks = 0_u16;
    for line in data
        .lines()
        .filter(|s| !s.starts_with('#') && !s.starts_with("function"))
    {
        let cells: [&str; 11] = line
            .split_whitespace()
            .collect::<Vec<_>>()
            .try_into()
            .map_err(|_| format!("bad row: {line}"))?;
        let [function, variant, a1, a2, a3, a4, error, o, scale, k, x] = cells;
        assert_eq!(variant, "-");
        let parse = |s: &str| s.parse::<T>().map_err(|e| format!("{s}: {e:?}"));
        let a = [parse(a1)?, parse(a2)?, parse(a3)?, parse(a4)?];
        let result = evaluate(function, a);
        if error != "-" {
            assert!(
                matches!(result, Err(Error::InvalidInput { name, .. }) if name == error)
                    || (error == "NoValue" && matches!(result, Err(Error::NoValue { .. }))),
                "{line}: {result:?}"
            );
            errors += 1;
            continue;
        }
        let number = |s: &str| s.parse::<f64>().map_err(|e| e.to_string());
        let y = result.map_err(|e| format!("{line}: {e}"))?;
        let oracle = number(o)?;
        let scale = number(scale)?;
        let bound = number(k)? * T::EPSILON.to_f64() * scale;
        assert!(
            (y.to_f64() - oracle).abs() <= bound,
            "{line}: got {y}, bound {bound}"
        );
        assert_eq!(number(k)?.to_bits(), 32.0_f64.to_bits());
        if x != "-" {
            assert!((number(x)? - oracle).abs() <= 1e-6 * scale, "X: {line}");
            crosschecks += 1;
        }
        let index = match function {
            "flight_path_angle" => 0,
            "radius_at_true" => 1,
            "speed_at_true" => 2,
            "true_at_radius" => 3,
            _ => panic!("unknown function {function}"),
        };
        counts[index] += 1;
        if index < 3 {
            // Cartesian dot products incur absolute error even when the angle is zero.
            let state_bound = bound.max(32.0 * T::EPSILON.to_f64() * y.to_f64().abs().max(1.0));
            state_property(function, a, y, state_bound).map_err(|e| e.to_string())?;
        }
    }
    assert_eq!(counts, [30; 4]);
    assert_eq!(errors, 17);
    assert!(crosschecks >= 115);
    Ok(())
}

#[test]
fn replay_f64() -> Result<(), String> {
    replay::<f64>(include_str!("data/conic_point.tsv"))
}
#[test]
fn replay_f32() -> Result<(), String> {
    replay::<f32>(include_str!("data/conic_point_f32.tsv"))
}

fn properties<T: Float>() -> Result<(), Error> {
    for e in [
        T::ONE / T::from(10_000),
        T::HALF,
        T::ONE,
        T::TWO,
        T::from(5),
    ] {
        for nu in [-T::ONE, -T::HALF, T::HALF, T::ONE] {
            let radius = radius_at_true(T::from(3), e, nu)?;
            let back = true_at_radius(T::from(3), e, radius)?;
            let scale = nu.abs() + (T::TWO + e) / (e * nu.sin().abs());
            assert!((back - nu.abs()).abs() <= T::from(32) * T::EPSILON * scale);
            let angle = flight_path_angle(e, nu)?;
            let opposite = flight_path_angle(e, -nu)?;
            assert!((angle + opposite).abs() <= T::from(32) * T::EPSILON);
        }
    }
    for nu in [-T::PI, -T::ONE, T::ZERO, T::PI, T::from(100)] {
        assert!(flight_path_angle(T::ZERO, nu)?.abs() <= T::ZERO);
    }
    assert!(true_at_radius(T::TWO, T::ONE, T::ONE)?.abs() <= T::ZERO);
    assert!(
        (true_at_radius(T::from(3), T::HALF, T::from(6))? - T::PI).abs() <= T::TWO * T::EPSILON
    );
    Ok(())
}

fn domains<T: Float>() {
    for (function, base, names) in [
        (
            "flight_path_angle",
            [T::HALF, T::ZERO, T::ZERO, T::ZERO],
            vec!["e", "nu"],
        ),
        (
            "radius_at_true",
            [T::ONE, T::HALF, T::ZERO, T::ZERO],
            vec!["p", "e", "nu"],
        ),
        (
            "speed_at_true",
            [T::ONE, T::HALF, T::ZERO, T::ONE],
            vec!["p", "e", "nu", "mu"],
        ),
        (
            "true_at_radius",
            [T::ONE, T::HALF, T::ONE, T::ZERO],
            vec!["p", "e", "r"],
        ),
    ] {
        for (index, name) in names.iter().enumerate() {
            for bad in [T::NAN, T::ONE / T::ZERO, -T::ONE / T::ZERO, -T::ONE] {
                if *name == "nu" && bad.is_finite() {
                    continue;
                }
                let mut a = base;
                a[index] = bad;
                assert!(matches!(evaluate(function, a),
                    Err(Error::InvalidInput { name: actual, .. }) if actual == *name));
            }
            // Every later argument must be checked before conic-domain evaluation.
            let mut a = [T::NAN; 4];
            a[..index].copy_from_slice(&base[..index]);
            assert!(matches!(evaluate(function, a),
                Err(Error::InvalidInput { name: actual, .. }) if actual == *name));
        }
    }
}

fn conic_domain_limits<T: Float>() {
    for nu in [T::PI, -T::PI] {
        assert!(matches!(
            flight_path_angle(T::ONE, nu),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            radius_at_true(T::ONE, T::TWO, nu),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            speed_at_true(T::ONE, T::TWO, nu, T::ONE),
            Err(Error::NoValue { .. })
        ));
    }
    assert!(matches!(
        speed_at_true(T::ONE, T::TWO, T::PI, T::NAN),
        Err(Error::InvalidInput { name: "mu", .. })
    ));
    assert!(matches!(
        radius_at_true(T::MAX, T::HALF, T::PI),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        speed_at_true(T::MIN_POSITIVE, T::ZERO, T::ZERO, T::MAX),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        true_at_radius(T::ONE, T::HALF, T::from(3)),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn properties_f64() -> Result<(), Error> {
    domains::<f64>();
    conic_domain_limits::<f64>();
    properties::<f64>()
}
#[test]
fn properties_f32() -> Result<(), Error> {
    domains::<f32>();
    conic_domain_limits::<f32>();
    properties::<f32>()
}
