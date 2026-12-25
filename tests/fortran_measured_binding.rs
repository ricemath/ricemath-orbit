//! Given the measured Fortran module, check it covers every in-scope function with a `_propagate`
//! export and that the page shows plain usage first. The numbers are proved by
//! `fortran/test/test_measured.f90`, which `fpm test` runs in tools/gate.sh.

const SCOPE: &str = include_str!("../docs/uncertainty-scope.md");
const MEASURED: &str = include_str!("../fortran/src/ricemath_orbit_measured.f90");
const TEST: &str = include_str!("../fortran/test/test_measured.f90");
const PAGE: &str = include_str!("../docs/pages/functions.md");

const HEADER: &str = include_str!("../capi/include/ricemath_orbit_uncertain.h");
const NO_PROPAGATE_EXPORT: &[&str] = &["classical_to_equinoctial", "equinoctial_to_classical"];

fn in_scope() -> Vec<String> {
    SCOPE
        .lines()
        .filter(|l| l.starts_with("| `") && l.contains("| in scope |"))
        .filter_map(|l| {
            let cell = l.split('|').nth(1)?.trim().trim_matches('`');
            cell.split("::").nth(1).map(str::to_string)
        })
        .collect()
}

#[test]
fn given_scope_when_read_then_each_function_has_both_measured_kinds_calling_propagate() {
    let names = in_scope();
    assert_eq!(names.len(), 42);
    let mut no_export = Vec::new();
    for n in &names {
        if !HEADER.contains(&format!("rm_orbit_{n}_propagate(")) {
            no_export.push(n.as_str());
            continue;
        }
        assert!(
            MEASURED.contains(&format!("interface orbit_{n}\n")),
            "{n}: generic"
        );
        assert!(
            MEASURED.contains(&format!("rm_orbit_{n}_propagate\"")),
            "{n}: f64 C call"
        );
        assert!(
            MEASURED.contains(&format!("rm_orbit_{n}_propagate_f32\"")),
            "{n}: f32 C call"
        );
    }
    // In-scope functions with no C `_propagate` export cannot be bound; the list must not change.
    assert_eq!(no_export, NO_PROPAGATE_EXPORT);
}

#[test]
fn given_measured_test_when_read_then_it_covers_the_rules() {
    for needle in [
        "uncertain_reference.tsv",
        "plain_unchanged",
        "covariance_and_exact",
        "near_limit",
        "negative std_dev error",
        "jump with no available output",
    ] {
        assert!(TEST.contains(needle), "{needle}");
    }
}

#[test]
fn given_page_when_read_then_measured_section_follows_plain_usage() {
    let sec = PAGE
        .split("## Use the functions from Fortran")
        .nth(1)
        .expect("section");
    let sec = sec.split("\n## ").next().unwrap();
    let plain = sec
        .find("call orbit_true_from_eccentric(1.0_dp")
        .expect("plain");
    let measured = sec.find("ricemath_orbit_measured").expect("measured");
    assert!(plain < measured);
    assert!(sec.contains("orbit_note_text"));
    assert!(sec.contains("Plain calls do not change"));
}
