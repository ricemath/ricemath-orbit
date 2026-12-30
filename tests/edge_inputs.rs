//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_orbit::classical::{Delaunay, classical_to_delaunay, delaunay_to_classical};
use ricemath_orbit::covariance::{
    propagate_covariance, propagate_covariance_with_noise, state_transition_matrix,
};
use ricemath_orbit::kepler::{time_of_flight, true_at_time};
use ricemath_orbit::lambert::{lambert_min_energy, lambert_multi, lambert_parabolic_time};
use ricemath_orbit::lambert_izzo::{lambert_izzo, lambert_izzo_multi};
use ricemath_orbit::low_thrust::{
    constant_acceleration_time, edelbaum_delta_v, edelbaum_start_yaw, ground_track_shift,
    oberth_excess_speed, repeat_ground_track_semi_major_axis,
};
use ricemath_orbit::relative::{
    cw_propagate, cw_state_transition, cw_two_impulse, hill_drift_per_orbit, hill_drift_rate,
};
use ricemath_orbit::three_body::{
    cr3bp_acceleration, cr3bp_angular_rate, cr3bp_from_si, cr3bp_mass_ratio, cr3bp_time_from_si,
    cr3bp_time_to_si, cr3bp_to_si, jacobi_constant, lagrange_points,
};
use ricemath_orbit::*;
use std::panic::catch_unwind;

// not here: error_kind: a function of the C library only; it takes an error code, not a number
// not here: error_kind_name: a function of the C library only; it gives a text
// not here: note_text: a function of the C library only; it gives a text
// not here: version: a function of the C library only; it gives a text

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

const MU: f64 = 398_600.441_8;
const J2: f64 = 1.082_63e-3;
const R_EQ: f64 = 6378.137;

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// The second form of `run`, for a function that has no error type and whose documentation gives
/// NaN for a NaN input (the vector helpers). It must not panic.
fn run_nan<R: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> R) {
    let result = catch_unwind(AssertUnwindSafe(call));
    assert!(result.is_ok(), "panic in {name}{a:?}");
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

/// The sweep for the functions that permit NaN in and out.
fn sweep_nan<const N: usize, R: Debug>(name: &str, good: [f64; N], call: impl Fn([f64; N]) -> R) {
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run_nan(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

macro_rules! sweeps_nan {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep_nan(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

fn classical(p: f64, e: f64, i: f64, raan: f64, argp: f64, nu: f64) -> Classical<f64> {
    Classical {
        p,
        e,
        i,
        raan,
        argp,
        nu,
    }
}

fn state(x: f64, y: f64, z: f64, u: f64, v: f64, w: f64) -> State<f64> {
    State {
        r: [x, y, z],
        v: [u, v, w],
    }
}

fn diagonal(s: f64) -> [[f64; 6]; 6] {
    let mut m = [[0.0; 6]; 6];
    for (i, row) in m.iter_mut().enumerate() {
        row[i] = s;
    }
    m
}

#[test]
fn anomalies_and_kepler() {
    sweeps! {
        true_from_eccentric(a = 0.7, e = 0.3) => true_from_eccentric(a, e);
        eccentric_from_true(a = 0.7, e = 0.3) => eccentric_from_true(a, e);
        mean_from_eccentric(a = 0.7, e = 0.3) => mean_from_eccentric(a, e);
        true_from_hyperbolic(a = 0.5, e = 1.5) => true_from_hyperbolic(a, e);
        hyperbolic_from_true(a = 0.5, e = 1.5) => hyperbolic_from_true(a, e);
        mean_from_hyperbolic(a = 0.5, e = 1.5) => mean_from_hyperbolic(a, e);
        eccentric_from_mean(m = 1.0, e = 0.3) => eccentric_from_mean(m, e);
        hyperbolic_from_mean(m = 1.0, e = 1.5) => hyperbolic_from_mean(m, e);
        true_from_mean(m = 1.0, e = 0.3) => true_from_mean(m, e);
        parabolic_mean_from_true(nu = 0.5) => parabolic_mean_from_true(nu);
        true_from_parabolic_mean(m = 0.5) => true_from_parabolic_mean(m);
        time_of_flight(p = 7000.0, e = 0.1, n1 = 0.1, n2 = 1.0, mu = MU) => time_of_flight(p, e, n1, n2, mu);
        true_at_time(p = 7000.0, e = 0.1, n0 = 0.1, dt = 100.0, mu = MU) => true_at_time(p, e, n0, dt, mu);
        stumpff_c2(psi = 0.5) => stumpff_c2(psi);
        stumpff_c3(psi = 0.5) => stumpff_c3(psi);
        universal_anomaly(r0 = 7000.0, rv0 = 0.0, alpha = 1.0e-4, dt = 100.0, mu = MU) => universal_anomaly(r0, rv0, alpha, dt, mu);
    }
}

#[test]
fn element_conversions() {
    sweeps! {
        classical_to_state(p = 7000.0, e = 0.1, i = 0.5, o = 0.3, w = 0.2, n = 0.4, mu = MU) => classical_to_state(classical(p, e, i, o, w, n), mu);
        state_to_classical(x = 7000.0, y = 0.0, z = 100.0, u = 0.0, v = 7.5, w = 1.0, mu = MU) => state_to_classical(state(x, y, z, u, v, w), mu);
        classical_to_delaunay(p = 7000.0, e = 0.1, i = 0.5, o = 0.3, w = 0.2, n = 0.4, mu = MU) => classical_to_delaunay(classical(p, e, i, o, w, n), mu);
        delaunay_to_classical(l = 52_800.0, g = 52_500.0, h = 46_000.0, a = 0.3, b = 0.2, c = 0.1, mu = MU) => delaunay_to_classical(Delaunay { big_l: l, big_g: g, big_h: h, l: a, g: b, h: c }, mu);
        classical_to_equinoctial(p = 7000.0, e = 0.1, i = 0.5, o = 0.3, w = 0.2, n = 0.4) => classical_to_equinoctial(classical(p, e, i, o, w, n));
        equinoctial_to_classical(p = 7000.0, f = 0.05, g = 0.05, h = 0.1, k = 0.1, l = 0.4) => equinoctial_to_classical(Equinoctial { p, f, g, h, k, l });
        equinoctial_to_state(p = 7000.0, f = 0.05, g = 0.05, h = 0.1, k = 0.1, l = 0.4, mu = MU) => equinoctial_to_state(Equinoctial { p, f, g, h, k, l }, mu);
        state_to_equinoctial(x = 7000.0, y = 0.0, z = 100.0, u = 0.0, v = 7.5, w = 1.0, mu = MU) => state_to_equinoctial(state(x, y, z, u, v, w), mu);
        flight_path_angle(e = 0.1, nu = 0.4) => classical::flight_path_angle(e, nu);
        radius_at_true(p = 7000.0, e = 0.1, nu = 0.4) => classical::radius_at_true(p, e, nu);
        speed_at_true(p = 7000.0, e = 0.1, nu = 0.4, mu = MU) => classical::speed_at_true(p, e, nu, mu);
        true_at_radius(p = 7000.0, e = 0.1, r = 7200.0) => classical::true_at_radius(p, e, r);
        mean_longitude_from_true(f = 0.05, g = 0.05, l = 0.4) => equinoctial::mean_longitude_from_true(f, g, l);
        eccentric_longitude_from_mean(f = 0.05, g = 0.05, l = 0.4) => equinoctial::eccentric_longitude_from_mean(f, g, l);
        true_longitude_from_mean(f = 0.05, g = 0.05, l = 0.4) => equinoctial::true_longitude_from_mean(f, g, l);
    }
}

#[test]
fn j2_maneuvers_and_propagation() {
    sweeps! {
        j2_rates(a = 7000.0, e = 0.01, i = 0.9, mu = MU, j = J2, r = R_EQ) => j2_rates(a, e, i, mu, j, r);
        nodal_period(a = 7000.0, e = 0.01, i = 0.9, mu = MU, j = J2, r = R_EQ) => j2::nodal_period(a, e, i, mu, j, r);
        apsidal_period(a = 7000.0, e = 0.01, i = 0.9, mu = MU, j = J2, r = R_EQ) => j2::apsidal_period(a, e, i, mu, j, r);
        sun_synchronous_inclination(a = 7000.0, e = 0.01, d = 1.99e-7, mu = MU, j = J2, r = R_EQ) => sun_synchronous_inclination(a, e, d, mu, j, r);
        sun_synchronous_semi_major_axis(e = 0.01, i = 1.7, d = 1.99e-7, mu = MU, j = J2, r = R_EQ) => j2::sun_synchronous_semi_major_axis(e, i, d, mu, j, r);
        hohmann(r1 = 7000.0, r2 = 10_000.0, mu = MU) => hohmann(r1, r2, mu);
        bielliptic(r1 = 7000.0, rb = 20_000.0, r2 = 10_000.0, mu = MU) => bielliptic(r1, rb, r2, mu);
        plane_change(v = 7.5, angle = 0.1) => plane_change(v, angle);
        combined_plane_change(v1 = 7.5, v2 = 8.0, angle = 0.1) => combined_plane_change(v1, v2, angle);
        departure_delta_v(r = 7000.0, v = 2.0, mu = MU) => maneuver::departure_delta_v(r, v, mu);
        phasing(r = 7000.0, phase = 0.5, mu = MU) => maneuver::phasing(r, phase, 2, mu);
        rendezvous_phase_angle(r1 = 7000.0, r2 = 10_000.0, mu = MU) => maneuver::rendezvous_phase_angle(r1, r2, mu);
        propagate(x = 7000.0, y = 0.0, z = 100.0, u = 0.0, v = 7.5, w = 1.0, dt = 100.0, mu = MU) => propagate(state(x, y, z, u, v, w), dt, mu);
        propagate_j2_secular(p = 7000.0, e = 0.1, i = 0.5, o = 0.3, w = 0.2, n = 0.4, dt = 100.0, mu = MU, j = J2, r = R_EQ) => propagate::propagate_j2_secular(classical(p, e, i, o, w, n), dt, mu, j, r);
    }
}

#[test]
fn lambert_family() {
    let up = |a: f64, b: f64, c: f64| [a, b, c];
    sweeps! {
        lambert(a = 7000.0, b = 0.0, c = 0.0, d = 0.0, e = 8000.0, f = 1000.0, t = 3000.0, mu = MU) => lambert(up(a, b, c), up(d, e, f), t, mu, Direction::Prograde);
        lambert_multi(a = 7000.0, b = 0.0, c = 0.0, d = 0.0, e = 8000.0, f = 1000.0, t = 30_000.0, mu = MU) => lambert_multi(up(a, b, c), up(d, e, f), t, mu, Direction::Retrograde, 1, true);
        lambert_min_energy(a = 7000.0, b = 0.0, c = 0.0, d = 0.0, e = 8000.0, f = 1000.0, mu = MU) => lambert_min_energy(up(a, b, c), up(d, e, f), mu, Direction::Prograde);
        lambert_parabolic_time(a = 7000.0, b = 0.0, c = 0.0, d = 0.0, e = 8000.0, f = 1000.0, mu = MU) => lambert_parabolic_time(up(a, b, c), up(d, e, f), mu, Direction::Prograde);
        lambert_izzo(a = 7000.0, b = 0.0, c = 0.0, d = 0.0, e = 8000.0, f = 1000.0, t = 3000.0, mu = MU) => lambert_izzo(up(a, b, c), up(d, e, f), t, mu, Direction::Prograde);
        lambert_izzo_multi(a = 7000.0, b = 0.0, c = 0.0, d = 0.0, e = 8000.0, f = 1000.0, t = 30_000.0, mu = MU) => lambert_izzo_multi(up(a, b, c), up(d, e, f), t, mu, Direction::Prograde, 1, false);
    }
}

#[test]
fn low_thrust_relative_and_three_body() {
    sweeps! {
        edelbaum_delta_v(a = 7.5, b = 7.0, c = 0.1) => edelbaum_delta_v(a, b, c);
        edelbaum_start_yaw(a = 7.5, b = 7.0, c = 0.1) => edelbaum_start_yaw(a, b, c);
        constant_acceleration_time(dv = 1.0, a = 0.001) => constant_acceleration_time(dv, a);
        oberth_excess_speed(v = 2.0, dv = 1.0, rp = 7000.0, mu = MU) => oberth_excess_speed(v, dv, rp, mu);
        ground_track_shift(period = 5400.0, omega = 7.292e-5) => ground_track_shift(period, omega);
        repeat_ground_track_semi_major_axis(omega = 7.292e-5, mu = MU) => repeat_ground_track_semi_major_axis(15, 1, omega, mu);
        cw_state_transition(n = 0.001, t = 100.0) => cw_state_transition(n, t);
        cw_propagate(a = 1.0, b = 2.0, c = 3.0, d = 0.1, e = 0.2, f = 0.3, n = 0.001, t = 100.0) => cw_propagate([a, b, c], [d, e, f], n, t);
        cw_two_impulse(a = 1.0, b = 2.0, c = 3.0, d = 0.1, e = 0.2, f = 0.3, n = 0.001, t = 1000.0) => cw_two_impulse([a, b, c], [d, e, f], n, t);
        hill_drift_per_orbit(da = 1.0) => hill_drift_per_orbit(da);
        hill_drift_rate(n = 0.001, da = 1.0) => hill_drift_rate(n, da);
        cr3bp_mass_ratio(a = 5.97e24, b = 7.3e22) => cr3bp_mass_ratio(a, b);
        cr3bp_acceleration(a = 0.5, b = 0.1, c = 0.1, d = 0.1, e = 0.1, f = 0.1, m = 0.012) => cr3bp_acceleration([a, b, c], [d, e, f], m);
        jacobi_constant(a = 0.5, b = 0.1, c = 0.1, d = 0.1, e = 0.1, f = 0.1, m = 0.012) => jacobi_constant([a, b, c], [d, e, f], m);
        lagrange_points(m = 0.012) => lagrange_points(m);
        cr3bp_angular_rate(mu = 403_500.0, a = 384_400.0) => cr3bp_angular_rate(mu, a);
        cr3bp_to_si(x = 0.5, y = 0.1, z = 0.1, u = 0.1, v = 0.1, w = 0.1, a = 384_400.0, n = 2.66e-6) => cr3bp_to_si(state(x, y, z, u, v, w), a, n);
        cr3bp_from_si(x = 5000.0, y = 100.0, z = 100.0, u = 0.1, v = 0.1, w = 0.1, a = 384_400.0, n = 2.66e-6) => cr3bp_from_si(state(x, y, z, u, v, w), a, n);
        cr3bp_time_to_si(t = 1.0, n = 2.66e-6) => cr3bp_time_to_si(t, n);
        cr3bp_time_from_si(t = 1.0, n = 2.66e-6) => cr3bp_time_from_si(t, n);
    }
}

#[test]
fn covariance() {
    sweeps! {
        state_transition_matrix(x = 7000.0, y = 0.0, z = 100.0, u = 0.0, v = 7.5, w = 1.0, dt = 100.0, mu = MU) => state_transition_matrix(state(x, y, z, u, v, w), dt, mu);
        propagate_covariance(x = 7000.0, y = 0.0, z = 100.0, u = 0.0, v = 7.5, w = 1.0, s = 1.0, dt = 100.0, mu = MU) => propagate_covariance(state(x, y, z, u, v, w), diagonal(s), dt, mu);
        propagate_covariance_with_noise(x = 7000.0, y = 0.0, z = 100.0, u = 0.0, v = 7.5, w = 1.0, s = 1.0, q = 0.01, dt = 100.0, mu = MU) => propagate_covariance_with_noise(state(x, y, z, u, v, w), diagonal(s), diagonal(q), dt, mu);
    }
}

#[test]
fn vector_helpers_permit_nan() {
    // The vector helpers have no error type: a NaN in gives a NaN out, and they never panic.
    sweeps_nan! {
        add(a = 1.0, b = 2.0, c = 3.0, d = 4.0) => vector::add([a, b, c], [d, a, b]);
        sub(a = 1.0, b = 2.0, c = 3.0, d = 4.0) => vector::sub([a, b, c], [d, a, b]);
        scale(a = 1.0, b = 2.0, c = 3.0, d = 4.0) => vector::scale(d, [a, b, c]);
        dot(a = 1.0, b = 2.0, c = 3.0, d = 4.0) => vector::dot([a, b, c], [d, a, b]);
        cross(a = 1.0, b = 2.0, c = 3.0, d = 4.0) => vector::cross([a, b, c], [d, a, b]);
        norm(a = 1.0, b = 2.0, c = 3.0) => vector::norm([a, b, c]);
    }
}

#[test]
fn whole_numbers_and_wrong_text() {
    for revs in [0, 1, u32::MAX] {
        for days in [0, 1, u32::MAX] {
            let r = catch_unwind(|| repeat_ground_track_semi_major_axis(revs, days, 7.292e-5, MU));
            assert!(
                r.is_ok(),
                "panic in repeat_ground_track_semi_major_axis({revs}, {days})"
            );
            if let Ok(Ok(a)) = r {
                assert!(
                    !a.is_nan(),
                    "repeat_ground_track_semi_major_axis({revs}, {days}) gave NaN"
                );
            }
        }
        let r = catch_unwind(|| maneuver::phasing(7000.0, 0.5, revs, MU));
        assert!(r.is_ok(), "panic in phasing({revs})");
        let r = catch_unwind(|| {
            lambert_multi(
                [7000.0, 0.0, 0.0],
                [0.0, 8000.0, 0.0],
                3000.0,
                MU,
                Direction::Prograde,
                revs,
                false,
            )
        });
        assert!(r.is_ok(), "panic in lambert_multi({revs})");
        let r = catch_unwind(|| {
            lambert_izzo_multi(
                [7000.0, 0.0, 0.0],
                [0.0, 8000.0, 0.0],
                3000.0,
                MU,
                Direction::Prograde,
                revs,
                true,
            )
        });
        assert!(r.is_ok(), "panic in lambert_izzo_multi({revs})");
    }
}

#[test]
fn wrong_text_and_the_orbit_model() {
    // Lines of the wrong length, empty lines and bytes that are not digits: an error or a number, no panic.
    for text in [
        "",
        "1",
        "1 ",
        "-",
        "9999999999",
        "\u{e9}\u{e9}\u{e9}",
        &"x".repeat(200),
        &"1".repeat(69),
    ] {
        let r = catch_unwind(|| tle::tle_checksum(text));
        assert!(r.is_ok(), "panic in tle_checksum({text:?})");
        for other in ["", text] {
            let r = catch_unwind(|| tle::parse_tle(text, other));
            assert!(r.is_ok(), "panic in parse_tle({text:?}, {other:?})");
        }
    }
    let line1 = "1 00005U 58002B   00179.78495062  .00000023  00000-0  28098-4 0  4753";
    let line2 = "2 00005  34.2682 348.7242 1859667 331.7664  19.3264 10.82419157413667";
    let model = sgp4_init(
        &tle::parse_tle(line1, line2).unwrap(),
        GravityConstants::default(),
    );
    let model = model.expect("sgp4_init fails on the good TLE");
    for minutes in SPECIAL {
        let r = catch_unwind(AssertUnwindSafe(|| sgp4_propagate(&model, minutes)));
        let r = r.unwrap_or_else(|_| panic!("panic in sgp4_propagate({minutes})"));
        if let Ok(s) = r {
            assert!(
                !format!("{s:?}").contains("NaN"),
                "sgp4_propagate({minutes}) gave {s:?}"
            );
        }
    }
    for cut in 0..line2.len() {
        let r = catch_unwind(|| tle::parse_tle(line1, line2.get(..cut).unwrap_or("")));
        assert!(r.is_ok(), "panic in parse_tle with a line of {cut} bytes");
        let r = catch_unwind(|| tle::parse_tle(line1.get(..cut).unwrap_or(""), line2));
        assert!(
            r.is_ok(),
            "panic in parse_tle with a first line of {cut} bytes"
        );
    }
    // sgp4_init takes a parsed set of elements, so its edge inputs are the lines above.
    let _ = sgp4_init;
}
