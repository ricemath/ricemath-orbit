//! Grid tests of the Kepler solvers and the Lambert solver (mutation row 7).
//!
//! No reference value is typed: the Kepler roots are checked by the residual of the exact
//! equation, and the `f32` roots by the `f64` root of the same input; the Lambert velocities are
//! checked by propagating `(r1, v1)` over the time of flight with `propagate`, which shares no
//! code with the Lambert time equation.

use ricemath_orbit::lambert::{lambert, lambert_multi};
use ricemath_orbit::{
    Direction, State, eccentric_from_mean, hyperbolic_from_mean, mean_from_eccentric,
    mean_from_hyperbolic, propagate,
};

const ECCENTRICITIES: [f64; 9] = [0.001, 0.1, 0.3, 0.5, 0.7, 0.9, 0.99, 0.999, 0.999_999];

fn means() -> impl Iterator<Item = f64> {
    (1..=64).map(|k| f64::from(k) * core::f64::consts::PI / 64.0 - 1.0e-3)
}

/// The nearest `f32` of a decimal print of `x` (no `as` cast).
fn narrow(x: f64) -> f32 {
    x.to_string().parse().unwrap()
}

fn f32_close(got: f32, want: f64) {
    let tol = 4.0 * f64::from(f32::EPSILON) * want.abs().max(1.0e-30);
    assert!(
        (f64::from(got) - want).abs() <= tol,
        "f32 {got} vs f64 {want}"
    );
}

#[test]
fn eccentric_roots_meet_the_equation_on_a_grid() {
    for e in ECCENTRICITIES {
        for m in means() {
            for sign in [1.0, -1.0] {
                let mean = sign * m;
                let root = eccentric_from_mean(mean, e).unwrap();
                let back = mean_from_eccentric(root, e).unwrap();
                assert!(
                    (back - mean).abs() <= 8.0 * f64::EPSILON * mean.abs().max(1.0),
                    "e {e} M {mean}: E {root} gives {back}"
                );
                assert_eq!(root.is_sign_negative(), mean.is_sign_negative());
                let root32 = eccentric_from_mean(narrow(mean), narrow(e)).unwrap();
                let exact = eccentric_from_mean(f64::from(narrow(mean)), f64::from(narrow(e)));
                f32_close(root32, exact.unwrap());
            }
        }
    }
}

#[test]
fn eccentric_roots_near_one_half_turn_and_tiny_means() {
    for e in ECCENTRICITIES {
        for mean in [1.0e-12, 1.0e-6, core::f64::consts::PI - 1.0e-9, 3.0, 2.9] {
            let root = eccentric_from_mean(mean, e);
            let Ok(root) = root else {
                panic!("e {e} M {mean}: {root:?}");
            };
            let back = mean_from_eccentric(root, e).unwrap();
            assert!(
                (back - mean).abs() <= 8.0 * f64::EPSILON * mean,
                "e {e} M {mean}"
            );
        }
    }
}

#[test]
fn hyperbolic_roots_meet_the_equation_on_a_grid() {
    for e in [1.000_001, 1.001, 1.1, 1.5, 2.0, 5.0, 30.0] {
        for k in -40..=40 {
            let mean = libm::exp(f64::from(k) * 0.5) * 1.0e-3;
            let root = hyperbolic_from_mean(mean, e).unwrap();
            let back = mean_from_hyperbolic(root, e).unwrap();
            assert!(
                (back - mean).abs() <= 8.0 * f64::EPSILON * mean,
                "e {e} M {mean}: H {root} gives {back}"
            );
            let neg = hyperbolic_from_mean(-mean, e).unwrap();
            assert_eq!(neg.to_bits(), (-root).to_bits());
            let root32 = hyperbolic_from_mean(narrow(mean), narrow(e)).unwrap();
            let exact = hyperbolic_from_mean(f64::from(narrow(mean)), f64::from(narrow(e)));
            f32_close(root32, exact.unwrap());
        }
    }
}

fn check_transfer(r1: [f64; 3], r2: [f64; 3], tof: f64, v1: [f64; 3], v2: [f64; 3]) {
    let end = propagate(State { r: r1, v: v1 }, tof, 1.0).unwrap();
    let scale = r2.iter().map(|x| x.abs()).fold(1.0, f64::max);
    for (g, w) in end.r.into_iter().zip(r2) {
        assert!(
            (g - w).abs() <= 1.0e-8 * scale,
            "r {:?} vs {r2:?} (tof {tof})",
            end.r
        );
    }
    let vscale = v2.iter().map(|x| x.abs()).fold(1.0, f64::max);
    for (g, w) in end.v.into_iter().zip(v2) {
        assert!(
            (g - w).abs() <= 1.0e-8 * vscale,
            "v {:?} vs {v2:?} (tof {tof})",
            end.v
        );
    }
}

fn targets() -> impl Iterator<Item = [f64; 3]> {
    [
        10.0_f64, 60.0, 90.0, 120.0, 170.0, 179.0, 181.0, 200.0, 270.0, 350.0,
    ]
    .into_iter()
    .flat_map(|deg| {
        let a = deg.to_radians();
        [1.0, 1.7, 0.4].map(|r| [r * libm::cos(a), r * libm::sin(a), 0.1 * r])
    })
}

#[test]
fn zero_revolution_transfers_reach_the_target() {
    let r1 = [1.0, 0.0, 0.0];
    for r2 in targets() {
        for direction in [Direction::Prograde, Direction::Retrograde] {
            for tof in [0.1, 0.5, 1.0, 2.0, 4.0, 9.0, 30.0] {
                let got = lambert(r1, r2, tof, 1.0, direction).unwrap();
                check_transfer(r1, r2, tof, got.v1, got.v2);
            }
        }
    }
}

#[test]
fn multi_revolution_transfers_reach_the_target() {
    let r1 = [1.0, 0.0, 0.0];
    let mut solved = 0;
    for r2 in targets() {
        for revs in [1_u32, 2] {
            let base = f64::from(revs) * core::f64::consts::TAU;
            for tof in [base * 1.3, base * 2.0, base * 4.0] {
                for right in [false, true] {
                    match lambert_multi(r1, r2, tof, 1.0, Direction::Prograde, revs, right) {
                        Ok(got) => {
                            check_transfer(r1, r2, tof, got.v1, got.v2);
                            solved += 1;
                        }
                        Err(error) => assert_eq!(
                            error,
                            ricemath_orbit::Error::NoValue {
                                reason: "time below multi-revolution minimum"
                            }
                        ),
                    }
                }
            }
        }
    }
    assert!(solved >= 200, "only {solved} transfers solved");
}
