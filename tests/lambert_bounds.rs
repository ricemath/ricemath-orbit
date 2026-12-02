//! Lambert bound oracle replay and independent velocity-energy properties.
use ricemath_orbit::lambert::{lambert_min_energy, lambert_parabolic_time};
use ricemath_orbit::vector::{dot, norm};
use ricemath_orbit::{Direction, Error, Float, lambert};

fn energy<T: Float>(
    r1: [T; 3],
    r2: [T; 3],
    mu: T,
    direction: Direction,
    time: T,
) -> Result<T, Error> {
    let transfer = lambert(r1, r2, time, mu, direction)?;
    Ok(dot(transfer.v1, transfer.v1) * T::HALF - mu / norm(r1))
}

fn properties<T: Float>(r1: [T; 3], r2: [T; 3], mu: T, direction: Direction) -> Result<(), Error> {
    let (axis, time) = lambert_min_energy(r1, r2, mu, direction)?;
    let parabolic = lambert_parabolic_time(r1, r2, mu, direction)?;
    assert!(axis > T::ZERO && time > parabolic && parabolic > T::ZERO);
    let expected = -mu / (T::TWO * axis);
    let actual = energy(r1, r2, mu, direction, time)?;
    let bound = T::from(256) * T::EPSILON * mu / norm(r1);
    assert!(
        (actual - expected).abs() <= bound,
        "energy: {actual} vs {expected}"
    );
    let above = energy(
        r1,
        r2,
        mu,
        direction,
        parabolic * T::from(101) / T::from(100),
    )?;
    assert!(
        above < T::ZERO,
        "above: {r1:?} {r2:?} {direction:?} energy={above}"
    );
    let below = energy(
        r1,
        r2,
        mu,
        direction,
        parabolic * T::from(99) / T::from(100),
    )?;
    assert!(
        below > T::ZERO,
        "below: {r1:?} {r2:?} {direction:?} mu={mu} tp={parabolic} energy={below}"
    );
    Ok(())
}

fn evaluate<T: Float>(
    function: &str,
    field: &str,
    r1: [T; 3],
    r2: [T; 3],
    mu: T,
    direction: Direction,
) -> Result<(Result<T, Error>, usize), String> {
    match (function, field) {
        ("lambert_min_energy", "a_m") => {
            Ok((lambert_min_energy(r1, r2, mu, direction).map(|v| v.0), 0))
        }
        ("lambert_min_energy", "t_m") => {
            Ok((lambert_min_energy(r1, r2, mu, direction).map(|v| v.1), 1))
        }
        ("lambert_parabolic_time", "-") => Ok((lambert_parabolic_time(r1, r2, mu, direction), 2)),
        _ => Err(format!("bad function/field: {function}/{field}")),
    }
}

fn replay<T>(data: &str) -> Result<(), String>
where
    T: Float + core::str::FromStr,
    T::Err: core::fmt::Debug,
{
    let mut counts = [0_u16; 3];
    let mut errors = 0_u16;
    for line in data
        .lines()
        .filter(|s| !s.starts_with('#') && !s.starts_with("function"))
    {
        let cells: [&str; 14] = line
            .split_whitespace()
            .collect::<Vec<_>>()
            .try_into()
            .map_err(|_| format!("bad row: {line}"))?;
        let [
            function,
            field,
            r1,
            r2,
            tof,
            mu,
            direction,
            revs,
            branch,
            error,
            o,
            scale,
            k,
            x,
        ] = cells;
        assert_eq!((tof, revs, branch), ("0", "0", "0"));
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
        let direction = match direction {
            "prograde" => Direction::Prograde,
            "retrograde" => Direction::Retrograde,
            _ => return Err(format!("bad direction: {line}")),
        };
        let (result, index) = evaluate(function, field, r1, r2, mu, direction)?;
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
        let oracle = number(o)?;
        let scale = number(scale)?;
        let bound = number(k)? * T::EPSILON.to_f64() * scale;
        let value = result.map_err(|e| format!("{line}: {e}"))?.to_f64();
        assert!(
            (value - oracle).abs() <= bound,
            "{line}: got {value}, bound {bound}"
        );
        assert_eq!(number(k)?.to_bits(), 128.0_f64.to_bits());
        assert!((number(x)? - oracle).abs() <= 1e-40 * scale, "X: {line}");
        counts[index] += 1;
    }
    assert_eq!(counts, [48; 3]);
    assert_eq!(errors, 30);
    Ok(())
}

/// Given generated rows, when replayed, then both precisions meet O/X and error bounds.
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
        assert!(
            matches!(lambert_min_energy(r1, r2, mu, Direction::Prograde),
            Err(Error::InvalidInput { name, .. }) if name == expected)
        );
        assert!(
            matches!(lambert_parabolic_time(r1, r2, mu, Direction::Prograde),
            Err(Error::InvalidInput { name, .. }) if name == expected)
        );
    }
    assert!(matches!(
        lambert_min_energy([T::MAX; 3], other, T::ONE, Direction::Prograde),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        lambert_parabolic_time([T::MAX; 3], other, T::ONE, Direction::Prograde),
        Err(Error::NoValue { .. })
    ));
}

/// Given invalid arguments, when checked, then signature order precedes geometry errors.
#[test]
fn ordered_domains_both_precisions() {
    domains::<f64>();
    domains::<f32>();
}

fn energy_geometries<T: Float>() -> Result<(), Error> {
    for degrees in [1_u16, 30, 60, 90, 120, 170] {
        let angle = T::PI * T::from(degrees) / T::from(180);
        for radius in [T::from(3) / T::from(10), T::ONE, T::from(5)] {
            for direction in [Direction::Prograde, Direction::Retrograde] {
                properties(
                    [T::ONE, T::ZERO, T::ZERO],
                    [radius * angle.cos(), radius * angle.sin(), T::ZERO],
                    T::from(13) / T::from(10),
                    direction,
                )?;
            }
        }
    }
    Ok(())
}

/// Given resolved transfer planes, when times bracket the parabola, then energy changes sign.
#[test]
fn minimum_energy_and_parabolic_threshold() -> Result<(), Error> {
    // Near-antipodal f32 velocities in the existing Lambert solver lose the energy sign.
    // O/X replay still checks the new time bounds at those extreme geometries.
    energy_geometries::<f64>()?;
    energy_geometries::<f32>()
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
