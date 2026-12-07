//! SVERIF-2 checks: fresh oracle points (`tests/sverif/generated/fresh_points.tsv`, made by
//! `tools/sverif/fresh_points.py`) and edge tests of statements of `docs/sverif/dod.md`.
//! The route O bound from `tests/common/mod.rs` is applied to the fresh file here.

use ricemath_orbit::anomaly::{
    eccentric_from_true, hyperbolic_from_true, mean_from_eccentric, mean_from_hyperbolic,
    true_from_eccentric, true_from_hyperbolic,
};
use ricemath_orbit::classical::{
    Delaunay, classical_to_delaunay, delaunay_to_classical, flight_path_angle, radius_at_true,
    speed_at_true, true_at_radius,
};
use ricemath_orbit::equinoctial::{
    eccentric_longitude_from_mean, mean_longitude_from_true, true_longitude_from_mean,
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
fn pick_delaunay<T: Float>(value: Delaunay<T>, field: &str) -> T {
    match field {
        "big_l" => value.big_l,
        "big_g" => value.big_g,
        "big_h" => value.big_h,
        "l" => value.l,
        "g" => value.g,
        "h" => value.h,
        _ => panic!("unknown result field {field}"),
    }
}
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
        "classical_to_delaunay" => {
            classical_to_delaunay(elements(a), a[6]).map(|d| pick_delaunay(d, field))
        }
        "delaunay_to_classical" => {
            let mut v = a[..6].iter().copied();
            let mut next = || v.next().expect("delaunay field");
            let d = Delaunay {
                big_l: next(),
                big_g: next(),
                big_h: next(),
                l: next(),
                g: next(),
                h: next(),
            };
            delaunay_to_classical(d, a[6]).map(|c| pick_classical(c, field))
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
        "flight_path_angle" => flight_path_angle(a[0], a[1]),
        "radius_at_true" => radius_at_true(a[0], a[1], a[2]),
        "speed_at_true" => speed_at_true(a[0], a[1], a[2], a[3]),
        "true_at_radius" => true_at_radius(a[0], a[1], a[2]),
        "mean_longitude_from_true" => mean_longitude_from_true(a[0], a[1], a[2]),
        "eccentric_longitude_from_mean" => eccentric_longitude_from_mean(a[0], a[1], a[2]),
        "true_longitude_from_mean" => true_longitude_from_mean(a[0], a[1], a[2]),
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

/// Given the nine conic-point, Delaunay and longitude APIs, fresh O must cover each component.
/// Ignored until `tools/sverif/fresh_points.py` is run with mpmath and its output is committed.
#[test]
#[ignore = "SVERIF F1: fresh_points.tsv not yet regenerated with the nine element APIs"]
fn fresh_element_component_coverage() {
    let rows = rows();
    for field in "big_l big_g big_h l g h".split_whitespace() {
        assert_coverage(&rows, "classical_to_delaunay", field);
    }
    for field in "p e i raan argp nu".split_whitespace() {
        assert_coverage(&rows, "delaunay_to_classical", field);
    }
    for name in "flight_path_angle radius_at_true speed_at_true true_at_radius
                 mean_longitude_from_true eccentric_longitude_from_mean
                 true_longitude_from_mean"
        .split_whitespace()
    {
        assert_coverage(&rows, name, "-");
    }
}

/// Given all specified APIs, fresh O must cover each name in both precisions.
#[test]
#[ignore = "SVERIF F1: 16 spec functions lack fresh O rows"]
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
    assert_eq!(words[1], "C");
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

// R2 core evidence: property inputs are constructed here, never fixture values.
fn core_bound<T: Float>(actual: T, expected: T, scale: T, k: u16) {
    let error = (actual - expected).abs();
    let bound = T::from(k) * T::EPSILON * scale;
    assert!(
        actual.is_finite() && error <= bound,
        "f{}: actual={actual:?}, expected={expected:?}, error={error:?}, bound={bound:?}",
        T::MANTISSA_DIGITS
    );
}

fn invalid_field<T: Copy>(result: Result<T, Error>, expected: &str) {
    match result {
        Err(Error::InvalidInput { name, .. }) => assert_eq!(name, expected),
        _ => panic!("expected InvalidInput for {expected}"),
    }
}

fn core_invalid_order<T: Float>() {
    let z = T::ZERO;
    let n = T::NAN;
    let inf = T::MAX * T::TWO;
    for bad in [n, inf, -inf] {
        for (name, field) in [
            ("true_from_eccentric", "eccentric_anomaly"),
            ("eccentric_from_true", "true_anomaly"),
            ("mean_from_eccentric", "eccentric_anomaly"),
            ("true_from_hyperbolic", "hyperbolic_anomaly"),
            ("hyperbolic_from_true", "true_anomaly"),
            ("mean_from_hyperbolic", "hyperbolic_anomaly"),
            ("eccentric_from_mean", "mean_anomaly"),
            ("hyperbolic_from_mean", "mean_anomaly"),
            ("true_from_mean", "mean_anomaly"),
        ] {
            invalid_field(call_scalar(name, &[bad, n]), field);
            invalid_field(call_scalar(name, &[z, bad]), "e");
        }
        for name in ["stumpff_c2", "stumpff_c3"] {
            invalid_field(call_scalar(name, &[bad]), "psi");
        }
        invalid_field(kepler::true_from_parabolic_mean(bad), "mean_anomaly");
        invalid_field(kepler::parabolic_mean_from_true(bad), "true_anomaly");
    }
    core_invalid_dynamics::<T>();
}

fn core_invalid_dynamics<T: Float>() {
    let z = T::ZERO;
    let o = T::ONE;
    let n = T::NAN;
    let inf = T::MAX * T::TWO;
    for bad in [n, inf, -inf] {
        invalid_field(hohmann(bad, n, n), "r1");
        invalid_field(hohmann(o, bad, n), "r2");
        invalid_field(hohmann(o, o, bad), "mu");
        invalid_field(maneuver::bielliptic(bad, n, n, n), "r1");
        invalid_field(maneuver::bielliptic(o, bad, n, n), "rb");
        invalid_field(maneuver::bielliptic(o, o, bad, n), "r2");
        invalid_field(maneuver::bielliptic(o, o, o, bad), "mu");
        invalid_field(plane_change(bad, n), "v");
        invalid_field(plane_change(o, bad), "angle");
        invalid_field(combined_plane_change(bad, n, n), "v1");
        invalid_field(combined_plane_change(o, bad, n), "v2");
        invalid_field(combined_plane_change(o, o, bad), "angle");
        invalid_field(propagate::universal_anomaly(bad, n, n, n, n), "r0");
        invalid_field(propagate::universal_anomaly(o, bad, n, n, n), "rv0");
        invalid_field(propagate::universal_anomaly(o, z, bad, n, n), "alpha");
        invalid_field(propagate::universal_anomaly(o, z, z, bad, n), "dt");
        invalid_field(propagate::universal_anomaly(o, z, z, z, bad), "mu");
        invalid_field(
            propagate(
                State {
                    r: [bad, z, z],
                    v: [n; 3],
                },
                n,
                n,
            ),
            "r",
        );
        invalid_field(
            propagate(
                State {
                    r: [o, z, z],
                    v: [bad, z, z],
                },
                n,
                n,
            ),
            "v",
        );
        invalid_field(
            propagate(
                State {
                    r: [o, z, z],
                    v: [z; 3],
                },
                bad,
                n,
            ),
            "dt",
        );
        invalid_field(
            propagate(
                State {
                    r: [o, z, z],
                    v: [z; 3],
                },
                z,
                bad,
            ),
            "mu",
        );
    }
    core_invalid_zeros::<T>();
}

fn core_invalid_zeros<T: Float>() {
    let z = T::ZERO;
    let o = T::ONE;
    let n = T::NAN;
    for zero in [z, -z] {
        invalid_field(hohmann(zero, n, n), "r1");
        invalid_field(propagate::universal_anomaly(zero, n, n, n, n), "r0");
        invalid_field(
            propagate(
                State {
                    r: [zero; 3],
                    v: [n; 3],
                },
                n,
                n,
            ),
            "r",
        );
        invalid_field(plane_change(-o, n), "v");
        invalid_field(combined_plane_change(o, -o, n), "v2");
    }
}

fn core_anomaly_properties<T: Float>() {
    let o = T::ONE;
    let z = T::ZERO;
    for e in [z, T::EPSILON, T::HALF, o - T::EPSILON] {
        for x in [T::EPSILON, o / T::from(8), o, T::PI, T::TAU + o] {
            for name in [
                "true_from_eccentric",
                "eccentric_from_true",
                "mean_from_eccentric",
                "eccentric_from_mean",
            ] {
                let y = call_scalar(name, &[x, e]).unwrap();
                let neg = call_scalar(name, &[-x, e]).unwrap();
                core_bound(neg, -y, y.abs(), 64);
                let shifted = call_scalar(name, &[x + T::TAU, e]).unwrap();
                core_bound(shifted, y + T::TAU, (y + T::TAU).abs() / (o - e), 64);
            }
            let nu = true_from_eccentric(x, e).unwrap();
            let inverse = eccentric_from_true(nu, e).unwrap();
            // The inverse derivative is at most sqrt((1+e)/(1-e)).
            let condition = ((o + e) / (o - e)).sqrt();
            core_bound(inverse, x, (x.abs() + nu.abs()) * condition, 64);
            let mean = mean_from_eccentric(x, e).unwrap();
            core_bound(
                eccentric_from_mean(mean, e).unwrap(),
                x,
                x.abs() + mean.abs() / (o - e),
                64,
            );
        }
    }
    core_hyperbolic_and_parabolic_properties::<T>();
}

fn core_hyperbolic_and_parabolic_properties<T: Float>() {
    let o = T::ONE;
    let z = T::ZERO;
    for e in [o + T::EPSILON, T::TWO, T::from(10)] {
        for h in [T::EPSILON, o / T::from(8), o, T::TWO] {
            for name in [
                "true_from_hyperbolic",
                "mean_from_hyperbolic",
                "hyperbolic_from_mean",
            ] {
                let y = call_scalar(name, &[h, e]).unwrap();
                core_bound(call_scalar(name, &[-h, e]).unwrap(), -y, y.abs(), 64);
            }
            let nu = true_from_hyperbolic(h, e).unwrap();
            core_bound(
                hyperbolic_from_true(-nu, e).unwrap(),
                -h,
                h.abs() + nu.abs() * (e * h.cosh() - o) / ((e - o) * (e + o)).sqrt(),
                64,
            );
            let m = mean_from_hyperbolic(h, e).unwrap();
            core_bound(
                kepler::hyperbolic_from_mean(m, e).unwrap(),
                h,
                h.abs() + m.abs() / (e - o),
                64,
            );
        }
        let limit = (-o / e).acos();
        assert!(hyperbolic_from_true(limit * (o - T::EPSILON * T::from(16)), e).is_ok());
        assert!(matches!(
            hyperbolic_from_true(limit * (o + T::EPSILON * T::from(16)), e),
            Err(Error::NoValue { .. })
        ));
    }
    for e in [T::ZERO, T::HALF, o, T::TWO] {
        for m in [T::EPSILON, o / T::from(8), o] {
            let nu = kepler::true_from_mean(m, e).unwrap();
            core_bound(kepler::true_from_mean(-m, e).unwrap(), -nu, nu.abs(), 64);
        }
    }
    for m in [T::EPSILON, o / T::from(8), o, T::from(10)] {
        let nu = kepler::true_from_parabolic_mean(m).unwrap();
        core_bound(
            kepler::true_from_parabolic_mean(-m).unwrap(),
            -nu,
            nu.abs(),
            64,
        );
        core_bound(
            kepler::parabolic_mean_from_true(nu).unwrap(),
            m,
            m.abs() + nu.abs(),
            64,
        );
    }
    // Fixed p and nu give a continuous physical time coordinate at e=1.
    // Mean anomaly itself has different normalizations on different conics.
    let step = T::EPSILON.sqrt();
    let center = kepler::time_of_flight(o, o, z, T::HALF, o).unwrap();
    for e in [o - step, o + step] {
        let t = kepler::time_of_flight(o, e, z, T::HALF, o).unwrap();
        assert!((t - center).abs() <= T::from(4) * step * center.abs());
    }
    for e in [T::HALF, o, T::TWO] {
        let t = kepler::time_of_flight(o, e, z, T::HALF, o).unwrap();
        core_bound(
            kepler::true_at_time(o, e, z, t, o).unwrap(),
            T::HALF,
            o,
            128,
        );
    }
}

fn core_stumpff_edges<T: Float>() {
    let o = T::ONE;
    for join in [-o, T::ZERO, o] {
        for psi in [
            join - T::EPSILON * T::from(4),
            join,
            join + T::EPSILON * T::from(4),
        ] {
            // Integral definitions, integrated by their convergent Taylor series.
            // More terms than the production series; independent recurrence in f64.
            let x = psi.to_f64();
            for (name, first) in [("stumpff_c2", 2_u16), ("stumpff_c3", 3)] {
                let mut term = if first == 2 { 0.5 } else { 1.0 / 6.0 };
                let mut sum = term;
                for k in 1_u16..=24 {
                    let n = 2 * k + first;
                    term *= -x / (f64::from(n) * f64::from(n - 1));
                    sum += term;
                }
                let actual = call_scalar(name, &[psi]).unwrap().to_f64();
                assert!((actual - sum).abs() <= 16.0 * T::EPSILON.to_f64() * sum.abs());
            }
        }
    }
    // Bracket each precision's overflow boundary by its mathematical log value.
    for name in ["stumpff_c2", "stumpff_c3"] {
        let mut lo = T::from(80);
        let mut hi = T::from(800);
        for _ in 0..32 {
            let s = (lo + hi) * T::HALF;
            let log_value = if name == "stumpff_c2" {
                s - T::TWO * s.ln() - T::TWO.ln()
            } else {
                s - T::from(3) * s.ln() - T::TWO.ln()
            };
            if log_value < T::MAX.ln() {
                lo = s;
            } else {
                hi = s;
            }
        }
        // A 1% separation avoids ambiguity from rounding the threshold itself.
        let psi = -(lo * lo) * (o - o / T::from(25));
        assert!(
            call_scalar(name, &[psi]).is_ok(),
            "{name} f{} psi={psi:?}",
            T::MANTISSA_DIGITS
        );
        assert!(matches!(
            call_scalar(name, &[-(hi * hi) * (o + o / T::from(25))]),
            Err(Error::NoValue { .. })
        ));
    }
}

macro_rules! core_pair {
    ($name:ident, $body:ident) => {
        #[test]
        fn $name() {
            $body::<f64>();
            $body::<f32>();
        }
    };
}
core_pair!(core_edge_invalid_order_both_precisions, core_invalid_order);
core_pair!(
    core_anomaly_inverse_oddness_turns_and_parabolic_crossing,
    core_anomaly_properties
);
core_pair!(
    core_stumpff_joins_and_precision_overflow,
    core_stumpff_edges
);

fn core_propagation_properties<T: Float>() {
    use ricemath_orbit::vector::{cross, dot, norm, scale};
    let o = T::ONE;
    let z = T::ZERO;
    for radial in [-o / T::from(4), z, o / T::from(4)] {
        for alpha in [-T::EPSILON.sqrt(), z, T::EPSILON.sqrt(), o] {
            let initial = State {
                r: [o, z, z],
                v: [radial, (T::TWO - alpha - radial * radial).sqrt(), z],
            };
            for dt in [-T::HALF, -o / T::from(1024), o / T::from(1024), T::HALF] {
                let end = propagate(initial, dt, o).unwrap();
                // Recover coefficients from two independent basis vectors, rather
                // than recomputing the implementation's universal-variable formulas.
                let [vx, vy, _] = initial.v;
                let g = end.r[1] / vy;
                let f = end.r[0] - g * vx;
                let gdot = end.v[1] / vy;
                let fdot = end.v[0] - gdot * vx;
                let scale_det = (f * gdot).abs() + (fdot * g).abs() + o;
                core_bound(f * gdot - fdot * g, o, scale_det, 128);
                let energy = dot(end.v, end.v) * T::HALF - o / norm(end.r);
                core_bound(
                    energy,
                    -alpha * T::HALF,
                    dot(end.v, end.v) + o / norm(end.r),
                    128,
                );
                for (a, b) in cross(initial.r, initial.v)
                    .into_iter()
                    .zip(cross(end.r, end.v))
                {
                    core_bound(a, b, norm(initial.v), 128);
                }
                let back = propagate(end, -dt, o).unwrap();
                for (a, b) in initial
                    .r
                    .into_iter()
                    .chain(initial.v)
                    .zip(back.r.into_iter().chain(back.v))
                {
                    core_bound(a, b, o + norm(initial.v), 128);
                }
                // L'=8 L, t'=4 t => v'=2 v and mu'=32 mu.
                let converted = propagate(
                    State {
                        r: scale(T::from(8), initial.r),
                        v: scale(T::TWO, initial.v),
                    },
                    T::from(4) * dt,
                    T::from(32),
                )
                .unwrap();
                for (a, b) in scale(T::from(8), end.r).into_iter().zip(converted.r) {
                    core_bound(a, b, T::from(8) * norm(end.r), 128);
                }
                for (a, b) in scale(T::TWO, end.v).into_iter().zip(converted.v) {
                    core_bound(a, b, T::TWO * norm(end.v), 128);
                }
            }
        }
    }
    // Pure radial motion, separately: the coefficient basis above is singular here.
    for speed in [-T::HALF, z, T::HALF] {
        let initial = State {
            r: [o, z, z],
            v: [speed, z, z],
        };
        for dt in [-o / T::from(16), o / T::from(16)] {
            let end = propagate(initial, dt, o).unwrap();
            core_bound(end.r[1], z, o, 128);
            core_bound(end.v[2], z, o, 128);
            let back = propagate(end, -dt, o).unwrap();
            core_bound(back.r[0], o, o, 128);
            core_bound(back.v[0], speed, o, 128);
        }
    }
}

fn core_maneuver_properties<T: Float>() {
    let o = T::ONE;
    let z = T::ZERO;
    for angle in [z, -z, T::EPSILON, T::PI - T::EPSILON * T::from(4), T::PI] {
        if angle.to_f64() > core::f64::consts::PI {
            invalid_field(plane_change(o, angle), "angle");
            invalid_field(combined_plane_change(o, o, angle), "angle");
            continue;
        }
        let simple = plane_change(o, angle).unwrap();
        core_bound(combined_plane_change(o, o, angle).unwrap(), simple, o, 64);
        core_bound(plane_change(z, angle).unwrap(), z, o, 64);
        core_bound(
            plane_change(T::TWO, angle).unwrap(),
            T::TWO * simple,
            T::TWO,
            64,
        );
    }
    invalid_field(plane_change(o, -T::EPSILON), "angle");
    invalid_field(plane_change(o, T::PI + T::EPSILON * T::from(4)), "angle");
    for r2 in [o - T::EPSILON, o, o + T::EPSILON, T::TWO, T::from(4)] {
        let h = hohmann(o, r2, o).unwrap();
        let swap = hohmann(r2, o, o).unwrap();
        core_bound(h.dv1, -swap.dv2, h.dv1.abs() + swap.dv2.abs(), 64);
        core_bound(h.dv2, -swap.dv1, h.dv2.abs() + swap.dv1.abs(), 64);
        core_bound(h.tof, swap.tof, h.tof, 64);
        let b = maneuver::bielliptic(o, o.max(r2), r2, o).unwrap();
        core_bound(
            b.dv1 + b.dv2 + b.dv3,
            h.dv1 + h.dv2,
            h.dv1.abs() + h.dv2.abs(),
            64,
        );
        let scaled = hohmann(T::from(8), T::from(8) * r2, T::from(32)).unwrap();
        core_bound(scaled.dv1, T::TWO * h.dv1, T::TWO * h.dv1.abs(), 64);
        core_bound(scaled.dv2, T::TWO * h.dv2, T::TWO * h.dv2.abs(), 64);
        core_bound(scaled.tof, T::from(4) * h.tof, T::from(4) * h.tof, 64);
    }
    for sign in [-o, o] {
        // Caller-rounded 2pi differs: f32 TAU is outside, f64 TAU is inside real 2pi.
        let inside = sign * T::TAU * (o - T::EPSILON * T::from(4));
        let outside = sign * T::TAU * (o + T::EPSILON * T::from(4));
        assert!(maneuver::phasing(o, inside, 2, o).is_ok());
        invalid_field(maneuver::phasing(o, outside, 2, o), "phase");
    }
    invalid_field(maneuver::phasing(o, T::NAN, 0, T::NAN), "phase");
    invalid_field(maneuver::phasing(o, z, 0, T::NAN), "revs");
    // Apsis positivity changes at phase = 2pi*(1 - 2^(-3/2)), revs=1.
    let limit = T::TAU * (o - o / (T::TWO * T::TWO.sqrt()));
    assert!(maneuver::phasing(o, limit * (o - T::EPSILON.sqrt()), 1, o).is_ok());
    invalid_field(
        maneuver::phasing(o, limit * (o + T::EPSILON.sqrt()), 1, o),
        "phase",
    );
}

fn core_vector_range<T: Float>(tiny: T) {
    use ricemath_orbit::vector::{add, cross, dot, norm, scale, sub};
    let o = T::ONE;
    let z = T::ZERO;
    let a = [o, T::TWO, T::from(3)];
    let b = [T::from(4), -o, T::TWO];
    let c = cross(a, b);
    core_bound(dot(a, c), z, norm(a) * norm(c), 16);
    core_bound(dot(b, c), z, norm(b) * norm(c), 16);
    core_bound(
        dot(c, c),
        dot(a, a) * dot(b, b) - dot(a, b) * dot(a, b),
        dot(a, a) * dot(b, b),
        16,
    );
    for (x, y) in sub(add(a, b), b).into_iter().zip(a) {
        core_bound(x, y, o, 16);
    }
    for s in [
        tiny,
        tiny * T::from(16),
        T::MIN_POSITIVE * T::HALF,
        T::MIN_POSITIVE,
        o,
        T::MAX / T::from(8),
    ] {
        // The 3:4:5 triangle has an exact representable norm even at min subnormal.
        let v = [T::from(3) * s, T::from(4) * s, z];
        let expected = T::from(5) * s;
        let error = (norm(v) - expected).abs();
        assert!(error <= (T::from(16) * T::EPSILON * expected).max(tiny));
        for (x, y) in scale(T::TWO, [s, -s, z])
            .into_iter()
            .zip([T::TWO * s, -T::TWO * s, z])
        {
            assert_eq!(x.to_f64().to_bits(), y.to_f64().to_bits());
        }
    }
    let inf = T::MAX * T::TWO;
    assert!(dot([inf, z, z], [z; 3]).to_f64().is_nan());
    assert!(norm([T::NAN, o, z]).to_f64().is_nan());
    assert!(!add([inf, z, z], [o; 3])[0].is_finite());
    assert!(!sub([T::MAX, z, z], [-T::MAX, z, z])[0].is_finite());
    assert!(!scale(T::TWO, [T::MAX, z, z])[0].is_finite());
    assert!(cross([inf, z, z], [o, z, z])[1].to_f64().is_nan());
    for zero in [z, -z] {
        assert_eq!(norm([zero; 3]).to_f64().to_bits(), 0.0_f64.to_bits());
        let initial = State {
            r: [o, -z, z],
            v: [-z, o, -z],
        };
        let same = propagate(initial, zero, o).unwrap();
        for (a, b) in initial
            .r
            .into_iter()
            .chain(initial.v)
            .zip(same.r.into_iter().chain(same.v))
        {
            assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
        }
    }
}
core_pair!(
    core_propagation_determinant_conservation_and_units,
    core_propagation_properties
);
core_pair!(
    core_maneuver_endpoints_limits_and_units,
    core_maneuver_properties
);

#[test]
fn core_vectors_subnormal_to_large_and_signed_zero() {
    core_vector_range(f64::from_bits(1));
    core_vector_range(f32::from_bits(1));
}

#[test]
#[ignore = "SVERIF F4: finite f32 c3 is rejected by intermediate exp overflow"]
fn core_c3_f32_finite_range_witness() {
    let psi = -10570.0_f32;
    let s = (-f64::from(psi)).sqrt();
    // Independent closed form evaluated in f64 at exactly the f32 input.
    let reference = (libm::sinh(s) - s) / (s * s * s);
    assert!(reference.is_finite() && reference < f64::from(f32::MAX));
    let actual = stumpff_c3(psi).unwrap();
    assert!((f64::from(actual) - reference).abs() <= 16.0 * f64::from(f32::EPSILON) * reference);
}

#[test]
#[ignore = "SVERIF F5: near-parabolic time exceeds independent integral bound"]
fn core_near_parabolic_time_integral_witness() {
    let e = 1.0 - f64::EPSILON.sqrt();
    // Independent time integral from angular momentum: dt/dnu = 1/(1+e cos nu)^2.
    // Composite Simpson, smooth on [0, 1/2]; 4096 panels give O(h^4) truncation.
    let panels = 4096_u16;
    let h = 0.5 / f64::from(panels);
    let integrand = |nu: f64| 1.0 / (1.0 + e * libm::cos(nu)).powi(2);
    let mut sum = integrand(0.0) + integrand(0.5);
    let mut compensation = 0.0;
    for j in 1..panels {
        let term = f64::from(if j % 2 == 0 { 2_u16 } else { 4 }) * integrand(f64::from(j) * h);
        let corrected = term - compensation;
        let next = sum + corrected;
        compensation = (next - sum) - corrected;
        sum = next;
    }
    let reference = sum * h / 3.0;
    let actual = kepler::time_of_flight(1.0, e, 0.0, 0.5, 1.0).unwrap();
    // Condition scale: |t| + |p dt/dp| + |mu dt/dmu| = 3|t|.
    // |e dt/de| <= 2|t| here; the endpoint contribution is nu*dt/dnu.
    let condition_scale = 5.0 * reference + 0.5 * integrand(0.5);
    assert!(
        (actual - reference).abs() <= 128.0 * f64::EPSILON * condition_scale,
        "e={e:?}, time={actual:?}, integral={reference:?}, error={:?}",
        (actual - reference).abs()
    );
}

fn core_element_crossings<T: Float>() {
    let o = T::ONE;
    let z = T::ZERO;
    let step = T::EPSILON.sqrt();
    for e in [z, T::EPSILON, o - step, o, o + step, T::TWO] {
        for i in [z, T::EPSILON, T::PI - step] {
            let c = Classical {
                p: o,
                e,
                i,
                raan: z,
                argp: z,
                nu: T::HALF,
            };
            let s = classical::classical_to_state(c, o).unwrap();
            let q = equinoctial::classical_to_equinoctial(c).unwrap();
            let other = equinoctial::equinoctial_to_state(q, o).unwrap();
            for (a, b) in
                s.r.into_iter()
                    .chain(s.v)
                    .zip(other.r.into_iter().chain(other.v))
            {
                core_bound(a, b, T::from(4), 128);
            }
        }
    }
    let base = Classical {
        p: o,
        e: T::TWO,
        i: z,
        raan: z,
        argp: z,
        nu: z,
    };
    let limit = (-T::HALF).acos();
    for sign in [-o, o] {
        let inner = sign * limit * (o - step);
        let outer = sign * limit * (o + step);
        assert!(classical::classical_to_state(Classical { nu: inner, ..base }, o).is_ok());
        assert!(matches!(
            classical::classical_to_state(Classical { nu: outer, ..base }, o),
            Err(Error::NoValue { .. })
        ));
        assert!(kepler::time_of_flight(o, T::TWO, z, inner, o).is_ok());
        assert!(matches!(
            kepler::time_of_flight(o, T::TWO, z, outer, o),
            Err(Error::NoValue { .. })
        ));
    }
    core_singular_elements::<T>();
}

fn core_singular_elements<T: Float>() {
    let o = T::ONE;
    let z = T::ZERO;
    // Exact w crossing at l=0, f=-1: w=1+f, independent of g.
    for f in [-o - T::EPSILON, -o, -o + T::EPSILON] {
        let q = Equinoctial {
            p: o,
            f,
            g: z,
            h: z,
            k: z,
            l: z,
        };
        let result = equinoctial::equinoctial_to_state(q, o);
        if f > -o {
            assert!(result.is_ok());
        } else {
            assert!(matches!(result, Err(Error::NoValue { .. })));
        }
    }
    // Exactly retrograde and exactly radial states have independent geometric witnesses.
    assert!(matches!(
        equinoctial::state_to_equinoctial(
            State {
                r: [o, z, z],
                v: [z, -o, z]
            },
            o
        ),
        Err(Error::NoValue { .. })
    ));
    let radial = State {
        r: [o, z, z],
        v: [o, z, z],
    };
    assert!(matches!(
        classical::state_to_classical(radial, o),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        equinoctial::state_to_equinoctial(radial, o),
        Err(Error::NoValue { .. })
    ));
    core_element_invalid_order::<T>();
}

fn core_element_invalid_order<T: Float>() {
    let o = T::ONE;
    let z = T::ZERO;
    let n = T::NAN;
    for (j, field) in ["p", "e", "i", "raan", "argp", "nu"]
        .into_iter()
        .enumerate()
    {
        let mut a = [o, z, z, z, z, z, o];
        for x in &mut a[j..] {
            *x = n;
        }
        invalid_field(classical::classical_to_state(elements(&a), a[6]), field);
        invalid_field(equinoctial::classical_to_equinoctial(elements(&a)), field);
    }
    for (j, field) in ["p", "f", "g", "h", "k", "l"].into_iter().enumerate() {
        let mut a = [o, z, z, z, z, z, o];
        for x in &mut a[j..] {
            *x = n;
        }
        invalid_field(
            equinoctial::equinoctial_to_state(eq_elements(&a), a[6]),
            field,
        );
        invalid_field(
            equinoctial::equinoctial_to_classical(eq_elements(&a)),
            field,
        );
    }
}
core_pair!(
    core_classical_equinoctial_and_time_domain_crossings,
    core_element_crossings
);

fn core_tiny_inputs<T: Float>(tiny: T) {
    let z = T::ZERO;
    let o = T::ONE;
    for x in [z, -z, tiny, -tiny, T::MIN_POSITIVE, -T::MIN_POSITIVE] {
        for name in [
            "true_from_eccentric",
            "eccentric_from_true",
            "mean_from_eccentric",
            "eccentric_from_mean",
        ] {
            let y = call_scalar(name, &[x, z]).unwrap();
            // Mathematical circular identity; allow signed-zero normalization by sums.
            assert!((y - x).abs() <= tiny, "{name}: x={x:?}, y={y:?}");
        }
        for name in [
            "true_from_hyperbolic",
            "hyperbolic_from_true",
            "mean_from_hyperbolic",
            "hyperbolic_from_mean",
            "true_from_parabolic_mean",
            "parabolic_mean_from_true",
        ] {
            let y = call_scalar(name, &[x, T::TWO]).unwrap();
            assert!(y.is_finite(), "{name}: x={x:?}");
        }
        core_bound(stumpff_c2(x).unwrap(), T::HALF, o, 16);
        core_bound(stumpff_c3(x).unwrap(), o / T::from(6), o, 16);
        assert!(plane_change(x.abs(), T::HALF).unwrap().is_finite());
    }
}

#[test]
fn core_signed_zero_and_subnormal_scalar_inputs() {
    core_tiny_inputs(f64::from_bits(1));
    core_tiny_inputs(f32::from_bits(1));
}
