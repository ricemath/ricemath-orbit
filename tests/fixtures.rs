//! Checks of the fixture files themselves: both files hold every function of the plan, each
//! value row has a bound, and the hard cases of `PLAN.md` have rows.

use std::fs;

const PLAN: [&str; 28] = [
    "bielliptic",
    "classical_to_equinoctial",
    "classical_to_state",
    "combined_plane_change",
    "eccentric_from_mean",
    "eccentric_from_true",
    "equinoctial_to_classical",
    "equinoctial_to_state",
    "hohmann",
    "hyperbolic_from_mean",
    "hyperbolic_from_true",
    "j2_rates",
    "lambert",
    "mean_from_eccentric",
    "mean_from_hyperbolic",
    "parabolic_mean_from_true",
    "plane_change",
    "propagate",
    "state_to_classical",
    "state_to_equinoctial",
    "stumpff_c2",
    "stumpff_c3",
    "sun_synchronous_inclination",
    "true_from_eccentric",
    "true_from_hyperbolic",
    "true_from_mean",
    "true_from_parabolic_mean",
    "universal_anomaly",
];

/// The data rows of a fixture file as fields (column line first).
fn rows(name: &str) -> Result<Vec<Vec<String>>, String> {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    let text = fs::read_to_string(&path).map_err(|e| format!("{path}: {e}"))?;
    Ok(text
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect())
}

const FILES: [&str; 2] = ["values.tsv", "values_f32.tsv"];

#[test]
fn both_files_hold_the_plan() {
    for name in FILES {
        let t = rows(name).unwrap();
        let mut names: Vec<&str> = t[1..].iter().map(|r| r[0].as_str()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names, PLAN, "{name}");
    }
}

#[test]
fn value_rows_have_a_bound_and_error_rows_have_none() {
    for name in FILES {
        let t = rows(name).unwrap();
        let col = |c: &str| t[0].iter().position(|x| x == c).unwrap();
        let (e, o, s, k) = (col("error"), col("o"), col("scale"), col("k"));
        for r in &t[1..] {
            if r[e] == "-" {
                let (ov, sv, kv): (f64, f64, f64) = (
                    r[o].parse().unwrap(),
                    r[s].parse().unwrap(),
                    r[k].parse().unwrap(),
                );
                assert!(
                    kv >= 32.0 && sv >= ov.abs() && sv.is_finite(),
                    "{name}: {r:?}"
                );
            } else {
                assert!(r[o] == "-" && r[k] == "-", "{name}: {r:?}");
                assert!(
                    r[e] == "NoValue" || r[e].starts_with("InvalidInput:"),
                    "{name}: {r:?}"
                );
            }
        }
    }
}

/// The hard cases of `PLAN.md` have value rows in the f64 file: `e` near 1 with a small
/// anomaly, the Stumpff series edge, Kepler's equation at `e` near 1, a Lambert transfer near
/// 180 degrees, a tiny inclination, and a Hohmann transfer between near radii.
#[test]
fn the_hard_cases_have_rows() {
    let t = rows("values.tsv").unwrap();
    let col = |c: &str| t[0].iter().position(|x| x == c).unwrap();
    let (f, a1, a2, a3, a4, a5) = (
        col("function"),
        col("a1"),
        col("a2"),
        col("a3"),
        col("a4"),
        col("a5"),
    );
    let er = col("error");
    let has = |function: &str, c: usize, v: f64| {
        t[1..].iter().any(|r| {
            r[f] == function
                && r[er] == "-"
                && r[c]
                    .parse::<f64>()
                    .is_ok_and(|x| x.to_bits() == v.to_bits())
        })
    };
    let near_one = 1.0 - 1.0 / 1_073_741_824.0;
    assert!(has("mean_from_eccentric", a2, near_one) && has("mean_from_eccentric", a1, 1e-9));
    assert!(has("eccentric_from_mean", a2, near_one) && has("eccentric_from_mean", a1, 1e-12));
    assert!(has("mean_from_hyperbolic", a2, 1.0 + 1.0 / 1_073_741_824.0));
    assert!(has("stumpff_c3", a1, 1.0 + 1.0 / 1_048_576.0) && has("stumpff_c3", a1, -5.2e5));
    assert!(has("lambert", a5, 1e-6));
    assert!(has("classical_to_state", a3, 1e-9));
    assert!(has("hohmann", a2, 1.0 + 1.0 / 1_073_741_824.0));
    assert!(has("combined_plane_change", a3, 1e-9) && has("j2_rates", a4, 398_600.441_8));
}
