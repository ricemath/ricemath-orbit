//! SVERIF-2 checks: fresh oracle points (`tests/sverif/generated/fresh_points.tsv`, made by
//! `tools/sverif/fresh_points.py`) and edge tests of statements of `docs/sverif/dod.md`.
//! The route O bound from `tests/common/mod.rs` is applied to the fresh file here.

use ricemath_orbit::anomaly::{
    eccentric_from_true, hyperbolic_from_true, mean_from_eccentric, mean_from_hyperbolic,
    true_from_eccentric, true_from_hyperbolic,
};
use ricemath_orbit::kepler::eccentric_from_mean;
use ricemath_orbit::maneuver::{combined_plane_change, hohmann, plane_change};
use ricemath_orbit::{
    Classical, Direction, Equinoctial, Error, Float, State, stumpff_c2, stumpff_c3,
};
use ricemath_orbit::{classical, equinoctial, j2, kepler, lambert, maneuver, propagate};

/// One row of the fresh file: function, inputs, and the oracle of each type.
struct Row {
    function: String,
    variant: String,
    args: Vec<String>,
    o64: f64,
    scale64: f64,
    o32: f64,
    scale32: f64,
    k: f64,
}

fn rows() -> Vec<Row> {
    let text = include_str!("sverif/generated/fresh_points.tsv");
    assert!(text.starts_with("# generator: tools/sverif/fresh_points.py "));
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns = lines.next().unwrap();
    assert_eq!(columns.split('\t').count(), 16);
    lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 16, "malformed fresh row: {l}");
            Row {
                function: f[0].to_string(),
                variant: f[1].to_string(),
                args: f[2..10]
                    .iter()
                    .filter(|s| **s != "-")
                    .map(ToString::to_string)
                    .collect(),
                o64: f[10].parse().unwrap(),
                scale64: f[11].parse().unwrap(),
                o32: f[12].parse().unwrap(),
                scale32: f[13].parse().unwrap(),
                k: f[14].parse().unwrap(),
            }
        })
        .collect()
}

fn state<T: Float>(a: &[T]) -> State<T> {
    State {
        r: [a[0], a[1], a[2]],
        v: [a[3], a[4], a[5]],
    }
}

fn elements<T: Float>(a: &[T]) -> Classical<T> {
    Classical {
        p: a[0],
        e: a[1],
        i: a[2],
        raan: a[3],
        argp: a[4],
        nu: a[5],
    }
}

fn eq_elements<T: Float>(a: &[T]) -> Equinoctial<T> {
    Equinoctial {
        p: a[0],
        f: a[1],
        g: a[2],
        h: a[3],
        k: a[4],
        l: a[5],
    }
}

fn pick<T: Float>(field: &str, names: &[&str], values: &[T]) -> T {
    let index = names
        .iter()
        .position(|name| *name == field)
        .expect("known result field");
    values[index]
}

fn pick_state<T: Float>(s: State<T>, field: &str) -> T {
    pick(
        field,
        &["r_x", "r_y", "r_z", "v_x", "v_y", "v_z"],
        &[s.r[0], s.r[1], s.r[2], s.v[0], s.v[1], s.v[2]],
    )
}

// A single field declaration per result type serves every conversion.
macro_rules! components {
    ($function:ident, $ty:ident; $($member:ident),+) => {
        fn $function<T: Float>(value: ricemath_orbit::$ty<T>, field: &str) -> T {
            match field {
                $(stringify!($member) => value.$member,)+
                _ => panic!("unknown result field {field}"),
            }
        }
    };
}
components!(pick_classical, Classical; p, e, i, raan, argp, nu);
components!(pick_equinoctial, Equinoctial; p, f, g, h, k, l);
components!(pick_hohmann, Hohmann; dv1, dv2, tof);
components!(pick_bielliptic, BiElliptic; dv1, dv2, dv3, tof);
components!(pick_rates, J2Rates; raan_dot, argp_dot, mean_anomaly_dot);

fn call<T: Float + core::str::FromStr>(name: &str, variant: &str, a: &[T]) -> Result<T, Error> {
    let (option, field) = variant.rsplit_once('/').unwrap_or(("", variant));
    match name {
        "classical_to_state" => {
            classical::classical_to_state(elements(a), a[6]).map(|s| pick_state(s, field))
        }
        "state_to_classical" => {
            classical::state_to_classical(state(a), a[6]).map(|c| pick_classical(c, field))
        }
        "equinoctial_to_state" => {
            equinoctial::equinoctial_to_state(eq_elements(a), a[6]).map(|s| pick_state(s, field))
        }
        "state_to_equinoctial" => {
            equinoctial::state_to_equinoctial(state(a), a[6]).map(|q| pick_equinoctial(q, field))
        }
        "classical_to_equinoctial" => {
            equinoctial::classical_to_equinoctial(elements(a)).map(|q| pick_equinoctial(q, field))
        }
        "equinoctial_to_classical" => {
            equinoctial::equinoctial_to_classical(eq_elements(a)).map(|c| pick_classical(c, field))
        }
        "universal_anomaly" => propagate::universal_anomaly(a[0], a[1], a[2], a[3], a[4]),
        "propagate" => propagate(state(a), a[6], a[7]).map(|s| pick_state(s, field)),
        "lambert" => {
            let direction = match option {
                "prograde" => Direction::Prograde,
                "retrograde" => Direction::Retrograde,
                _ => panic!("unknown direction {option}"),
            };
            let endpoints = state(a);
            lambert(endpoints.r, endpoints.v, a[6], a[7], direction).map(|l| {
                pick(
                    field,
                    &["v1_x", "v1_y", "v1_z", "v2_x", "v2_y", "v2_z"],
                    &[l.v1[0], l.v1[1], l.v1[2], l.v2[0], l.v2[1], l.v2[2]],
                )
            })
        }
        "hohmann" => hohmann(a[0], a[1], a[2]).map(|h| pick_hohmann(h, field)),
        "bielliptic" => {
            maneuver::bielliptic(a[0], a[1], a[2], a[3]).map(|b| pick_bielliptic(b, field))
        }
        "j2_rates" => {
            j2::j2_rates(a[0], a[1], a[2], a[3], a[4], a[5]).map(|r| pick_rates(r, field))
        }
        "sun_synchronous_inclination" => {
            j2::sun_synchronous_inclination(a[0], a[1], a[2], a[3], a[4], a[5])
        }
        "phasing" => {
            // revs is an exact integer in the TSV, not a floating input to the API.
            assert_eq!(a[2].to_f64().to_bits(), 3.0_f64.to_bits());
            maneuver::phasing(a[0], a[1], 3, a[3]).map(|h| pick_hohmann(h, field))
        }
        "departure_delta_v" => maneuver::departure_delta_v(a[0], a[1], a[2]),
        "rendezvous_phase_angle" => maneuver::rendezvous_phase_angle(a[0], a[1], a[2]),
        "time_of_flight" => kepler::time_of_flight(a[0], a[1], a[2], a[3], a[4]),
        "true_at_time" => kepler::true_at_time(a[0], a[1], a[2], a[3], a[4]),
        _ => call_scalar(name, a),
    }
}

fn call_scalar<T: Float>(name: &str, a: &[T]) -> Result<T, Error> {
    match name {
        "true_from_eccentric" => true_from_eccentric(a[0], a[1]),
        "eccentric_from_true" => eccentric_from_true(a[0], a[1]),
        "mean_from_eccentric" => mean_from_eccentric(a[0], a[1]),
        "true_from_hyperbolic" => true_from_hyperbolic(a[0], a[1]),
        "hyperbolic_from_true" => hyperbolic_from_true(a[0], a[1]),
        "mean_from_hyperbolic" => mean_from_hyperbolic(a[0], a[1]),
        "eccentric_from_mean" => eccentric_from_mean(a[0], a[1]),
        "stumpff_c2" => stumpff_c2(a[0]),
        "stumpff_c3" => stumpff_c3(a[0]),
        "plane_change" => plane_change(a[0], a[1]),
        "combined_plane_change" => combined_plane_change(a[0], a[1], a[2]),
        "hyperbolic_from_mean" => kepler::hyperbolic_from_mean(a[0], a[1]),
        "true_from_parabolic_mean" => kepler::true_from_parabolic_mean(a[0]),
        "parabolic_mean_from_true" => kepler::parabolic_mean_from_true(a[0]),
        "true_from_mean" => kepler::true_from_mean(a[0], a[1]),
        _ => panic!("unknown fresh function {name}"),
    }
}

fn replay<T: Float + core::str::FromStr>() -> (usize, Vec<String>) {
    let mut n = 0;
    let mut bad = Vec::new();
    for r in rows() {
        let args: Vec<T> = r.args.iter().map(|s| s.parse().ok().unwrap()).collect();
        let (o, scale) = if T::MANTISSA_DIGITS == 53 {
            (r.o64, r.scale64)
        } else {
            (r.o32, r.scale32)
        };
        n += 1;
        let y = match call(&r.function, &r.variant, &args) {
            Ok(y) => y.to_f64(),
            Err(e) => {
                bad.push(format!(
                    "{} {} {:?}: error {e:?}",
                    r.function, r.variant, r.args
                ));
                continue;
            }
        };
        assert!(o.is_finite() && scale.is_finite() && scale >= 0.0 && r.k > 0.0);
        let bound = r.k * T::EPSILON.to_f64() * scale;
        let err = (y - o).abs();
        if err.is_nan() || err > bound {
            bad.push(format!(
                "{} {} {:?}: got {y:e}, oracle {o:e}, error {err:e}, bound {bound:e}",
                r.function, r.variant, r.args
            ));
        }
    }
    (n, bad)
}

#[test]
fn fresh_points_f64() {
    let (n, bad) = replay::<f64>();
    assert!(n >= 60, "rows: {n}");
    assert!(bad.is_empty(), "{} failed:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn fresh_points_f32() {
    let (n, bad) = replay::<f32>();
    assert!(n >= 60, "rows: {n}");
    assert!(bad.is_empty(), "{} failed:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn eccentricity_out_of_range_is_invalid_input() {
    for e in [1.0_f64, 1.5, -0.1, f64::NAN] {
        assert!(matches!(
            true_from_eccentric(0.5, e),
            Err(Error::InvalidInput { name: "e", .. })
        ));
    }
    assert!(matches!(
        true_from_hyperbolic(0.5_f64, 1.0),
        Err(Error::InvalidInput { name: "e", .. })
    ));
}

#[test]
fn nan_input_is_an_error_not_a_value() {
    assert!(stumpff_c2(f64::NAN).is_err());
    assert!(stumpff_c3(f64::NAN).is_err());
    assert!(plane_change(f64::NAN, 0.5_f64).is_err());
    assert!(true_from_eccentric(f64::NAN, 0.5_f64).is_err());
}

#[test]
fn stumpff_at_zero_is_exact() {
    assert_eq!(stumpff_c2(0.0_f64).unwrap(), 0.5);
    assert_eq!(stumpff_c3(0.0_f64).unwrap(), 1.0 / 6.0);
    assert_eq!(stumpff_c2(0.0_f32).unwrap(), 0.5_f32);
}

#[test]
fn zero_angle_plane_change_is_zero_and_pi_is_twice_v() {
    assert_eq!(plane_change(7.5_f64, 0.0).unwrap(), 0.0);
    let y = plane_change(7.5_f64, core::f64::consts::PI).unwrap();
    assert!((y - 15.0).abs() <= 4.0 * f64::EPSILON * 15.0);
}

#[test]
fn hohmann_between_equal_radii_costs_nothing() {
    let h = hohmann(7000.0_f64, 7000.0, 398_600.441_8).unwrap();
    assert_eq!(h.dv1, 0.0);
    assert_eq!(h.dv2, 0.0);
}

#[test]
fn anomaly_round_trip_elliptic() {
    for (nu, e) in [(0.3_f64, 0.2), (-2.0, 0.7), (3.0, 0.95)] {
        let big_e = eccentric_from_true(nu, e).unwrap();
        let back = true_from_eccentric(big_e, e).unwrap();
        assert!((back - nu).abs() < 1e-13, "{nu} {e} {back}");
        let m = mean_from_eccentric(big_e, e).unwrap();
        let e2 = eccentric_from_mean(m, e).unwrap();
        assert!((e2 - big_e).abs() < 1e-12, "{nu} {e} {e2}");
    }
}

fn assert_coverage(rows: &[Row], name: &str, field: &str) {
    assert!(
        rows.iter()
            .filter(|r| r.function == name && r.variant == field)
            .count()
            >= 2,
        "missing fresh cases for {name}/{field}"
    );
}

#[test]
fn fresh_component_coverage() {
    let rows = rows();
    let state = "r_x r_y r_z v_x v_y v_z";
    let classical = "p e i raan argp nu";
    let eq = "p f g h k l";
    for (name, fields) in [
        ("classical_to_state", state),
        ("state_to_classical", classical),
        ("equinoctial_to_state", state),
        ("state_to_equinoctial", eq),
        ("classical_to_equinoctial", eq),
        ("equinoctial_to_classical", classical),
        ("propagate", state),
        ("j2_rates", "raan_dot argp_dot mean_anomaly_dot"),
        ("hohmann", "dv1 dv2 tof"),
        ("bielliptic", "dv1 dv2 dv3 tof"),
        ("phasing", "dv1 dv2 tof"),
        (
            "lambert",
            "prograde/v1_x prograde/v1_y prograde/v1_z prograde/v2_x
                     prograde/v2_y prograde/v2_z retrograde/v1_x retrograde/v1_y
                     retrograde/v1_z retrograde/v2_x retrograde/v2_y retrograde/v2_z",
        ),
    ] {
        for field in fields.split_whitespace() {
            assert_coverage(&rows, name, field);
        }
    }
    for name in "true_from_eccentric eccentric_from_true mean_from_eccentric
                 true_from_hyperbolic hyperbolic_from_true mean_from_hyperbolic
                 eccentric_from_mean hyperbolic_from_mean true_from_parabolic_mean
                 parabolic_mean_from_true true_from_mean universal_anomaly stumpff_c2
                 stumpff_c3 plane_change combined_plane_change sun_synchronous_inclination
                 departure_delta_v rendezvous_phase_angle time_of_flight true_at_time"
        .split_whitespace()
    {
        assert_coverage(&rows, name, "-");
    }
}

fn input_bits(args: &[&str], single: bool) -> Vec<u64> {
    args.iter()
        .map(|s| {
            let value = if single {
                f64::from(s.parse::<f32>().unwrap())
            } else {
                s.parse::<f64>().unwrap()
            };
            // Signed zeros denote the same reference input.
            if value.abs().to_bits() == 0 {
                0
            } else {
                value.to_bits()
            }
        })
        .collect()
}

#[test]
fn fresh_inputs_do_not_reuse_reference_cases() {
    let mut tables = vec![
        include_str!("fixtures/values.tsv").to_string(),
        include_str!("fixtures/values_f32.tsv").to_string(),
    ];
    for path in std::fs::read_dir("tests/data").unwrap() {
        let path = path.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "tsv") {
            tables.push(std::fs::read_to_string(path).unwrap());
        }
    }
    let fresh = rows();
    let names: std::collections::HashSet<_> = fresh.iter().map(|r| r.function.as_str()).collect();
    let mut existing = std::collections::HashSet::new();
    for table in &tables {
        for line in table.lines().filter(|l| !l.starts_with('#')) {
            let cells: Vec<_> = line.split('\t').collect();
            if !names.contains(cells[0]) {
                continue;
            }
            // These APIs store contiguous numeric a1..aN before padding/error cells.
            let mut args: Vec<_> = cells
                .iter()
                .skip(2)
                .copied()
                .take_while(|s| s.parse::<f64>().is_ok())
                .collect();
            if ["departure_delta_v", "rendezvous_phase_angle"].contains(&cells[0]) {
                args.truncate(3);
            }
            for single in [false, true] {
                existing.insert((cells[0], input_bits(&args, single)));
            }
        }
    }
    for row in &fresh {
        let args: Vec<_> = row.args.iter().map(String::as_str).collect();
        for single in [false, true] {
            assert!(
                !existing.contains(&(row.function.as_str(), input_bits(&args, single))),
                "reused input: {} {single} {:?}",
                row.function,
                row.args
            );
        }
    }
}

fn lagrange_and_units<T: Float>() {
    use ricemath_orbit::vector::{dot, norm, scale};
    let s = State {
        r: [T::ONE, T::ZERO, T::ZERO],
        v: [T::ZERO, T::ONE, T::HALF],
    };
    let eps = T::EPSILON.to_f64();
    for dt in [-T::ONE, T::HALF, T::from(3)] {
        let out = propagate(s, dt, T::ONE).unwrap();
        // Orthogonal initial vectors let projections recover all four coefficients.
        let f = dot(out.r, s.r) / dot(s.r, s.r);
        let g = dot(out.r, s.v) / dot(s.v, s.v);
        let fd = dot(out.v, s.r) / dot(s.r, s.r);
        let gd = dot(out.v, s.v) / dot(s.v, s.v);
        assert!(((f * gd - fd * g) - T::ONE).to_f64().abs() <= 256.0 * eps);
        // L'=4L, t'=2t gives mu'=16mu, r'=4r and v'=2v.
        let scaled = State {
            r: scale(T::from(4), s.r),
            v: scale(T::TWO, s.v),
        };
        let other = propagate(scaled, dt * T::TWO, T::from(16)).unwrap();
        for (got, want) in [
            (other.r, scale(T::from(4), out.r)),
            (other.v, scale(T::TWO, out.v)),
        ] {
            let bound = 256.0 * eps * norm(want).to_f64();
            for (a, b) in got.into_iter().zip(want) {
                assert!((a - b).to_f64().abs() <= bound);
            }
        }
    }
}

#[test]
fn lagrange_determinant_and_propagation_units() {
    lagrange_and_units::<f64>();
    lagrange_and_units::<f32>();
}
