//! SVERIF-2 checks: fresh oracle points (`tests/sverif/generated/fresh_points.tsv`, made by
//! `tools/sverif/fresh_points.py`) and edge tests of statements of `docs/sverif/dod.md`.
//! The route O bound from `tests/common/mod.rs` is applied to the fresh file here.

use ricemath_orbit::anomaly::{
    eccentric_from_true, hyperbolic_from_true, mean_from_eccentric, mean_from_hyperbolic,
    true_from_eccentric, true_from_hyperbolic,
};
use ricemath_orbit::kepler::eccentric_from_mean;
use ricemath_orbit::maneuver::{combined_plane_change, hohmann, plane_change};
use ricemath_orbit::{Error, Float, stumpff_c2, stumpff_c3};

/// One row of the fresh file: function, inputs, and the oracle of each type.
struct Row {
    function: String,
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
    let _columns = lines.next().unwrap();
    lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            Row {
                function: f[0].to_string(),
                args: f[1..4]
                    .iter()
                    .filter(|s| **s != "-")
                    .map(ToString::to_string)
                    .collect(),
                o64: f[4].parse().unwrap(),
                scale64: f[5].parse().unwrap(),
                o32: f[6].parse().unwrap(),
                scale32: f[7].parse().unwrap(),
                k: f[8].parse().unwrap(),
            }
        })
        .collect()
}

fn call<T: Float + core::str::FromStr>(name: &str, a: &[T]) -> Result<T, Error> {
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
        _ => Err(Error::NoValue {
            reason: "unknown function of the fresh file",
        }),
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
        let y = match call(&r.function, &args) {
            Ok(y) => y.to_f64(),
            Err(e) => {
                bad.push(format!("{} {:?}: error {e:?}", r.function, r.args));
                continue;
            }
        };
        let bound = r.k * T::EPSILON.to_f64() * scale;
        let err = (y - o).abs();
        if err.is_nan() || err > bound {
            bad.push(format!(
                "{} {:?}: got {y:e}, oracle {o:e}, error {err:e}, bound {bound:e}",
                r.function, r.args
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
