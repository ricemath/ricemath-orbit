//! Given the 12 three-body and covariance functions, when the Fortran and COBOL folders are read,
//! then each folder offers every function with a replay test, and no page lists one as not offered.

use std::fs;

const NAMES: [&str; 12] = [
    "cr3bp_mass_ratio",
    "cr3bp_angular_rate",
    "cr3bp_time_to_si",
    "cr3bp_time_from_si",
    "cr3bp_to_si",
    "cr3bp_from_si",
    "cr3bp_acceleration",
    "jacobi_constant",
    "lagrange_points",
    "state_transition_matrix",
    "propagate_covariance",
    "propagate_covariance_with_noise",
];

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect(path)
}

fn omitted(page: &str) -> Vec<&str> {
    page.lines()
        .filter_map(|line| line.strip_prefix("Not in this language:"))
        .flat_map(|line| line.split(',').map(str::trim))
        .collect()
}

#[test]
fn fortran_has_each_function_a_replay_and_a_page_section() {
    let module = read("fortran/src/ricemath_orbit.f90");
    let test = read("fortran/test/test_three_body.f90");
    let page = read("fortran/README.md");
    let omitted = omitted(&page);
    assert!(
        test.contains("three_body.tsv"),
        "the test reads the file in place"
    );
    for n in NAMES {
        for kind in ["f64", "f32"] {
            assert!(
                module.contains(&format!("subroutine orbit_{n}_{kind}(")),
                "{n}: {kind} procedure"
            );
        }
        assert!(
            module.contains(&format!("bind(C, name=\"rm_orbit_{n}\")"))
                && module.contains(&format!("bind(C, name=\"rm_orbit_{n}_f32\")")),
            "{n}: C binding"
        );
        assert!(test.contains(&format!("orbit_{n}(")), "{n}: replay call");
        assert!(
            test.contains(&format!("'{n}'")) || test.contains(&format!("'{n} ")),
            "{n}: replay or invalid input"
        );
        assert!(
            page.contains(&format!("### `{n}`")),
            "fortran/README.md has no section for {n}"
        );
        assert!(
            !omitted.contains(&n),
            "fortran/README.md lists {n} as not offered"
        );
    }
}

#[test]
fn cobol_replays_and_documents_each_function() {
    let program = read("cobol/tests/REPLAY.cob");
    let page = read("cobol/README.md");
    let generator = read("cobol/tools/gen_cobol.py");
    let omitted = omitted(&page);
    assert!(
        generator.contains("\"three_body\""),
        "the generator reads three_body.tsv"
    );
    for n in NAMES {
        assert!(
            program.contains(&format!("WHEN \"{n}\"")),
            "REPLAY.cob has no call of {n}"
        );
        assert!(
            generator.contains(&format!("\"{n}\"")),
            "gen_cobol.py has no invalid input for {n}"
        );
        assert!(
            page.contains(&format!("### {n}")),
            "cobol/README.md has no section for {n}"
        );
        assert!(
            !omitted.contains(&n),
            "cobol/README.md lists {n} as not offered"
        );
    }
}

#[test]
fn omissions_match_whole_function_names() {
    let page = "Not in this language: cr3bp_mass_ratio_u, cw_propagate_u\n\nNot in this language: cw_propagate";
    let names = omitted(page);
    assert!(names.contains(&"cr3bp_mass_ratio_u"));
    assert!(!names.contains(&"cr3bp_mass_ratio"));
    assert!(names.contains(&"cw_propagate"));
    assert!(!omitted("Not in this language: cw_propagate_u").contains(&"cw_propagate"));
}
