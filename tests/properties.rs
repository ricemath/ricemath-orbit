//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_orbit::classical::{Delaunay, classical_to_delaunay, delaunay_to_classical};
use ricemath_orbit::kepler::{time_of_flight, true_at_time};
use ricemath_orbit::low_thrust::{edelbaum_delta_v, repeat_ground_track_semi_major_axis};
use ricemath_orbit::relative::{cw_propagate, hill_drift_per_orbit};
use ricemath_orbit::three_body::{
    cr3bp_from_si, cr3bp_time_from_si, cr3bp_time_to_si, cr3bp_to_si,
};
use ricemath_orbit::*;

const CASES: u32 = 2000;
const MU: f64 = 398_600.441_8;
const J2: f64 = 1.082_63e-3;
const R_EQ: f64 = 6378.137;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

/// Like `close`, with a tolerance that is relative to the larger of `want` and 1.
fn near(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs().max(1.0),
        "{what}: {got:e}, not {want:e}"
    );
}

fn near_vector(what: &str, got: [f64; 3], want: [f64; 3], tolerance: f64) {
    let scale = vector::norm(want).max(1.0);
    let miss = vector::norm(vector::sub(got, want));
    assert!(miss <= tolerance * scale, "{what}: {got:?}, not {want:?}");
}

#[test]
fn eccentric_and_true_anomaly_are_inverse_functions() {
    law(13, [(-3.0, 3.0), (0.0, 0.9)], |[big_e, e]| {
        let nu = true_from_eccentric(big_e, e).unwrap();
        let back = eccentric_from_true(nu, e).unwrap();
        near("eccentric anomaly", back, big_e, 1e-11);
    });
}

#[test]
fn anomaly_conversions_are_inverse_functions() {
    law(17, [(-3.0, 3.0), (0.0, 0.9)], |[big_e, e]| {
        let mean = mean_from_eccentric(big_e, e).unwrap();
        near("kepler residual", mean, big_e - e * big_e.sin(), 1e-12);
    });
    law(19, [(-2.0, 2.0), (1.1, 3.0)], |[h, e]| {
        let nu = true_from_hyperbolic(h, e).unwrap();
        near(
            "hyperbolic anomaly",
            hyperbolic_from_true(nu, e).unwrap(),
            h,
            1e-10,
        );
    });
}

#[test]
fn kepler_solutions_return_the_mean_anomaly() {
    law(23, [(-3.0, 3.0), (0.0, 0.9)], |[m, e]| {
        let big_e = eccentric_from_mean(m, e).unwrap();
        near("mean anomaly", big_e - e * big_e.sin(), m, 1e-11);
        let nu = true_from_mean(m, e).unwrap();
        near(
            "true anomaly",
            nu,
            true_from_eccentric(big_e, e).unwrap(),
            1e-10,
        );
    });
    law(29, [(-3.0, 3.0), (1.1, 3.0)], |[m, e]| {
        let h = hyperbolic_from_mean(m, e).unwrap();
        near("hyperbolic mean anomaly", e * h.sinh() - h, m, 1e-10);
    });
    law(31, [(-3.0, 3.0)], |[m]| {
        let nu = true_from_parabolic_mean(m).unwrap();
        near(
            "parabolic mean anomaly",
            parabolic_mean_from_true(nu).unwrap(),
            m,
            1e-10,
        );
    });
}

#[test]
fn time_of_flight_adds_and_inverts() {
    law(
        37,
        [
            (6000.0, 9000.0),
            (0.0, 0.6),
            (-1.0, 0.0),
            (0.0, 1.0),
            (1.0, 2.0),
        ],
        |[p, e, a, b, c]| {
            let whole = time_of_flight(p, e, a, c, MU).unwrap();
            let parts =
                time_of_flight(p, e, a, b, MU).unwrap() + time_of_flight(p, e, b, c, MU).unwrap();
            near("time of flight", parts, whole, 1e-10);
            let end = true_at_time(p, e, a, whole, MU).unwrap();
            near("true anomaly after the time", end, c, 1e-8);
        },
    );
}

#[test]
fn element_conversions_are_round_trips() {
    law(
        41,
        [
            (7000.0, 12_000.0),
            (0.0, 0.7),
            (0.1, 3.0),
            (0.1, 6.0),
            (0.1, 6.0),
            (0.1, 3.0),
        ],
        |[p, e, i, o, w, n]| {
            let elements = Classical {
                p,
                e,
                i,
                raan: o,
                argp: w,
                nu: n,
            };
            let back = state_to_classical(classical_to_state(elements, MU).unwrap(), MU).unwrap();
            close("p", back.p, p, 1e-9);
            near("e", back.e, e, 1e-9);
            near("i", back.i, i, 1e-9);
            near("raan", back.raan, o, 1e-8);
            let eq = equinoctial_to_classical(classical_to_equinoctial(elements).unwrap()).unwrap();
            close("p of equinoctial", eq.p, p, 1e-12);
            near("e of equinoctial", eq.e, e, 1e-9);
            let d = classical_to_delaunay(elements, MU).unwrap();
            near(
                "e of delaunay",
                delaunay_to_classical(d, MU).unwrap().e,
                e,
                1e-9,
            );
            assert!(d.big_g <= d.big_l && d.big_h.abs() <= d.big_g, "{d:?}");
            let _: Delaunay<f64> = d;
        },
    );
}

#[test]
fn propagation_conserves_energy_and_composes() {
    law(
        43,
        [
            (7000.0, 9000.0),
            (-500.0, 500.0),
            (7.0, 9.0),
            (-1.0, 1.0),
            (0.0, 3000.0),
            (0.0, 3000.0),
        ],
        |[x, y, v, w, s, t]| {
            let start = State {
                r: [x, y, 300.0],
                v: [w, v, 0.5],
            };
            let energy = |q: State<f64>| 0.5 * vector::dot(q.v, q.v) - MU / vector::norm(q.r);
            if energy(start) >= 0.0 {
                return;
            }
            let a = propagate(start, s, MU).unwrap();
            let b = propagate(a, t, MU).unwrap();
            let direct = propagate(start, s + t, MU).unwrap();
            near("energy", energy(a), energy(start), 1e-11);
            near_vector("position", b.r, direct.r, 1e-8);
            near_vector("velocity", b.v, direct.v, 1e-8);
            let back = propagate(a, -s, MU).unwrap();
            near_vector("round trip", back.r, start.r, 1e-8);
        },
    );
}

#[test]
fn stumpff_functions_obey_the_cosine_sine_identity() {
    // c0 = 1 - psi c2 and c1 = 1 - psi c3, and c0^2 + psi c1^2 = 1 for every sign of psi.
    law(47, [(-30.0, 30.0)], |[psi]| {
        let c0 = 1.0 - psi * stumpff_c2(psi).unwrap();
        let c1 = 1.0 - psi * stumpff_c3(psi).unwrap();
        near(
            "identity",
            c0 * c0 + psi * c1 * c1,
            1.0,
            1e-9 * (1.0 + psi.abs()),
        );
    });
}

#[test]
fn maneuvers_are_symmetric_and_scale() {
    law(53, [(6700.0, 9000.0), (10_000.0, 40_000.0)], |[r1, r2]| {
        let up = hohmann(r1, r2, MU).unwrap();
        let down = hohmann(r2, r1, MU).unwrap();
        near(
            "total delta v",
            up.dv1.abs() + up.dv2.abs(),
            down.dv1.abs() + down.dv2.abs(),
            1e-11,
        );
        near("time", up.tof, down.tof, 1e-12);
    });
    law(
        59,
        [(1.0, 9.0), (0.01, 1.0), (0.5, 4.0)],
        |[v, angle, k]| {
            close(
                "plane change scale",
                plane_change(k * v, angle).unwrap(),
                k * plane_change(v, angle).unwrap(),
                1e-12,
            );
            near(
                "combined equals plane change",
                combined_plane_change(v, v, angle).unwrap(),
                plane_change(v, angle).unwrap(),
                1e-9,
            );
        },
    );
}

#[test]
fn lambert_solutions_reach_the_end_point() {
    law(
        61,
        [
            (7000.0, 9000.0),
            (0.5, 2.5),
            (8000.0, 11_000.0),
            (3000.0, 6000.0),
        ],
        |[r1, angle, r2, tof]| {
            let a = [r1, 0.0, 0.0];
            let b = [r2 * angle.cos(), r2 * angle.sin(), 0.0];
            let Ok(sol) = lambert(a, b, tof, MU, Direction::Prograde) else {
                return;
            };
            let end = propagate(State { r: a, v: sol.v1 }, tof, MU).unwrap();
            near_vector("end position", end.r, b, 1e-6);
            near_vector("end velocity", end.v, sol.v2, 1e-6);
            let izzo = lambert_izzo::lambert_izzo(a, b, tof, MU, Direction::Prograde).unwrap();
            near_vector("izzo and the universal variable", izzo.v1, sol.v1, 1e-6);
        },
    );
}

#[test]
fn j2_functions_are_inverse_and_the_rates_have_the_right_signs() {
    law(67, [(0.0, 0.05), (1.6, 1.8)], |[e, i]| {
        let raan_dot = 1.990_986e-7;
        let a = j2::sun_synchronous_semi_major_axis(e, i, raan_dot, MU, J2, R_EQ).unwrap();
        close(
            "inclination",
            sun_synchronous_inclination(a, e, raan_dot, MU, J2, R_EQ).unwrap(),
            i,
            1e-9,
        );
    });
    law(
        71,
        [(7000.0, 9000.0), (0.0, 0.3), (0.1, 1.4)],
        |[a, e, i]| {
            let rates = j2_rates(a, e, i, MU, J2, R_EQ).unwrap();
            assert!(
                rates.raan_dot < 0.0,
                "a prograde orbit regresses: {rates:?}"
            );
            near(
                "no J2, no regression",
                j2_rates(a, e, i, MU, 0.0, R_EQ).unwrap().raan_dot,
                0.0,
                0.0,
            );
        },
    );
}

#[test]
fn vector_helpers_obey_their_identities() {
    law(
        73,
        [
            (-9.0, 9.0),
            (-9.0, 9.0),
            (-9.0, 9.0),
            (-9.0, 9.0),
            (-9.0, 9.0),
            (-9.0, 9.0),
        ],
        |[a, b, c, d, e, f]| {
            let (u, v) = ([a, b, c], [d, e, f]);
            near(
                "dot is symmetric",
                vector::dot(u, v),
                vector::dot(v, u),
                0.0,
            );
            near_vector(
                "cross is antisymmetric",
                vector::cross(u, v),
                vector::scale(-1.0, vector::cross(v, u)),
                0.0,
            );
            near(
                "orthogonal",
                vector::dot(vector::cross(u, v), u),
                0.0,
                1e-12 * 1e3,
            );
            near(
                "norm",
                vector::norm(u) * vector::norm(u),
                vector::dot(u, u),
                1e-14,
            );
            near_vector("add and sub", vector::sub(vector::add(u, v), v), u, 1e-15);
        },
    );
}

#[test]
fn relative_motion_composes_and_drift_scales() {
    law(
        79,
        [(0.0005, 0.0015), (0.0, 400.0), (0.0, 400.0)],
        |[n, s, t]| {
            let (r0, v0) = ([1.0, 2.0, 3.0], [0.01, 0.02, 0.03]);
            let (r1, v1) = cw_propagate(r0, v0, n, s).unwrap();
            let (r2, v2) = cw_propagate(r1, v1, n, t).unwrap();
            let (r3, v3) = cw_propagate(r0, v0, n, s + t).unwrap();
            near_vector("position", r2, r3, 1e-9);
            near_vector("velocity", v2, v3, 1e-9);
        },
    );
    law(83, [(1.0, 50.0), (0.5, 4.0)], |[da, k]| {
        close(
            "drift",
            hill_drift_per_orbit(k * da).unwrap(),
            k * hill_drift_per_orbit(da).unwrap(),
            1e-12,
        );
    });
}

#[test]
fn three_body_units_are_round_trips() {
    law(
        89,
        [(0.1, 0.9), (-0.5, 0.5), (-0.2, 0.2), (-1.0, 1.0)],
        |[x, y, z, t]| {
            let (a, n) = (384_400.0, 2.66e-6);
            let s = State {
                r: [x, y, z],
                v: [y, z, x],
            };
            let back = cr3bp_from_si(cr3bp_to_si(s, a, n).unwrap(), a, n).unwrap();
            near_vector("position", back.r, s.r, 1e-12);
            near_vector("velocity", back.v, s.v, 1e-12);
            near(
                "time",
                cr3bp_time_from_si(cr3bp_time_to_si(t, n).unwrap(), n).unwrap(),
                t,
                1e-12,
            );
        },
    );
}

#[test]
fn low_thrust_functions_are_symmetric() {
    law(
        97,
        [(3.0, 12.0), (3.0, 12.0), (0.0, 0.8)],
        |[v0, vf, di]| {
            near(
                "delta v is symmetric",
                edelbaum_delta_v(v0, vf, di).unwrap(),
                edelbaum_delta_v(vf, v0, di).unwrap(),
                1e-12,
            );
            near(
                "no plane change",
                edelbaum_delta_v(v0, vf, 0.0).unwrap(),
                (v0 - vf).abs(),
                1e-12,
            );
            assert!(edelbaum_delta_v(v0, vf, di).unwrap() >= (v0 - vf).abs() * (1.0 - 1e-12));
        },
    );
    law(101, [(1.0, 3.0)], |[k]| {
        let a1 = repeat_ground_track_semi_major_axis(15, 1, 7.292e-5, MU).unwrap();
        let a2 = repeat_ground_track_semi_major_axis(15, 1, 7.292e-5 * k, MU).unwrap();
        assert!(a2 <= a1, "a faster Earth gives a lower orbit: {a2} {a1}");
    });
}
