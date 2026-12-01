//! Fixture replay and independent physical properties of Lambert transfers.

mod common;

use ricemath_orbit::lambert::lambert;
use ricemath_orbit::vector::{cross, dot, norm, sub};
use ricemath_orbit::{Direction, Error, Float, Lambert};

fn dir(option: &str) -> Result<Direction, Error> {
    match option {
        "prograde" => Ok(Direction::Prograde),
        "retrograde" => Ok(Direction::Retrograde),
        _ => Err(Error::NoValue { reason: "direction" }),
    }
}

fn pick<T: Float>(l: &Lambert<T>, field: &str) -> Result<T, Error> {
    match field {
        "v1_x" => Ok(l.v1[0]),
        "v1_y" => Ok(l.v1[1]),
        "v1_z" => Ok(l.v1[2]),
        "v2_x" => Ok(l.v2[0]),
        "v2_y" => Ok(l.v2[1]),
        "v2_z" => Ok(l.v2[2]),
        _ => Err(Error::NoValue { reason: "field" }),
    }
}

fn replay<T: Float + core::str::FromStr>() {
    let r = common::replay::<T, _>("lambert", |o, f, a| {
        lambert(
            [a[0], a[1], a[2]],
            [a[3], a[4], a[5]],
            a[6],
            a[7],
            dir(o)?,
        )
        .and_then(|l| pick(&l, f))
    })
    .unwrap();
    assert_eq!((r.rows, r.error_rows), (164, 32));
}

#[test]
fn replay_f64() {
    replay::<f64>();
}

#[test]
fn replay_f32() {
    replay::<f32>();
}

fn cases<T: Float>() -> [([T; 3], [T; 3], T); 6] {
    let r1 = [T::ONE, T::ZERO, T::ZERO];
    let planar = [90, 135, 179, 30].map(|degrees| {
        let theta = T::from(degrees) * T::PI / T::from(180);
        (r1, [theta.cos(), theta.sin(), T::ZERO], T::TWO)
    });
    let [a, b, c, d] = planar;
    [
        a,
        b,
        c,
        d,
        (r1, [T::ZERO, T::ONE, T::ONE], T::from(3)),
        (r1, [T::ZERO, T::TWO, T::ZERO], T::ONE / T::from(10)),
    ]
}

#[test]
fn angular_momentum_and_energy() {
    for (r1, r2, tof) in cases::<f64>() {
        for direction in [Direction::Prograde, Direction::Retrograde] {
            let l = lambert(r1, r2, tof, 1.0, direction).unwrap();
            let h1 = cross(r1, l.v1);
            let h2 = cross(r2, l.v2);
            assert!(norm(sub(h1, h2)) <= 1e-11 * norm(h1));
            let e1 = dot(l.v1, l.v1) / 2.0 - 1.0 / norm(r1);
            let e2 = dot(l.v2, l.v2) / 2.0 - 1.0 / norm(r2);
            assert!((e1 - e2).abs() <= 1e-11 * e1.abs().max(e2.abs()));
            if tof < 1.0 {
                assert!(e1 > 0.0, "short transfer must be hyperbolic");
            }
        }
    }
}

#[test]
fn quarter_circle_and_long_way() {
    let r1 = [1.0_f64, 0.0, 0.0];
    let r2 = [0.0, 1.0, 0.0];
    let tof = core::f64::consts::FRAC_PI_2;
    let l = lambert(r1, r2, tof, 1.0, Direction::Prograde).unwrap();
    assert!(norm(sub(l.v1, [0.0, 1.0, 0.0])) < 1e-12);
    assert!(norm(sub(l.v2, [-1.0, 0.0, 0.0])) < 1e-12);
    let long = lambert(r1, r2, tof, 1.0, Direction::Retrograde).unwrap();
    assert!(long.v1[1] < 0.0);
    // Reversing endpoints changes the sign of cr_z and swaps the short direction.
    let reverse = lambert(r2, r1, tof, 1.0, Direction::Retrograde).unwrap();
    assert!(norm(sub(reverse.v1, l.v2.map(|v| -v))) < 1e-12);
    assert!(norm(sub(reverse.v2, l.v1.map(|v| -v))) < 1e-12);
}

#[test]
fn invalid_and_collinear_inputs() {
    let r1 = [1.0_f64, 0.0, 0.0];
    let r2 = [0.0, 1.0, 0.0];
    for collinear in [[2.0, 0.0, 0.0], [-1.0, 0.0, 0.0]] {
        assert!(matches!(
            lambert(r1, collinear, 1.0, 1.0, Direction::Prograde),
            Err(Error::NoValue { .. })
        ));
    }
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            lambert(r1, r2, bad, 1.0, Direction::Prograde),
            Err(Error::InvalidInput { name: "tof", .. })
        ));
        assert!(matches!(
            lambert(r1, r2, 1.0, bad, Direction::Prograde),
            Err(Error::InvalidInput { name: "mu", .. })
        ));
    }
    for bad in [[0.0; 3], [1.0, f64::NAN, 0.0], [0.0, 1.0, f64::INFINITY]] {
        assert!(matches!(
            lambert(bad, bad, 0.0, 0.0, Direction::Prograde),
            Err(Error::InvalidInput { name: "r1", .. })
        ));
        assert!(matches!(
            lambert(r1, bad, 0.0, 0.0, Direction::Prograde),
            Err(Error::InvalidInput { name: "r2", .. })
        ));
    }
}

#[test]
fn f32_agrees_with_f64() {
    for ((r1, r2, tof), (s1, s2, time)) in cases::<f64>().into_iter().zip(cases::<f32>()) {
        for direction in [Direction::Prograde, Direction::Retrograde] {
            let l = lambert(r1, r2, tof, 1.0, direction).unwrap();
            let s = lambert(s1, s2, time, 1.0, direction).unwrap();
            assert!(norm(sub(l.v1, s.v1.map(f64::from))) <= 1e-3 * norm(l.v1));
            assert!(norm(sub(l.v2, s.v2.map(f64::from))) <= 1e-3 * norm(l.v2));
        }
    }
}
