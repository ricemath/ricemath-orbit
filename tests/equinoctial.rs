//! Fixture replay and independent round-trip properties for modified equinoctial elements.
mod common;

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
    ["r_x", "r_y", "r_z", "v_x", "v_y", "v_z"]
        .into_iter()
        .zip(components(s))
        .find_map(|(name, value)| (name == field).then_some(value))
        .ok_or(Error::NoValue { reason: "field" })
}
macro_rules! replay_tests {
    ($($test:ident: $t:ty, $counts:expr, $function:ident, $input:ident, $pick:ident $(, $mu:literal)?;)*) => {
        $(#[test]
        fn $test() {
            let r = common::replay::<$t, _>(stringify!($function), |_, field, a| {
                $function($input(a) $(, a[$mu])?).and_then(|q| $pick(q, field))
            }).unwrap();
            assert_eq!((r.rows, r.error_rows), $counts);
        })*
    };
}
replay_tests! {
    state64: f64, (96, 24), equinoctial_to_state, equinoctial, pick_s, 6;
    state32: f32, (96, 24), equinoctial_to_state, equinoctial, pick_s, 6;
    equinoctial64: f64, (138, 24), state_to_equinoctial, state, pick_q, 6;
    equinoctial32: f32, (138, 24), state_to_equinoctial, state, pick_q, 6;
    from_classical64: f64, (103, 19), classical_to_equinoctial, classical, pick_q;
    from_classical32: f32, (98, 20), classical_to_equinoctial, classical, pick_q;
    to_classical64: f64, (97, 19), equinoctial_to_classical, equinoctial, pick_c;
    to_classical32: f32, (97, 19), equinoctial_to_classical, equinoctial, pick_c;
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
    let bound = tol * a.abs().max(b.abs()).max(1e-15);
    assert!((a - b).abs() <= bound, "{a} vs {b}");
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
            let (a, b) = (pick_c(c, field).unwrap(), pick_c(back, field).unwrap());
            close(a, b, 1e-12);
        }
        for field in ["raan", "argp", "nu"] {
            let d = pick_c(c, field).unwrap() - pick_c(back, field).unwrap();
            assert!(d.sin().atan2(d.cos()).abs() <= 1e-12, "{field}: {d}");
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
    let retrograde = State {
        v: [0.0, -1.0, 0.0],
        ..s
    };
    assert!(matches!(
        state_to_equinoctial(retrograde, 1.0),
        Err(Error::NoValue { .. })
    ));
    // The same retrograde direction as classical elements: f64::PI is below true pi, so
    // tan(i/2) is finite (the fixture value row). f32::PI is above true pi.
    let near_pi = classical(&[1.0, 0.5, core::f64::consts::PI, 1.0, 2.0, 0.5]);
    let q_pi = classical_to_equinoctial(near_pi).unwrap();
    assert!(q_pi.h.abs() > 1.0e15 && q_pi.k.abs() > 1.0e15);
    let over_pi = Classical {
        p: 1.0_f32,
        e: 0.5,
        i: core::f32::consts::PI,
        raan: 1.0,
        argp: 2.0,
        nu: 0.5,
    };
    assert!(matches!(
        classical_to_equinoctial(over_pi),
        Err(Error::InvalidInput { name: "i", .. })
    ));
    assert!(matches!(
        equinoctial_to_state(Equinoctial { p: -1.0, ..q }, 1.0),
        Err(Error::InvalidInput { name: "p", .. })
    ));
}
