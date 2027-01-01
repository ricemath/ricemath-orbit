//! Every function with a section in `docs/pages/functions.md` is in `docs/validation-report.json`
//! or is in `NOT_IN_REPORT` with the reason that it has no reference rows.

use std::collections::BTreeSet;

/// Documented functions that are not in the report. They have no reference rows: each is checked
/// by properties, Monte Carlo, or analytic derivatives, or it is a helper or a method of `Float`.
/// A function that is in the report must not be here. No function is listed here for an "open fault".
<<<<<<< HEAD
const NOT_IN_REPORT: [(&str, &str); 78] = [
    (
        "eccentric_from_mean_batch",
        "batch wrapper, checked bit for bit against the scalar function",
    ),
    (
        "true_from_mean_batch",
        "batch wrapper, checked bit for bit against the scalar function",
    ),
    (
        "stumpff_c2_batch",
        "batch wrapper, checked bit for bit against the scalar function",
    ),
    (
        "cr3bp_angular_rate_batch",
        "batch wrapper, checked bit for bit against the scalar function",
=======
const NOT_IN_REPORT: [(&str, &str); 79] = [
    (
        "add_u",
        "no reference rows; checked against analytic derivatives in tests/vector_uncertain.rs",
    ),
    (
        "sub_u",
        "no reference rows; checked against analytic derivatives in tests/vector_uncertain.rs",
    ),
    (
        "dot_u",
        "no reference rows; checked against analytic derivatives in tests/vector_uncertain.rs",
    ),
    (
        "cross_u",
        "no reference rows; checked against analytic derivatives in tests/vector_uncertain.rs",
    ),
    (
        "norm_u",
        "no reference rows; checked against analytic derivatives in tests/vector_uncertain.rs",
>>>>>>> origin/dev-001
    ),
    ("add", "vector helper, checked by properties"),
    ("sub", "vector helper, checked by properties"),
    ("scale", "vector helper, checked by properties"),
    ("dot", "vector helper, checked by properties"),
    ("cross", "vector helper, checked by properties"),
    ("norm", "vector helper, checked by properties"),
    ("abs", "Float method, checked by properties"),
    ("acos", "Float method, checked by properties"),
    ("asin", "Float method, checked by properties"),
    ("asinh", "Float method, checked by properties"),
    ("atan", "Float method, checked by properties"),
    ("atan2", "Float method, checked by properties"),
    ("atanh", "Float method, checked by properties"),
    ("cbrt", "Float method, checked by properties"),
    ("copysign", "Float method, checked by properties"),
    ("cos", "Float method, checked by properties"),
    ("cosh", "Float method, checked by properties"),
    ("exp", "Float method, checked by properties"),
    ("exp_m1", "Float method, checked by properties"),
    ("hypot", "Float method, checked by properties"),
    ("is_finite", "Float method, checked by properties"),
    ("is_nan", "Float method, checked by properties"),
    ("ln", "Float method, checked by properties"),
    ("ln_1p", "Float method, checked by properties"),
    ("max", "Float method, checked by properties"),
    ("min", "Float method, checked by properties"),
    ("round", "Float method, checked by properties"),
    ("sin", "Float method, checked by properties"),
    ("sinh", "Float method, checked by properties"),
    ("sqrt", "Float method, checked by properties"),
    ("tan", "Float method, checked by properties"),
    ("tanh", "Float method, checked by properties"),
    ("to_f64", "Float method, checked by properties"),
    (
        "constant_acceleration_time",
        "checked against the oracle rows in tests/data/relative.tsv, not in the report",
    ),
    (
        "cw_propagate",
        "checked against the oracle rows in tests/data/relative.tsv, not in the report",
    ),
    (
        "cw_state_transition",
        "checked against the oracle rows in tests/data/relative.tsv, not in the report",
    ),
    (
        "cw_two_impulse",
        "checked against the oracle rows in tests/data/relative.tsv, not in the report",
    ),
    (
        "edelbaum_delta_v",
        "checked against the oracle rows in tests/data/relative.tsv, not in the report",
    ),
    (
        "edelbaum_start_yaw",
        "checked against the oracle rows in tests/data/relative.tsv, not in the report",
    ),
    (
        "ground_track_shift",
        "checked against the oracle rows in tests/data/relative.tsv, not in the report",
    ),
    (
        "hill_drift_per_orbit",
        "checked against the oracle rows in tests/data/relative.tsv, not in the report",
    ),
    (
        "hill_drift_rate",
        "checked against the oracle rows in tests/data/relative.tsv, not in the report",
    ),
    (
        "oberth_excess_speed",
        "checked against the oracle rows in tests/data/relative.tsv, not in the report",
    ),
    (
        "repeat_ground_track_semi_major_axis",
        "checked against the oracle rows in tests/data/relative.tsv, not in the report",
    ),
    (
        "cr3bp_acceleration",
        "checked against the oracle rows in tests/data/three_body.tsv, not in the report",
    ),
    (
        "cr3bp_angular_rate",
        "checked against the oracle rows in tests/data/three_body.tsv, not in the report",
    ),
    (
        "cr3bp_from_si",
        "checked against the oracle rows in tests/data/three_body.tsv, not in the report",
    ),
    (
        "cr3bp_mass_ratio",
        "checked against the oracle rows in tests/data/three_body.tsv, not in the report",
    ),
    (
        "cr3bp_time_from_si",
        "checked against the oracle rows in tests/data/three_body.tsv, not in the report",
    ),
    (
        "cr3bp_time_to_si",
        "checked against the oracle rows in tests/data/three_body.tsv, not in the report",
    ),
    (
        "cr3bp_to_si",
        "checked against the oracle rows in tests/data/three_body.tsv, not in the report",
    ),
    (
        "jacobi_constant",
        "checked against the oracle rows in tests/data/three_body.tsv, not in the report",
    ),
    (
        "lagrange_points",
        "checked against the oracle rows in tests/data/three_body.tsv, not in the report",
    ),
    (
        "propagate_covariance",
        "checked against the oracle rows in tests/data/three_body.tsv, not in the report",
    ),
    (
        "propagate_covariance_with_noise",
        "checked against the oracle rows in tests/data/three_body.tsv, not in the report",
    ),
    (
        "state_transition_matrix",
        "checked against the oracle rows in tests/data/three_body.tsv, not in the report",
    ),
    (
        "constant_acceleration_time_u",
        "no reference rows; checked against fixed-seed Monte Carlo in tests/uncertain_rest.rs",
    ),
    (
        "cr3bp_angular_rate_u",
        "no reference rows; checked against fixed-seed Monte Carlo in tests/uncertain_rest.rs",
    ),
    (
        "cr3bp_mass_ratio_u",
        "no reference rows; checked against fixed-seed Monte Carlo in tests/uncertain_rest.rs",
    ),
    (
        "cr3bp_time_from_si_u",
        "no reference rows; checked against fixed-seed Monte Carlo in tests/uncertain_rest.rs",
    ),
    (
        "cr3bp_time_to_si_u",
        "no reference rows; checked against fixed-seed Monte Carlo in tests/uncertain_rest.rs",
    ),
    (
        "edelbaum_delta_v_u",
        "no reference rows; checked against fixed-seed Monte Carlo in tests/uncertain_rest.rs",
    ),
    (
        "edelbaum_start_yaw_u",
        "no reference rows; checked against fixed-seed Monte Carlo in tests/uncertain_rest.rs",
    ),
    (
        "ground_track_shift_u",
        "no reference rows; checked against fixed-seed Monte Carlo in tests/uncertain_rest.rs",
    ),
    (
        "hill_drift_per_orbit_u",
        "no reference rows; checked against fixed-seed Monte Carlo in tests/uncertain_rest.rs",
    ),
    (
        "hill_drift_rate_u",
        "no reference rows; checked against fixed-seed Monte Carlo in tests/uncertain_rest.rs",
    ),
    (
        "oberth_excess_speed_u",
        "no reference rows; checked against fixed-seed Monte Carlo in tests/uncertain_rest.rs",
    ),
    (
        "repeat_ground_track_semi_major_axis_u",
        "no reference rows; checked against fixed-seed Monte Carlo in tests/uncertain_rest.rs",
    ),
    (
        "cr3bp_acceleration_u",
        "no reference rows; checked against Monte Carlo or analytic derivatives in tests/uncertain_vectors.rs",
    ),
    (
        "cw_propagate_u",
        "no reference rows; checked against Monte Carlo or analytic derivatives in tests/uncertain_vectors.rs",
    ),
    (
        "cw_two_impulse_u",
        "no reference rows; checked against Monte Carlo or analytic derivatives in tests/uncertain_vectors.rs",
    ),
    (
        "jacobi_constant_u",
        "no reference rows; checked against Monte Carlo or analytic derivatives in tests/uncertain_vectors.rs",
    ),
    (
        "lambert_parabolic_time_u",
        "no reference rows; checked against Monte Carlo or analytic derivatives in tests/uncertain_vectors.rs",
    ),
    (
        "scale_u",
        "no reference rows; checked against Monte Carlo or analytic derivatives in tests/uncertain_vectors.rs",
    ),
];

fn documented() -> BTreeSet<String> {
    include_str!("../docs/pages/functions.md")
        .lines()
        .filter_map(|l| l.strip_prefix("### "))
        .map(|name| name.trim().to_string())
        .collect()
}

fn reported() -> BTreeSet<String> {
    include_str!("../docs/validation-report.json")
        .lines()
        .filter_map(|l| l.split("\"name\":\"").nth(1))
        .filter_map(|rest| rest.split('"').next())
        .map(str::to_string)
        .collect()
}

fn listed() -> Vec<&'static str> {
    NOT_IN_REPORT.iter().map(|(name, _)| *name).collect()
}

/// Given the functions page, when the report is read, then each documented function is in the
/// report or in the list with a reason.
#[test]
fn every_documented_function_is_in_the_report_or_listed() {
    let (docs, report, list) = (documented(), reported(), listed());
    assert!(docs.len() > 80 && report.len() > 50);
    let missing: Vec<_> = docs
        .iter()
        .filter(|n| !report.contains(*n) && !list.contains(&n.as_str()))
        .collect();
    assert!(
        missing.is_empty(),
        "documented, but not in the report or NOT_IN_REPORT: {missing:?}"
    );
}

/// Given the list, when it is read, then a name that is in the report too is an error, and every
/// reason is given.
#[test]
fn a_listed_function_is_not_in_the_report_and_has_a_reason() {
    let (docs, report) = (documented(), reported());
    for (name, reason) in NOT_IN_REPORT {
        assert!(
            !report.contains(name),
            "{name} is in the report and in NOT_IN_REPORT"
        );
        assert!(
            docs.contains(name),
            "{name} has no section on the functions page"
        );
        assert!(!reason.trim().is_empty(), "{name}: no reason");
    }
    assert_eq!(
        listed().len(),
        listed().into_iter().collect::<BTreeSet<_>>().len()
    );
}

/// Given the report, when each function is read, then it has an `f64` entry, and an `f32` entry
/// where the reference data has one.
#[test]
fn every_reported_function_has_an_f64_entry() {
    let text = include_str!("../docs/validation-report.json");
    for name in reported() {
        assert!(
            text.contains(&format!("{{\"name\":\"{name}\",\"type\":\"f64\"")),
            "{name}"
        );
    }
}

/// Given the pages with a sentence about the report, when read, then none gives the old number
/// of functions.
#[test]
fn no_page_gives_a_wrong_number_of_functions() {
    for (page, text) in [
        ("README.md", include_str!("../README.md")),
        ("docs/excel.md", include_str!("../docs/excel.md")),
    ] {
        for line in text
            .lines()
            .filter(|l| l.contains("validation-report.json"))
        {
            assert!(!line.contains("covers 28"), "{page}: {line}");
        }
    }
}
