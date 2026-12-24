//! Given the plain Fortran binding, check it covers every in-scope function that has a C export.
//! Numeric bit equality and C error codes are proved by the fpm tests that tools/gate.sh runs.

const SCOPE: &str = include_str!("../docs/uncertainty-scope.md");
const MODULE: &str = include_str!("../fortran/src/ricemath_orbit.f90");
const GATE: &str = include_str!("../tools/gate.sh");
const EXAMPLE: &str = include_str!("../fortran/example/orbit_example.f90");
const PAGE: &str = include_str!("../docs/pages/functions.md");

/// In-scope functions with no C export. The list is empty; the test fails if it changes.
const LATER_WORK: &[&str] = &[];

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
fn given_scope_when_bound_then_each_function_has_both_kinds_calling_c() {
    let names = in_scope();
    assert_eq!(names.len(), 42, "scope table changed: {names:?}");
    let mut later = Vec::new();
    for n in &names {
        let c64 = format!("bind(C, name=\"rm_orbit_{n}\")");
        if !MODULE.contains(&c64) {
            later.push(n.as_str());
            continue;
        }
        assert!(
            MODULE.contains(&format!("bind(C, name=\"rm_orbit_{n}_f32\")")),
            "{n}: f32 export"
        );
        assert!(
            MODULE.contains(&format!("module procedure orbit_{n}_f64, orbit_{n}_f32"))
                || MODULE.contains(&format!("orbit_{n}_f64, orbit_{n}_f32")),
            "{n}: generic interface"
        );
        assert!(
            MODULE.contains(&format!("function orbit_{n}_f64("))
                || MODULE.contains(&format!("subroutine orbit_{n}_f64(")),
            "{n}: f64 procedure"
        );
        assert!(MODULE.contains(&format!("c_{n}(")), "{n}: calls C");
    }
    assert_eq!(later, LATER_WORK, "later-work list changed");
}

#[test]
fn given_gate_when_read_then_gfortran_is_required_and_example_is_run() {
    assert!(GATE.contains("require_tool gfortran"));
    assert!(GATE.contains("fpm run --example orbit_example"));
    assert!(EXAMPLE.contains("call orbit_propagate"));
    assert!(EXAMPLE.contains("call orbit_true_from_eccentric"));
}

#[test]
fn given_functions_page_when_read_then_fortran_section_shows_plain_usage() {
    let sec = PAGE
        .split("## Use the functions from Fortran")
        .nth(1)
        .expect("section")
        .split("\n## ")
        .next()
        .unwrap();
    assert!(sec.contains("use ricemath_orbit"));
    assert!(sec.contains("call orbit_true_from_eccentric"));
}
