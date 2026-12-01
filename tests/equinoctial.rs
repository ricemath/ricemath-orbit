//! Fixture replay and independent round-trip properties for modified equinoctial elements.
mod common;

use core::str::FromStr;
use ricemath_orbit::equinoctial::{
    classical_to_equinoctial, equinoctial_to_classical, equinoctial_to_state, state_to_equinoctial,
};
use ricemath_orbit::{Classical, Equinoctial, Error, Float, State};

// Both element sets use declaration-order fixture arguments and named result fields.
macro_rules! element_adapter {
    ($make:ident, $pick:ident, $ty:ident, $($field:ident: $index:literal),+) => {
        fn $make<T: Copy>(a: &[T]) -> $ty<T> {
            $ty { $($field: a[$index]),+ }
        }
        fn $pick<T: Copy>(q: $ty<T>, field: &str) -> Result<T, Error> {
            match field {
                $(stringify!($field) => Ok(q.$field),)+
                _ => Err(Error::NoValue { reason: "field" }),
            }
        }
    };
}
element_adapter!(equinoctial, pick_q, Equinoctial, p: 0, f: 1, g: 2, h: 3, k: 4, l: 5);
element_adapter!(classical, pick_c, Classical, p: 0, e: 1, i: 2, raan: 3, argp: 4, nu: 5);
fn state<T: Copy>(a: &[T]) -> State<T> {
    State {
        r: [a[0], a[1], a[2]],
        v: [a[3], a[4], a[5]],
    }
}
fn pick_s<T: Copy>(s: State<T>, field: &str) -> Result<T, Error> {
    match field {
        "r_x" => Ok(s.r[0]),
        "r_y" => Ok(s.r[1]),
        "r_z" => Ok(s.r[2]),
        "v_x" => Ok(s.v[0]),
        "v_y" => Ok(s.v[1]),
        "v_z" => Ok(s.v[2]),
        _ => Err(Error::NoValue { reason: "field" }),
    }
}
fn replay<T: Float + FromStr>(name: &str, counts: (usize, usize)) {
    let r = common::replay::<T, _>(name, |_, field, a| match name {
        "equinoctial_to_state" => {
            equinoctial_to_state(equinoctial(a), a[6]).and_then(|s| pick_s(s, field))
        }
        "state_to_equinoctial" => {
            state_to_equinoctial(state(a), a[6]).and_then(|q| pick_q(q, field))
        }
        "classical_to_equinoctial" => {
            classical_to_equinoctial(classical(a)).and_then(|q| pick_q(q, field))
        }
        "equinoctial_to_classical" => {
            equinoctial_to_classical(equinoctial(a)).and_then(|c| pick_c(c, field))
        }
        _ => Err(Error::NoValue { reason: "function" }),
    })
    .unwrap();
    assert_eq!((r.rows, r.error_rows), counts);
}
#[test]
fn fixture_replays() {
    for (name, f64_counts, f32_counts) in [
        ("equinoctial_to_state", (96, 24), (96, 24)),
        ("state_to_equinoctial", (138, 24), (138, 24)),
        ("classical_to_equinoctial", (103, 19), (98, 20)),
        ("equinoctial_to_classical", (97, 19), (97, 19)),
    ] {
        replay::<f64>(name, f64_counts);
        replay::<f32>(name, f32_counts);
    }
}

// Independent Cartesian construction using radial and transverse classical frame vectors.
fn sample_state<T: Float>(n: u16) -> State<T> {
    let i = T::from(n) * T::from(6) / T::from(10);
    let e = T::from(n) * T::from(18) / T::from(100);
    let node = T::from(7) / T::from(10);
    let u = T::from(11) / T::from(10);
    let nu = T::from(3) / T::from(10);
    let p = T::TWO;
    let (co, so, ci, si, cu, su) = (node.cos(), node.sin(), i.cos(), i.sin(), u.cos(), u.sin());
    let radial = [co * cu - so * su * ci, so * cu + co * su * ci, su * si];
    let transverse = [-co * su - so * cu * ci, -so * su + co * cu * ci, cu * si];
    let w = T::ONE + e * nu.cos();
    let r = radial.map(|x| p / w * x);
    let v = core::array::from_fn(|j| (e * nu.sin() * radial[j] + w * transverse[j]) / p.sqrt());
    State { r, v }
}
fn components<T>(s: State<T>) -> impl Iterator<Item = T> {
    s.r.into_iter().chain(s.v)
}
fn close(a: f64, b: f64, tol: f64) {
    assert!(
        (a - b).abs() <= tol * a.abs().max(b.abs()).max(1e-15),
        "{a} vs {b}"
    );
}
#[test]
fn state_round_trips_and_precision() {
    for n in 0..6 {
        let s = sample_state::<f64>(n);
        let q = state_to_equinoctial(s, 1.0).unwrap();
        let restored = equinoctial_to_state(q, 1.0).unwrap();
        for (a, b) in components(s).zip(components(restored)) {
            close(a, b, 1e-12);
        }
        let s32 = sample_state::<f32>(n);
        let q32 = state_to_equinoctial(s32, 1.0).unwrap();
        let restored32 = equinoctial_to_state(q32, 1.0).unwrap();
        for (a, b) in components(s).zip(components(restored32)) {
            close(a, f64::from(b), 1e-4);
        }
        for field in ["p", "f", "g", "h", "k", "l"] {
            // Circular eccentricity components have an absolute rounding floor.
            let a = pick_q(q, field).unwrap();
            let b = f64::from(pick_q(q32, field).unwrap());
            assert!((a - b).abs() <= 1e-4 * a.abs().max(1.0));
        }
    }
}
fn angle_close(a: f64, b: f64) {
    let d = (a - b).sin().atan2((a - b).cos());
    assert!(d.abs() <= 1e-12, "{a} vs {b}");
}
#[test]
fn classical_round_trips() {
    for (e, i, raan, argp, nu) in [
        (0.02, 0.02, 0.3, 0.8, -2.0),
        (0.2, 0.7, 5.9, 5.8, 2.5),
        (0.5, 1.5, 2.0, 3.0, -0.1),
        (0.9, 2.9, 4.0, 0.1, 0.7),
        (1.2, 2.0, 0.1, 6.0, 0.5),
    ] {
        let c = classical(&[2.0, e, i, raan, argp, nu]);
        let back = equinoctial_to_classical(classical_to_equinoctial(c).unwrap()).unwrap();
        for field in ["p", "e", "i"] {
            close(
                pick_c(c, field).unwrap(),
                pick_c(back, field).unwrap(),
                1e-12,
            );
        }
        for field in ["raan", "argp", "nu"] {
            angle_close(pick_c(c, field).unwrap(), pick_c(back, field).unwrap());
        }
    }
}
#[test]
fn circular_equatorial_and_domain_rules() {
    let s = State {
        r: [1.0_f64, 0.0, 0.0],
        v: [0.0, 1.0, 0.0],
    };
    let q = state_to_equinoctial(s, 1.0).unwrap();
    for field in ["f", "g", "h", "k", "l"] {
        assert!(pick_q(q, field).unwrap().abs() <= 1e-15);
    }
    assert!(matches!(
        state_to_equinoctial(
            State {
                v: [0.0, -1.0, 0.0],
                ..s
            },
            1.0
        ),
        Err(Error::NoValue { .. })
    ));
    let c = classical(&[1.0, 0.0, core::f64::consts::PI, 0.0, 0.0, 0.0]);
    assert!(matches!(
        classical_to_equinoctial(c),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        equinoctial_to_state(Equinoctial { p: -1.0, ..q }, 1.0),
        Err(Error::InvalidInput { name: "p", .. })
    ));
}
