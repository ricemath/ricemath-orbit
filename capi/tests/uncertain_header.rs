//! Checks the optional uncertainty header: C99 and C++ compile, layouts, notes, packaging.

use std::fs;
use std::path::PathBuf;
#[cfg(unix)]
use std::process::Command;

#[cfg(unix)]
mod tool_present;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn c99_probe_compiles_links_and_runs() {
    if !tool_present::tool_present("gcc", "--version") {
        return;
    }
    let target =
        std::env::var_os("CARGO_TARGET_DIR").map_or_else(|| root().join("target"), PathBuf::from);
    let dir = target.join("debug");
    fs::create_dir_all(&dir).unwrap();
    let st = dir.join("libricemath_orbit_capi.a");
    // The static library is not a test dependency: build it here so the test stands alone.
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let built = Command::new(cargo)
        .args(["build", "--offline", "-p", "ricemath-orbit-capi"])
        .current_dir(root())
        .status()
        .unwrap();
    assert!(built.success(), "cargo build of the capi crate failed");
    assert!(st.exists(), "build the capi crate first");
    let out = dir.join("uncertain_probe");
    let ok = Command::new("gcc")
        .args([
            "-std=c99",
            "-Wall",
            "-Wextra",
            "-Wpedantic",
            "-Werror",
            "-I",
        ])
        .arg(root().join("capi/include"))
        .arg(root().join("tests/c_probe/uncertain_abi.c"))
        .arg(&st)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&out)
        .status()
        .unwrap();
    assert!(ok.success());
    assert!(Command::new(&out).status().unwrap().success());
}

#[cfg(unix)]
#[test]
fn cpp_includes_in_both_orders() {
    if !tool_present::tool_present("g++", "--version") {
        return;
    }
    let dir = root().join("target");
    fs::create_dir_all(&dir).unwrap();
    for (n, order) in [
        "#include \"ricemath_orbit.h\"\n#include \"ricemath_orbit_uncertain.h\"\n",
        "#include \"ricemath_orbit_uncertain.h\"\n#include \"ricemath_orbit.h\"\n",
    ]
    .iter()
    .enumerate()
    {
        let src = format!(
            "{order}static_assert(sizeof(rm_measured_out_f32) == 12, \"layout\");\nint main() {{ return 0; }}\n"
        );
        let f = dir.join(format!("uncertain_probe_{n}.cpp"));
        fs::write(&f, src).unwrap();
        let ok = Command::new("g++")
            .args([
                "-std=c++11",
                "-Wall",
                "-Wextra",
                "-Werror",
                "-fsyntax-only",
                "-I",
            ])
            .arg(root().join("capi/include"))
            .arg(&f)
            .status()
            .unwrap();
        assert!(ok.success());
    }
}

#[test]
fn archive_workflow_names_both_headers() {
    let wf = fs::read_to_string(root().join(".github/workflows/c-release.yml")).unwrap();
    assert!(wf.contains("ricemath_orbit_uncertain.h"));
    assert!(wf.contains("include/$LIB_HEADER_UNCERTAIN"));
}

#[test]
fn plain_header_has_no_uncertainty_names() {
    let h = fs::read_to_string(root().join("capi/include/ricemath_orbit.h")).unwrap();
    assert!(!h.contains("rm_measured") && !h.contains("note_text"));
}
