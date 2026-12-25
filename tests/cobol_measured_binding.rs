//! Given the measured COBOL copybooks, check each in-scope function with a C `_propagate` export has
//! a `-U` paragraph that calls it with arrays by reference, the generated files are current, and the
//! page shows plain usage first. The numbers are proved by `cobol/tests/UREF.cob` (reference table)
//! and `cobol/example/UEXAMPLE.cob` (covariance, errors, notes), built with `cobc` and the C archive.

#[cfg(unix)]
use std::process::Command;

#[cfg(unix)]
mod tool_present;

const SCOPE: &str = include_str!("../docs/uncertainty-scope.md");
const CALLS: &str = include_str!("../cobol/copybooks/RMORBIT-U-CALLS.cpy");
const HEADER: &str = include_str!("../capi/include/ricemath_orbit_uncertain.h");
const EXAMPLE: &str = include_str!("../cobol/example/UEXAMPLE.cob");
const PAGE: &str = include_str!("../docs/pages/functions.md");
const NO_PROPAGATE_EXPORT: &[&str] = &[];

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
fn given_scope_when_read_then_each_function_has_a_u_paragraph_over_propagate() {
    let names = in_scope();
    assert_eq!(names.len(), 42);
    let mut no_export = Vec::new();
    for n in &names {
        if !HEADER.contains(&format!("rm_orbit_{n}_propagate(")) {
            no_export.push(n.as_str());
            continue;
        }
        let para = format!("       {}-U.\n", n.to_uppercase().replace('_', "-"));
        assert!(CALLS.contains(&para), "{n}: paragraph");
        assert!(
            CALLS.contains(&format!("\"rm_orbit_{n}_propagate\"")),
            "{n}: C call"
        );
    }
    assert_eq!(no_export, NO_PROPAGATE_EXPORT);
    assert!(CALLS.contains("BY REFERENCE U-VALUE(1)"));
    assert!(CALLS.contains("rm_orbit_note_text"));
}

#[cfg(unix)]
#[test]
fn given_generator_when_checked_then_files_are_current() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let out = Command::new("python3")
        .args(["-I", "cobol/tools/gen_cobol_u.py", "--check"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn given_example_when_read_then_it_covers_the_rules() {
    for needle in [
        "nominal differs from plain",
        "std_dev",
        "U-NOTE-NEAR-LIMIT",
        "near_limit",
        "U-USE-CORR",
        "jump with no available output",
        "exact inputs",
    ] {
        assert!(EXAMPLE.contains(needle), "{needle}");
    }
}

#[test]
fn given_page_when_read_then_measured_section_follows_plain_usage() {
    let sec = PAGE
        .split("## Use the functions from COBOL")
        .nth(1)
        .expect("section");
    let sec = sec.split("\n## ").next().unwrap();
    let plain = sec
        .find("CALL STATIC \"rm_orbit_true_from_eccentric\"")
        .expect("plain");
    let measured = sec.find("TRUE-FROM-ECCENTRIC-U").expect("measured");
    assert!(plain < measured);
    assert!(sec.contains("RM-NOTE-TEXT-U"));
    assert!(sec.contains("Plain calls do not change"));
}
