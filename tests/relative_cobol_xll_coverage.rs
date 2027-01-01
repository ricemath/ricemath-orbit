//! Given the 11 relative-motion and low-thrust functions, when the COBOL and Excel XLL folders are read,
//! then each folder offers every function under its C name, with no exception.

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

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect(path)
}

#[test]
fn cobol_replays_and_documents_every_function() {
    let program = read("cobol/tests/REPLAY.cob");
    let page = read("cobol/README.md");
    let omitted: Vec<&str> = page
        .lines()
        .filter_map(|line| line.strip_prefix("Not in this language:"))
        .flat_map(|line| line.split(',').map(str::trim))
        .collect();
    for n in NAMES {
        assert!(
            program.contains(&format!("WHEN \"{n}\"")),
            "REPLAY.cob has no call of {n}"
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
fn xll_registers_and_documents_every_function() {
    let list = read("excel-xll/src/udf_list_r.h");
    let page = read("docs/excel-xll.md");
    for n in NAMES {
        assert!(
            list.contains(&format!("UDF({n}, ")),
            "excel-xll has no row for {n}"
        );
        let id = format!("| `ORBIT.{}` |", n.to_uppercase());
        assert!(page.contains(&id), "docs/excel-xll.md has no row for {n}");
    }
}

#[test]
fn xll_test_reads_the_reference_file_in_place() {
    let test = read("excel-xll/tests/relative.h");
    assert!(
        test.contains("tests/data/relative.tsv")
            || read("excel-xll/tests/harness.c").contains("tests/data/relative.tsv")
    );
    assert!(
        test.contains("xltypeMulti"),
        "the XLL test must pass one range"
    );
}
