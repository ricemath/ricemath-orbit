//! Gate coverage: each C function with a `_u` or `_propagate` form (the `_f32` form counts with its
//! f64 form) has a same-name overload in the Measured packages of `ada/src/`, or is in `EXCEPTIONS`
//! with a reason. Scenarios: `tests/features/ada_uncertainty_coverage.feature`.
//! The removal check works on a copy in a temporary directory, never on the real files.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// (C base name, reason). A reason is never "not written yet".
const EXCEPTIONS: &[(&str, &str)] = &[];

const HEADER: &str = "capi/include/ricemath_orbit_uncertain.h";

fn header_functions(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for piece in text.split("rm_orbit_").skip(1) {
        let word: String = piece
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        if !piece[word.len()..].starts_with('(') {
            continue;
        }
        let rest = word.as_str();
        for suffix in ["_f32_u", "_propagate_f32", "_u", "_propagate"] {
            if let Some(base) = rest.strip_suffix(suffix) {
                out.insert(base.to_string());
                break;
            }
        }
    }
    out
}

fn ada_overloads(dir: &Path) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        if !(name.contains("measured")
            && std::path::Path::new(&name)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("ads")))
        {
            continue;
        }
        for line in fs::read_to_string(&path).unwrap().lines() {
            let t = line.trim_start().to_ascii_lowercase();
            for kw in ["function ", "procedure "] {
                if let Some(rest) = t.strip_prefix(kw) {
                    let id: String = rest
                        .chars()
                        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                        .collect();
                    out.insert(id);
                }
            }
        }
    }
    out
}

fn missing(header: &str, ada_dir: &Path) -> Vec<String> {
    let have = ada_overloads(ada_dir);
    header_functions(header)
        .into_iter()
        .filter(|f| !have.contains(f) && !EXCEPTIONS.iter().any(|(n, _)| n == f))
        .collect()
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn all_functions_covered() {
    let header = fs::read_to_string(root().join(HEADER)).unwrap();
    assert!(header_functions(&header).len() > 30);
    let m = missing(&header, &root().join("ada/src"));
    assert!(m.is_empty(), "no Ada overload for: {m:?}");
}

#[test]
fn removed_form_fails_the_test() {
    let header = fs::read_to_string(root().join(HEADER)).unwrap();
    let tmp = std::env::temp_dir().join(format!("ada_cov_{}", std::process::id()));
    fs::create_dir_all(&tmp).unwrap();
    for entry in fs::read_dir(root().join("ada/src")).unwrap() {
        let p = entry.unwrap().path();
        if p.extension().is_some_and(|e| e == "ads") {
            let text = fs::read_to_string(&p).unwrap();
            let edited = text.replace("function Hohmann", "function Hohmann_Gone");
            fs::write(tmp.join(p.file_name().unwrap()), edited).unwrap();
        }
    }
    let m = missing(&header, &tmp);
    fs::remove_dir_all(&tmp).unwrap();
    assert!(
        m.contains(&"hohmann".to_string()),
        "removed form not named: {m:?}"
    );
}

#[test]
fn exceptions_have_reasons() {
    for (name, reason) in EXCEPTIONS {
        assert_ne!(name, "");
        assert!(reason.len() > 10);
        assert!(!reason.to_ascii_lowercase().contains("not written yet"));
    }
}

#[test]
fn gate_runs_coverage_test() {
    let gate = fs::read_to_string(root().join("tools/gate.sh")).unwrap();
    assert!(gate.contains("ada_uncertainty_coverage"));
}
