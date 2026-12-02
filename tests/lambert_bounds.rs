//! Lambert bound oracle replay and independent velocity-energy properties.
use ricemath_orbit::lambert::{lambert_min_energy, lambert_parabolic_time};
use ricemath_orbit::vector::{cross, dot, norm};
use ricemath_orbit::{Direction, Error, Float, lambert};

fn properties<T: Float>(r1: [T; 3], r2: [T; 3], mu: T, direction: Direction) -> Result<(), Error> {
    let energy = |time| -> Result<T, Error> {
        let v = lambert(r1, r2, time, mu, direction)?.v1;
        Ok(dot(v, v) * T::HALF - mu / norm(r1))
    };
    let (axis, time) = lambert_min_energy(r1, r2, mu, direction)?;
    let parabolic = lambert_parabolic_time(r1, r2, mu, direction)?;
    assert!(axis > T::ZERO && time > parabolic && parabolic > T::ZERO);
    let expected = -mu / (T::TWO * axis);
    let actual = energy(time)?;
    let bound = T::from(256) * T::EPSILON * mu / norm(r1);
    assert!(
        (actual - expected).abs() <= bound,
        "energy: {actual} vs {expected}"
    );
    for (percent, negative) in [(101, true), (99, false)] {
        let time = parabolic * T::from(percent) / T::from(100);
        let actual = energy(time)?;
        assert!(
            (if negative { -actual } else { actual }) > T::ZERO,
            "threshold: {r1:?} {r2:?} {direction:?}, energy={actual}"
        );
    }
    Ok(())
}

fn replay<T>(data: &str) -> Result<(), String>
where
    T: Float + core::str::FromStr,
    T::Err: core::fmt::Debug,
{
    let mut counts = [0_u16; 3];
    let mut errors = 0_u16;
    let mut energy_checks = 0_u16;
    for line in data
        .lines()
        .filter(|s| !s.starts_with('#') && !s.starts_with("function"))
    {
        let cells = line.split_whitespace().collect::<Vec<_>>();
        let [f, v, r1, r2, tof, mu, d, revs, branch, err, o, s, k, x] = cells.as_slice() else {
            return Err(format!("bad row: {line}"));
        };
        assert_eq!((*tof, *revs, *branch), ("0", "0", "0"));
        let parse = |s: &str| s.parse::<T>().map_err(|e| format!("{s}: {e:?}"));
        let vector = |s: &str| -> Result<[T; 3], String> {
            s.split(',')
                .map(parse)
                .collect::<Result<Vec<_>, _>>()?
                .try_into()
                .map_err(|_| format!("bad vector: {s}"))
        };
        let r1 = vector(r1)?;
        let r2 = vector(r2)?;
        let mu = parse(mu)?;
        let direction = match *d {
            "prograde" => Direction::Prograde,
            "retrograde" => Direction::Retrograde,
            _ => return Err(format!("bad direction: {line}")),
        };
        let (result, index) = match (*f, *v) {
            ("lambert_min_energy", "a_m") => {
                (lambert_min_energy(r1, r2, mu, direction).map(|v| v.0), 0)
            }
            ("lambert_min_energy", "t_m") => {
                (lambert_min_energy(r1, r2, mu, direction).map(|v| v.1), 1)
            }
            ("lambert_parabolic_time", "-") => (lambert_parabolic_time(r1, r2, mu, direction), 2),
            _ => return Err(format!("bad function/field: {f}/{v}")),
        };
        if *err != "-" {
            assert!(
                matches!(result, Err(Error::InvalidInput { name, .. }) if name == *err)
                    || (*err == "NoValue" && matches!(result, Err(Error::NoValue { .. }))),
                "{line}: {result:?}"
            );
            errors += 1;
            continue;
        }
        let number = |s: &str| s.parse::<f64>().map_err(|e| e.to_string());
        let oracle = number(o)?;
        let scale = number(s)?;
        let bound = number(k)? * T::EPSILON.to_f64() * scale;
        let value = result.map_err(|e| format!("{line}: {e}"))?.to_f64();
        assert!(
            (value - oracle).abs() <= bound,
            "{line}: got {value}, bound {bound}"
        );
        assert_eq!(number(k)?.to_bits(), 128.0_f64.to_bits());
        assert!((number(x)? - oracle).abs() <= 1e-40 * scale, "X: {line}");
        // Resolve the existing velocity solver away from nearly collinear endpoints.
        let angle = norm(cross(r1, r2)).atan2(dot(r1, r2));
        if index == 0
            && angle > T::PI / T::from(1800)
            && angle < T::PI * T::from(179) / T::from(180)
        {
            properties(r1, r2, mu, direction).map_err(|e| format!("{line}: {e}"))?;
            energy_checks += 1;
        }
        counts[index] += 1;
    }
    assert_eq!(counts, [48; 3]);
    assert_eq!(errors, 30);
    assert_eq!(energy_checks, 36);
    Ok(())
}

/// Given generated rows, when replayed, then O/X, domain errors and energy thresholds agree.
#[test]
fn replay_both_precisions() -> Result<(), String> {
    replay::<f64>(include_str!("data/lambert_bounds.tsv"))?;
    replay::<f32>(include_str!("data/lambert_bounds_f32.tsv"))
}

fn domains<T: Float>() {
    let good = [T::ONE, T::ZERO, T::ZERO];
    let other = [T::ZERO, T::ONE, T::ZERO];
    for (r1, r2, mu, expected) in [
        ([T::NAN; 3], [T::NAN; 3], T::NAN, "r1"),
        (good, [T::NAN; 3], T::NAN, "r2"),
        (good, good, T::NAN, "mu"),
    ] {
        for result in [
            lambert_min_energy(r1, r2, mu, Direction::Prograde).map(|v| v.0),
            lambert_parabolic_time(r1, r2, mu, Direction::Prograde),
        ] {
            assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == expected));
        }
    }
    for result in [
        lambert_min_energy([T::MAX; 3], other, T::ONE, Direction::Prograde).map(|v| v.0),
        lambert_parabolic_time([T::MAX; 3], other, T::ONE, Direction::Prograde),
    ] {
        assert!(matches!(result, Err(Error::NoValue { .. })));
    }
}

/// Given invalid arguments, when checked, then signature order precedes geometry errors.
#[test]
fn ordered_domains_both_precisions() {
    domains::<f64>();
    domains::<f32>();
}

/// Given a vertical transfer plane, when direction changes, then the `cr_z=0` convention matches Lambert.
#[test]
fn vertical_plane_direction() -> Result<(), Error> {
    for direction in [Direction::Prograde, Direction::Retrograde] {
        properties([1.0_f64, 0.0, 0.0], [0.0, 0.0, 2.0], 1.0, direction)?;
        properties([1.0_f32, 0.0, 0.0], [0.0, 0.0, 2.0], 1.0, direction)?;
    }
    Ok(())
}
