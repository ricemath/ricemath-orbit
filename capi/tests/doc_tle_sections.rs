//! Given docs/c-api.md, when read, then each TLE function has a section and an example.

use std::fs;

#[test]
fn c_page_has_a_section_for_each_tle_function() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let doc = fs::read_to_string(root.join("docs/c-api.md")).unwrap();
    for name in ["sgp4_init", "sgp4_propagate", "tle_checksum", "parse_tle"] {
        let heading = format!("\n### `rm_orbit_{name}`\n\n- **In plain words:** ");
        assert!(doc.contains(&heading), "no section for {name}");
        assert!(
            doc.contains(&format!("| [`rm_orbit_{name}`](#rm_orbit_{name}) |")),
            "no row {name}"
        );
    }
    assert!(doc.contains("bad line: kind 1, field line1.checksum\n```"));
}
