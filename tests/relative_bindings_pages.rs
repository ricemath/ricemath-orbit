//! Given the 11 relative-motion and low-thrust functions, when the language pages are read,
//! then C, C#, Java and Python document them and the other languages name them as not offered.

use std::fs;

const NAMES: [&str; 11] = [
    "cw_state_transition",
    "cw_propagate",
    "cw_two_impulse",
    "hill_drift_per_orbit",
    "hill_drift_rate",
    "edelbaum_delta_v",
    "edelbaum_start_yaw",
    "constant_acceleration_time",
    "oberth_excess_speed",
    "ground_track_shift",
    "repeat_ground_track_semi_major_axis",
];

fn flat(name: &str) -> String {
    name.replace('_', "").to_lowercase()
}

fn page(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect(path)
}

#[test]
fn kept_pages_document_every_function() {
    for path in [
        "docs/c-api.md",
        "csharp/README.md",
        "java/README.md",
        "python/README.md",
    ] {
        let text = page(path);
        let heads: Vec<String> = text
            .lines()
            .filter(|l| l.starts_with("### "))
            .map(|l| {
                flat(
                    l.trim_start_matches("### ")
                        .split(['(', ' '])
                        .next()
                        .unwrap_or("")
                        .trim_matches('`')
                        .trim_start_matches("rm_orbit_"),
                )
            })
            .collect();
        for n in NAMES {
            assert!(heads.contains(&flat(n)), "{path} has no section for {n}");
        }
    }
}

#[test]
fn other_pages_name_the_functions_as_not_offered() {
    for path in [
        "docs/perl.md",
        "docs/matlab.md",
        "r/README.md",
        "fortran/README.md",
        "cobol/README.md",
    ] {
        let text = page(path);
        let lines: String = text
            .lines()
            .filter(|l| l.starts_with("Not in this language:"))
            .collect::<Vec<_>>()
            .join(" ");
        for n in NAMES {
            assert!(
                lines.contains(n)
                    || text.contains(&format!("### {n}"))
                    || text.contains(&format!("### `{n}`")),
                "{path} omits {n}"
            );
        }
    }
}
