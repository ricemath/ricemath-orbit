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
    assert_eq!(columns.split('\t').count(), 18);
    lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 18, "malformed fresh row: {l}");
            Row {
                function: f[0].to_string(),
                variant: f[1].to_string(),
                args: f[2..12]
                    .iter()
                    .filter(|s| **s != "-")
                    .map(ToString::to_string)
                    .collect(),
                o64: f[12].parse().unwrap(),
                scale64: f[13].parse().unwrap(),
                o32: f[14].parse().unwrap(),
                scale32: f[15].parse().unwrap(),
                k: f[16].parse().unwrap(),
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

macro_rules! input_elements {
    ($function:ident, $ty:ident; $($member:ident),+) => {
        fn $function<T: Float>(a: &[T]) -> $ty<T> {
            let mut args = a.iter().copied();
            $ty { $($member: args.next().expect("element field"),)+ }
        }
    };
}
input_elements!(elements, Classical; p, e, i, raan, argp, nu);
input_elements!(eq_elements, Equinoctial; p, f, g, h, k, l);
macro_rules! components {
    ($function:ident, $ty:ident; $($member:ident),+) => {
        components!($function, $ty; $($member => $member),+);
    };
    ($function:ident, $ty:ident; $($name:ident => $member:ident $([$index:literal])?),+) => {
        fn $function<T: Float>(value: ricemath_orbit::$ty<T>, field: &str) -> T {
            match field {
                $(stringify!($name) => value.$member $([$index])?,)+
                _ => panic!("unknown result field {field}"),
            }
        }
    };
}
components!(pick_state, State; r_x => r[0], r_y => r[1], r_z => r[2],
            v_x => v[0], v_y => v[1], v_z => v[2]);
components!(pick_lambert, Lambert; v1_x => v1[0], v1_y => v1[1], v1_z => v1[2],
            v2_x => v2[0], v2_y => v2[1], v2_z => v2[2]);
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
            lambert(endpoints.r, endpoints.v, a[6], a[7], direction).map(|l| pick_lambert(l, field))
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
        "nodal_period" => j2::nodal_period(a[0], a[1], a[2], a[3], a[4], a[5]),
        "apsidal_period" => j2::apsidal_period(a[0], a[1], a[2], a[3], a[4], a[5]),
        "sun_synchronous_semi_major_axis" => {
            j2::sun_synchronous_semi_major_axis(a[0], a[1], a[2], a[3], a[4], a[5])
        }
        "propagate_j2_secular" => {
            propagate::propagate_j2_secular(elements(a), a[6], a[7], a[8], a[9])
                .map(|c| pick_classical(c, field))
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
        _ => call_extensions(name, option, field, a),
    }
}

fn call_extensions<T: Float>(name: &str, option: &str, field: &str, a: &[T]) -> Result<T, Error> {
    match name {
        "lambert_min_energy" | "lambert_parabolic_time" | "lambert_multi" => {
            let mut choices = option.split(':');
            let direction = match choices.next().unwrap() {
                "prograde" => Direction::Prograde,
                "retrograde" => Direction::Retrograde,
                _ => panic!("unknown direction {option}"),
            };
            let endpoints = state(a);
            if name == "lambert_multi" {
                let revs = choices.next().unwrap().parse().unwrap();
                let right = choices.next().unwrap() == "right";
                lambert::lambert_multi(endpoints.r, endpoints.v, a[6], a[7], direction, revs, right)
                    .map(|l| pick_lambert(l, field))
            } else if name == "lambert_min_energy" {
                lambert::lambert_min_energy(endpoints.r, endpoints.v, a[6], direction).map(
                    |(axis, tof)| match field {
                        "semi_major_axis" => axis,
                        "tof" => tof,
                        _ => panic!("unknown minimum-energy field {field}"),
                    },
                )
            } else {
                lambert::lambert_parabolic_time(endpoints.r, endpoints.v, a[6], direction)
            }
        }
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

/// Given public core functions, when the audit is read, then every function has
/// an explicit units/range/citation/precision assessment in the report.
#[test]
fn public_function_documentation_audit_is_complete() {
    let report = include_str!("../docs/sverif/report.md");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut count = 0;
    for entry in std::fs::read_dir(root.join("src")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        let source = std::fs::read_to_string(path).unwrap();
        for line in source.lines() {
            if let Some(signature) = line.strip_prefix("pub fn ") {
                let name = signature.split(['<', '(']).next().unwrap();
                let prefix = format!("| `{name}` | ");
                let row = report.lines().find(|row| row.starts_with(&prefix));
                let row = row.unwrap_or_else(|| panic!("missing documentation audit: {name}"));
                assert_eq!(
                    row.split('|').count(),
                    8,
                    "four assessments and source: {row}"
                );
                count += 1;
            }
        }
    }
    assert_eq!(
        count, 55,
        "49 specified numerical functions and six vector helpers"
    );
}

/// Given the reported stub, when its source context is inspected, then the
/// panic belongs to a test module and the report records that distinction.
#[test]
fn reported_kepler_panic_is_test_only() {
    let source = include_str!("../src/kepler.rs");
    let (_, tests) = source.split_once("#[cfg(test)]\nmod tests {").unwrap();
    assert_eq!(source.matches("panic!(\"no result\")").count(), 1);
    assert!(tests.contains("fn newton_step_below_the_bracket_becomes_the_midpoint()"));
    assert!(tests.contains("panic!(\"no result\")"));
    assert!(include_str!("../docs/sverif/report.md").contains("panic is inside test code"));
}

/// Given the C dispatch and Python table, when compared to core functions,
/// then the report explicitly names C replay gaps and Python omits none.
#[test]
fn binding_replay_audit_names_c_gaps_and_checks_python_inventory() {
    let report = include_str!("../docs/sverif/report.md");
    let gap_row = report
        .lines()
        .find(|row| row.starts_with("| C ABI replay |"))
        .expect("C replay gap inventory");
    let python = include_str!("../python/tests/test_replay.py");
    let dispatch = include_str!("../capi/tests/replay.rs");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut gaps = 0;
    for entry in std::fs::read_dir(root.join("src")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        for line in std::fs::read_to_string(path).unwrap().lines() {
            if let Some(signature) = line.strip_prefix("pub fn ") {
                let name = signature.split(['<', '(']).next().unwrap();
                assert!(
                    python.contains(&format!("\"{name}\": ((")),
                    "Python: {name}"
                );
                if !dispatch.contains(&format!("rm_orbit_{name},")) {
                    assert!(
                        gap_row.contains(&format!("`{name}`")),
                        "unreported C gap: {name}"
                    );
                    gaps += 1;
                }
            }
        }
    }
    assert_eq!(gaps, 27);
    for variant in ["NoConvergence", "Panic", "UnknownError"] {
        assert!(
            gap_row.contains(variant),
            "unreported C error gap: {variant}"
        );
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

/// Given all specified APIs, fresh O must cover each name in both precisions.
#[test]
#[ignore = "SVERIF F1: 9 spec functions lack fresh O rows: classical_to_delaunay, delaunay_to_classical, flight_path_angle, radius_at_true, speed_at_true, true_at_radius, mean_longitude_from_true, eccentric_longitude_from_mean, true_longitude_from_mean"]
fn recheck_f1_all_spec_functions_have_fresh_points() {
    let fresh = rows();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut missing = Vec::new();
    for entry in std::fs::read_dir(root.join("spec")).unwrap() {
        let source = std::fs::read_to_string(entry.unwrap().path()).unwrap();
        for line in source.lines() {
            if let Some(names) = line.strip_prefix("functions: [") {
                for name in names.trim_end_matches(']').split(", ") {
                    if !fresh.iter().any(|row| row.function == name) {
                        missing.push(name.to_string());
                    }
                }
            }
        }
    }
    missing.sort();
    assert!(missing.is_empty(), "F1: missing fresh O: {missing:?}");
}

/// Given public core APIs, the C replay must dispatch every operation.
#[test]
#[ignore = "SVERIF F2: 27 C operations lack replay dispatch"]
fn recheck_f2_c_replay_covers_all_core_functions() {
    let dispatch = include_str!("../capi/tests/replay.rs");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut missing = Vec::new();
    for entry in std::fs::read_dir(root.join("src")).unwrap() {
        let source = std::fs::read_to_string(entry.unwrap().path()).unwrap();
        for line in source.lines() {
            if let Some(signature) = line.strip_prefix("pub fn ") {
                let name = signature.split(['<', '(']).next().unwrap();
                if !dispatch.contains(&format!("rm_orbit_{name},")) {
                    missing.push(name.to_string());
                }
            }
        }
    }
    missing.sort();
    assert!(missing.is_empty(), "F2: C replay omissions: {missing:?}");
}

/// Given local function docs, citation provenance and f32 evaluation must be explicit.
#[test]
#[ignore = "SVERIF F3: local function citation and f32 rules are missing"]
fn recheck_f3_function_docs_state_precision_and_provenance() {
    let source = include_str!("../src/anomaly.rs");
    let (before_function, _) = source.split_once("pub fn true_from_eccentric").unwrap();
    let docs = before_function
        .lines()
        .rev()
        .take_while(|line| line.starts_with("///"))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        docs.contains("f32") && docs.contains("read:") && docs.contains("locator:"),
        "F3: true_from_eccentric local documentation lacks precision and citation provenance"
    );
}

/// Given this recheck, the report and follow-ups must preserve every open finding.
#[test]
fn recheck_report_and_followups_agree() {
    let report = include_str!("../docs/sverif/report.md");
    let last = report.lines().last().unwrap();
    let words: Vec<_> = last.split_whitespace().collect();
    assert_eq!(words.len(), 4);
    assert_eq!(words[0], "SVERIF:");
    assert_eq!(words[1], "B");
    assert_eq!(words[2].len(), 10);
    assert_eq!(words[3].len(), 40);
    assert!(words[3].chars().all(|c| c.is_ascii_hexdigit()));
    for finding in ["F1", "F2", "F3"] {
        assert!(report.contains(&format!("{finding}, grade B, OPEN")));
    }
    let followups = include_str!("../docs/sverif/followups.md");
    let blocks: Vec<_> = followups.split("KEY_TAIL: ").skip(1).collect();
    assert!((1..=6).contains(&blocks.len()));
    for block in blocks {
        assert!(block.starts_with("SVERIF-FIX-R2-"));
        assert!(block.contains("SIZE: m\nDEPENDS_ON: none\n"));
        assert!(block.contains("Files it may change: "));
        assert!(
            block.contains("Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.")
        );
        let (_, criteria) = block.split_once("CRITERIA:\n").unwrap();
        let criteria: Vec<_> = criteria.lines().filter(|line| !line.is_empty()).collect();
        assert!((2..=6).contains(&criteria.len()));
        for criterion in criteria {
            assert!(criterion.contains("Given "));
            assert!(criterion.contains("when "));
            assert!(criterion.contains("then "));
        }
    }
}

/// Given seven extension APIs, when fresh rows are inspected, then every component,
/// direction and multirevolution branch has at least two independent O cases.
#[test]
fn fresh_j2_lambert_component_coverage() {
    let rows = rows();
    for name in [
        "nodal_period",
        "apsidal_period",
        "sun_synchronous_semi_major_axis",
    ] {
        assert_coverage(&rows, name, "-");
    }
    for field in ["p", "e", "i", "raan", "argp", "nu"] {
        assert_coverage(&rows, "propagate_j2_secular", field);
    }
    for direction in ["prograde", "retrograde"] {
        for field in ["semi_major_axis", "tof"] {
            assert_coverage(&rows, "lambert_min_energy", &format!("{direction}/{field}"));
        }
        assert_coverage(&rows, "lambert_parabolic_time", &format!("{direction}/-"));
        for revs in [1, 2, 3] {
            for branch in ["left", "right"] {
                for field in ["v1_x", "v1_y", "v1_z", "v2_x", "v2_y", "v2_z"] {
                    assert_coverage(
                        &rows,
                        "lambert_multi",
                        &format!("{direction}:{revs}:{branch}/{field}"),
                    );
                }
            }
        }
    }
}

fn close<T: Float>(got: T, want: f64, scale: f64) {
    assert!(
        (got.to_f64() - want).abs() <= 128.0 * T::EPSILON.to_f64() * scale,
        "got {got}, want {want}, scale {scale}"
    );
}

/// Independent elliptic mean phase from energy, radius and radial velocity;
/// neither element conversion nor a Kepler solver from the crate is used.
fn mean_phase(r: [f64; 3], v: [f64; 3], mu: f64, axis: f64) -> f64 {
    let radius = r.into_iter().map(|x| x * x).sum::<f64>().sqrt();
    let radial = r.into_iter().zip(v).map(|(x, y)| x * y).sum::<f64>();
    let e_cos = 1.0 - radius / axis;
    let e_sin = radial / (mu * axis).sqrt();
    e_sin.atan2(e_cos) - e_sin
}

fn revolution_turns(
    r1: [f64; 3],
    r2: [f64; 3],
    v1: [f64; 3],
    v2: [f64; 3],
    tof: f64,
    mu: f64,
) -> f64 {
    let radius = r1.into_iter().map(|x| x * x).sum::<f64>().sqrt();
    let alpha = 2.0 / radius - v1.into_iter().map(|x| x * x).sum::<f64>() / mu;
    assert!(alpha > 0.0);
    let axis = 1.0 / alpha;
    let period = core::f64::consts::TAU * (axis * axis * axis / mu).sqrt();
    let phase = (mean_phase(r2, v2, mu, axis) - mean_phase(r1, v1, mu, axis))
        .rem_euclid(core::f64::consts::TAU);
    tof / period - phase / core::f64::consts::TAU
}

fn revolution_condition<T: Float>(
    row: &Row,
    r1: [f64; 3],
    r2: [f64; 3],
    v1: [f64; 3],
    v2: [f64; 3],
    tof: f64,
    mu: f64,
) -> f64 {
    let (option, _) = row.variant.split_once('/').unwrap();
    let mut condition = 1.0;
    for (index, field) in ["v1_x", "v1_y", "v1_z", "v2_x", "v2_y", "v2_z"]
        .into_iter()
        .enumerate()
    {
        let component = rows()
            .into_iter()
            .find(|r| {
                r.function == row.function
                    && r.args == row.args
                    && r.variant == format!("{option}/{field}")
            })
            .unwrap();
        let scale = if T::MANTISSA_DIGITS == 53 {
            component.scale64
        } else {
            component.scale32
        };
        let (mut plus1, mut minus1, mut plus2, mut minus2) = (v1, v1, v2, v2);
        let step = 1e-5;
        if index < 3 {
            plus1[index] += step;
            minus1[index] -= step;
        } else {
            plus2[index - 3] += step;
            minus2[index - 3] -= step;
        }
        let derivative = (revolution_turns(r1, r2, plus1, plus2, tof, mu)
            - revolution_turns(r1, r2, minus1, minus2, tof, mu))
            / (2.0 * step);
        condition += derivative.abs() * scale;
    }
    condition
}

fn multi_phase<T: Float + core::str::FromStr>() {
    for row in rows()
        .into_iter()
        .filter(|r| r.function == "lambert_multi" && r.variant.ends_with("/v1_x"))
    {
        let a: Vec<T> = row.args.iter().map(|s| s.parse().ok().unwrap()).collect();
        let (option, _) = row.variant.split_once('/').unwrap();
        let mut choices = option.split(':');
        let direction = if choices.next().unwrap() == "prograde" {
            Direction::Prograde
        } else {
            Direction::Retrograde
        };
        let revs: u32 = choices.next().unwrap().parse().unwrap();
        let right = choices.next().unwrap() == "right";
        let r1 = [a[0], a[1], a[2]];
        let r2 = [a[3], a[4], a[5]];
        let out = lambert::lambert_multi(r1, r2, a[6], a[7], direction, revs, right).unwrap();
        let start = State { r: r1, v: out.v1 };
        let end = propagate(start, a[6], a[7]).unwrap();
        // Same endpoint condition bound as tests/lambert_multi.rs: elapsed time
        // magnifies the condition of the Lambert velocity components.
        let norm = |v: [T; 3]| {
            v.into_iter()
                .map(|x| x.to_f64().powi(2))
                .sum::<f64>()
                .sqrt()
        };
        let velocity_scale = if T::MANTISSA_DIGITS == 53 {
            row.scale64
        } else {
            row.scale32
        };
        let reach = norm(r2) + a[6].to_f64() * (norm(out.v1) + velocity_scale);
        for (got, want) in end.r.into_iter().zip(r2) {
            close(got, want.to_f64(), reach);
        }
        for (got, want) in end.v.into_iter().zip(out.v2) {
            close(got, want.to_f64(), reach * (1.0 + norm(out.v2) / norm(r2)));
        }
        let r1 = r1.map(Float::to_f64);
        let r2 = r2.map(Float::to_f64);
        let v1 = out.v1.map(Float::to_f64);
        let v2 = out.v2.map(Float::to_f64);
        let mu = a[7].to_f64();
        let tof = a[6].to_f64();
        let turns = revolution_turns(r1, r2, v1, v2, tof, mu);
        let condition = revolution_condition::<T>(&row, r1, r2, v1, v2, tof, mu);
        let bound = 128.0 * T::EPSILON.to_f64() * (condition + f64::from(revs));
        assert!(
            (turns - f64::from(revs)).abs() <= bound && bound < 0.25,
            "{}: turns {turns}, bound {bound}",
            row.variant
        );
        let hz = r1[0] * v1[1] - r1[1] * v1[0];
        assert_eq!(hz > 0.0, direction == Direction::Prograde);
    }
}

/// Given fresh N=1..3 transfers, when endpoints and independent period/phase
/// are checked, then both directions and both branches complete exactly N turns.
#[test]
fn lambert_multi_endpoints_and_independent_revolution_count() {
    multi_phase::<f64>();
    multi_phase::<f32>();
}

/// Independent textbook time equation for unit perpendicular endpoints.
fn perpendicular_time(psi: f64, sign: f64) -> f64 {
    let root = psi.sqrt();
    let c2 = (1.0 - root.cos()) / psi;
    let c3 = (root - root.sin()) / (root * root * root);
    let y = 2.0 + sign * (psi * c3 - 1.0) / c2.sqrt();
    (y / c2).powf(1.5) * c3 + sign * y.sqrt()
}

fn minimum_time(revs: u32, sign: f64) -> f64 {
    let tau = core::f64::consts::TAU;
    let mut lo = (tau * f64::from(revs)).powi(2) + 0.001;
    let mut hi = (tau * (f64::from(revs) + 1.0)).powi(2) - 0.001;
    // Ternary minimization uses values only, independent of the core slope search.
    for _ in 0..100 {
        let left = lo + (hi - lo) / 3.0;
        let right = hi - (hi - lo) / 3.0;
        if perpendicular_time(left, sign) < perpendicular_time(right, sign) {
            hi = right;
        } else {
            lo = left;
        }
    }
    perpendicular_time(lo.midpoint(hi), sign)
}

fn lambert_minima<T: Float>() {
    let r1 = [T::ONE, T::ZERO, T::ZERO];
    let r2 = [T::ZERO, T::ONE, T::ZERO];
    for (direction, sign) in [(Direction::Prograde, 1.0), (Direction::Retrograde, -1.0)] {
        for revs in [1, 2, 3] {
            let minimum = minimum_time(revs, sign);
            let center = T::from(1000) * T::ONE;
            // Convert the independently computed time through decimal parsing elsewhere
            // is unnecessary: a ratio of small integers brackets it to 0.1 percent.
            let lower = (minimum * 999.0).floor();
            let upper = (minimum * 1001.0).ceil();
            let low: u16 = lower.to_string().parse().unwrap();
            let high: u16 = upper.to_string().parse().unwrap();
            let mut velocities = Vec::new();
            for right in [false, true] {
                assert!(matches!(
                    lambert::lambert_multi(
                        r1,
                        r2,
                        T::from(low) / center,
                        T::ONE,
                        direction,
                        revs,
                        right
                    ),
                    Err(Error::NoValue { .. })
                ));
                let out = lambert::lambert_multi(
                    r1,
                    r2,
                    T::from(high) / center,
                    T::ONE,
                    direction,
                    revs,
                    right,
                )
                .unwrap();
                velocities.push(out.v1[0].to_f64());
            }
            assert!((velocities[0] - velocities[1]).abs() > 0.001);
        }
        for right in [false, true] {
            assert!(matches!(
                lambert::lambert_multi(r1, r2, T::from(10), T::ONE, direction, u32::MAX, right),
                Err(Error::NoValue { .. })
            ));
            let plain = lambert(r1, r2, T::from(3), T::ONE, direction).unwrap();
            let zero =
                lambert::lambert_multi(r1, r2, T::from(3), T::ONE, direction, 0, right).unwrap();
            assert_eq!(
                zero.v1.map(|x| x.to_f64().to_bits()),
                plain.v1.map(|x| x.to_f64().to_bits())
            );
            assert_eq!(
                zero.v2.map(|x| x.to_f64().to_bits()),
                plain.v2.map(|x| x.to_f64().to_bits())
            );
        }
    }
}

/// Given independent time minima, when tof crosses them, then both branches
/// reject below and solve above; N=0 preserves bits and `u32::MAX` has no value.
#[test]
fn lambert_multi_crosses_time_minima() {
    lambert_minima::<f64>();
    lambert_minima::<f32>();
}

fn j2_crossings<T: Float>() {
    let zero = T::ZERO;
    let one = T::ONE;
    let small = one / T::from(1000);
    let half_pi = T::PI / T::TWO;
    let upper_i = if T::MANTISSA_DIGITS == 24 {
        T::PI - T::EPSILON * T::PI
    } else {
        T::PI
    };
    for i in [zero, half_pi, upper_i] {
        for j in [-small, zero, small] {
            let rates = j2::j2_rates(one, zero, i, one, j, one).unwrap();
            close(rates.raan_dot, -1.5 * j.to_f64() * i.to_f64().cos(), 1.0);
            if j.to_f64().abs() > 0.0 {
                let period = j2::apsidal_period(one, zero, i, one, j, one).unwrap();
                close(period * rates.argp_dot.abs(), core::f64::consts::TAU, 10.0);
            } else {
                assert!(matches!(
                    j2::apsidal_period(one, zero, i, one, j, one),
                    Err(Error::NoValue { .. })
                ));
                close(
                    j2::nodal_period(one, zero, i, one, j, one).unwrap(),
                    core::f64::consts::TAU,
                    10.0,
                );
                assert!(matches!(
                    j2::sun_synchronous_inclination(one, zero, zero, one, j, one),
                    Err(Error::NoValue { .. })
                ));
            }
        }
    }
    // The critical inclination changes the sign of periapsis rotation.
    let critical = (one / T::from(5).sqrt()).acos();
    let below = j2::j2_rates(one, zero, critical - small, one, small, one).unwrap();
    let above = j2::j2_rates(one, zero, critical + small, one, small, one).unwrap();
    assert!(below.argp_dot > zero && above.argp_dot < zero);
    for i in [critical - small, critical + small] {
        assert!(j2::apsidal_period(one, zero, i, one, small, one).unwrap() > zero);
    }
    // At i=pi/2 and e=0 the nodal sum is 1 - 3*j2/2.
    for j in [T::TWO / T::from(3) - small, T::TWO / T::from(3) + small] {
        let nodal = j2::nodal_period(one, zero, half_pi, one, j, one);
        if j < T::TWO / T::from(3) {
            close(
                nodal.unwrap() * (one - T::from(3) * j / T::TWO),
                core::f64::consts::TAU,
                100.0,
            );
        } else {
            assert!(matches!(nodal, Err(Error::NoValue { .. })));
        }
    }
}

fn j2_inverse_crossings<T: Float>() {
    let (zero, one) = (T::ZERO, T::ONE);
    let small = one / T::from(1000);
    let k = T::from(3) * small / T::TWO;
    for sign in [-one, one] {
        let edge = j2::sun_synchronous_inclination(one, zero, sign * k, one, small, one).unwrap();
        close(
            edge,
            if sign > zero {
                core::f64::consts::PI
            } else {
                0.0
            },
            1.0,
        );
        assert!(
            j2::sun_synchronous_inclination(one, zero, sign * k * (one - small), one, small, one)
                .is_ok()
        );
        assert!(matches!(
            j2::sun_synchronous_inclination(one, zero, sign * k * (one + small), one, small, one),
            Err(Error::NoValue { .. })
        ));
    }
    // Cross the inverse-axis base through zero by changing J2's sign.
    for j in [-small, zero, small] {
        let axis = j2::sun_synchronous_semi_major_axis(zero, zero, -small, one, j, one);
        if j > zero {
            close(axis.unwrap(), 1.5_f64.powf(2.0 / 7.0), 10.0);
        } else {
            assert!(matches!(axis, Err(Error::NoValue { .. })));
        }
    }
    assert!(matches!(
        j2::sun_synchronous_semi_major_axis(zero, zero, zero, one, small, one),
        Err(Error::NoValue { .. })
    ));
}

/// Given J2 rate and inverse boundaries, when signs/attainability cross them,
/// then periods and inverse APIs obey their zero, positive and `NoValue` domains.
#[test]
fn j2_zero_rate_and_base_crossings() {
    j2_crossings::<f64>();
    j2_crossings::<f32>();
    j2_inverse_crossings::<f64>();
    j2_inverse_crossings::<f32>();
}

fn secular_edges<T: Float>() {
    let z = T::ZERO;
    let o = T::ONE;
    let delta = o / T::from(1000);
    let base = Classical {
        p: o,
        e: z,
        i: z,
        raan: delta,
        argp: T::TAU - delta,
        nu: T::PI - delta,
    };
    for j in [-delta, z, delta] {
        for dt in [-T::TWO * delta, z, T::TWO * delta] {
            let out = propagate::propagate_j2_secular(base, dt, o, j, o).unwrap();
            for field in ["p", "e", "i"] {
                assert_eq!(
                    pick_classical(out, field).to_f64().to_bits(),
                    pick_classical(base, field).to_f64().to_bits()
                );
            }
            // Independent circular/equatorial closed rates: node=-3j/2,
            // periapsis=3j, mean=1+3j/2. Wrapped phase uses sin/cos.
            for (got, want) in [
                (out.raan, base.raan - T::from(3) * j * dt / T::TWO),
                (out.argp, base.argp + T::from(3) * j * dt),
                (out.nu, base.nu + (o + T::from(3) * j / T::TWO) * dt),
            ] {
                close((got - want).sin(), 0.0, 10.0);
            }
            assert!(out.raan >= z && out.raan < T::TAU);
            assert!(out.argp >= z && out.argp < T::TAU);
            assert!(out.nu > -T::PI && out.nu <= T::PI);
        }
    }
    for field in [
        "p", "e", "i", "raan", "argp", "nu", "dt", "mu", "j2", "r_eq",
    ] {
        for bad in [T::NAN, T::MAX * T::TWO, -T::MAX * T::TWO] {
            let mut c = base;
            let (mut dt, mut mu, mut j, mut radius) = (o, o, delta, o);
            match field {
                "p" => c.p = bad,
                "e" => c.e = bad,
                "i" => c.i = bad,
                "raan" => c.raan = bad,
                "argp" => c.argp = bad,
                "nu" => c.nu = bad,
                "dt" => dt = bad,
                "mu" => mu = bad,
                "j2" => j = bad,
                "r_eq" => radius = bad,
                _ => panic!("unknown field {field}"),
            }
            assert!(
                matches!(propagate::propagate_j2_secular(c, dt, mu, j, radius), Err(Error::InvalidInput { name, .. }) if name == field)
            );
        }
    }
    for (field, bad) in [
        ("p", z),
        ("p", -o),
        ("e", -delta),
        ("e", o),
        ("i", -delta),
        ("i", T::PI + delta),
    ] {
        let mut c = base;
        match field {
            "p" => c.p = bad,
            "e" => c.e = bad,
            "i" => c.i = bad,
            _ => panic!("unknown field {field}"),
        }
        assert!(
            matches!(propagate::propagate_j2_secular(c, o, o, delta, o), Err(Error::InvalidInput { name, .. }) if name == field)
        );
    }
}

/// Given secular boundaries, when signed/zero time and J2 cross wraps or inputs
/// leave the elliptic domain, then phases, invariant fields and error names hold.
#[test]
fn j2_secular_wraps_and_invalid_elements() {
    secular_edges::<f64>();
    secular_edges::<f32>();
}

fn geometry_limits<T: Float>() {
    let (z, o) = (T::ZERO, T::ONE);
    let small = o / T::from(1000);
    let r1 = [o, z, z];
    for direction in [Direction::Prograde, Direction::Retrograde] {
        for r2 in [
            [o, small, z],
            [-o, small, z],
            [z, z, o],
            [-o / T::TWO, o, small],
        ] {
            let (axis, time) = lambert::lambert_min_energy(r1, r2, o, direction).unwrap();
            let parabolic = lambert::lambert_parabolic_time(r1, r2, o, direction).unwrap();
            assert!(time > parabolic && parabolic > z);
            let min = lambert(r1, r2, time, o, direction).unwrap();
            let speed2 = min.v1.into_iter().map(|v| v.to_f64().powi(2)).sum::<f64>();
            assert!(
                (speed2 / 2.0 - 1.0 + 0.5 / axis.to_f64()).abs()
                    <= 128.0 * T::EPSILON.to_f64() * (1.0 + speed2)
            );
            for factor in [T::from(95) / T::from(100), T::from(105) / T::from(100)] {
                let solution = lambert(r1, r2, parabolic * factor, o, direction).unwrap();
                let energy = solution
                    .v1
                    .into_iter()
                    .map(|v| v.to_f64().powi(2))
                    .sum::<f64>()
                    / 2.0
                    - 1.0;
                assert_eq!(energy > 0.0, factor < o);
            }
        }
        for r2 in [r1, [-o, z, z]] {
            assert!(matches!(
                lambert(r1, r2, o, o, direction),
                Err(Error::NoValue { .. })
            ));
            assert!(matches!(
                lambert::lambert_min_energy(r1, r2, o, direction),
                Err(Error::NoValue { .. })
            ));
            assert!(matches!(
                lambert::lambert_parabolic_time(r1, r2, o, direction),
                Err(Error::NoValue { .. })
            ));
        }
        let r2 = [z, o, z];
        for time in [o / T::from(100), T::from(100)] {
            let out = lambert(r1, r2, time, o, direction).unwrap();
            let end = propagate(State { r: r1, v: out.v1 }, time, o).unwrap();
            let speed = out
                .v1
                .into_iter()
                .map(|v| v.to_f64().powi(2))
                .sum::<f64>()
                .sqrt();
            for (got, want) in end.r.into_iter().zip(r2) {
                close(got, want.to_f64(), 1.0 + time.to_f64() * speed);
            }
        }
        assert!(matches!(
            lambert([z; 3], r2, o, o, direction),
            Err(Error::InvalidInput { name: "r1", .. })
        ));
        assert!(matches!(
            lambert(r1, [z; 3], o, o, direction),
            Err(Error::InvalidInput { name: "r2", .. })
        ));
    }
}

/// Given near-parallel/opposite and vertical transfers, when directions and
/// energy thresholds are crossed, then bound APIs and Lambert obey their domains.
#[test]
fn lambert_geometry_energy_and_time_limits() {
    geometry_limits::<f64>();
    geometry_limits::<f32>();
}
