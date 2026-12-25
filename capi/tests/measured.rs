//! Given the measured `_u` and `_f32_u` exports of the C library, when a C99 program calls them,
//! then values equal the plain calls, deviations equal the propagation calls, notes and errors
//! follow the contract and four threads agree. Feature: `tests/features/orbit_uncertain_calls.feature`.
#[cfg(all(unix, not(target_env = "musl")))]
mod tool_present;

/// Build the static library once for every test in this file (tests run in parallel threads).
#[cfg(test)]
#[cfg(all(unix, not(target_env = "musl")))]
fn build_lib() {
    static BUILD: std::sync::Once = std::sync::Once::new();
    BUILD.call_once(|| {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
        let built = std::process::Command::new(cargo)
            .args(["build", "--offline", "-p", "ricemath-orbit-capi"])
            .current_dir(&root)
            .status()
            .unwrap();
        assert!(built.success());
    });
}
#[cfg(test)]
mod tests {
    fn root() -> std::path::PathBuf {
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    /// Scenario: Cover every measured C signature: each export has a declaration in both forms.
    #[test]
    fn header_declares_every_measured_export() {
        let src = std::fs::read_to_string(root().join("capi/src/measured_c.rs")).unwrap();
        let header =
            std::fs::read_to_string(root().join("capi/include/ricemath_orbit_uncertain.h"))
                .unwrap();
        let mut count = 0;
        for name in src
            .split(|c: char| !(c.is_alphanumeric() || c == '_'))
            .filter(|w| w.starts_with("rm_orbit_") && w.ends_with("_u"))
        {
            assert!(
                header.contains(&format!("int32_t {name}(")),
                "{name} is not declared"
            );
            count += 1;
        }
        assert_eq!(count, 84);
    }

    /// Scenario: Preserve the plain C library: the plain header has no measured declaration.
    #[test]
    fn plain_header_is_not_changed() {
        let plain = std::fs::read_to_string(root().join("capi/include/ricemath_orbit.h")).unwrap();
        assert!(!plain.contains("rm_measured"));
        assert!(!plain.contains("_u("));
    }

    /// Scenario: Replay both C uncertainty forms, preserve notes and errors, use four threads.
    #[cfg(all(unix, not(target_env = "musl")))]
    #[test]
    fn c99_program_uses_measured_calls() {
        if !crate::tool_present::tool_present("gcc", "--version") {
            return;
        }
        let root = root();
        super::build_lib();
        let out = root.join("target/debug/measured_probe");
        let ok = std::process::Command::new("gcc")
            .args([
                "-std=c99",
                "-Wall",
                "-Wextra",
                "-Wpedantic",
                "-Werror",
                "-I",
            ])
            .arg(root.join("capi/include"))
            .arg(root.join("tests/c_probe/measured_abi.c"))
            .arg(root.join("target/debug/libricemath_orbit_capi.a"))
            .args(["-ldl", "-lpthread", "-lm", "-o"])
            .arg(&out)
            .status()
            .unwrap();
        assert!(ok.success());
        assert_eq!(
            std::process::Command::new(&out).status().unwrap().code(),
            Some(0)
        );
    }
}

#[cfg(test)]
mod doc {
    /// Scenario: Explain optional uncertainty to C callers: the page shows the compiled example.
    #[test]
    fn page_shows_the_example_and_ends_with_the_lower_level_form() {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
        let page = std::fs::read_to_string(root.join("docs/c-api.md")).unwrap();
        let example = std::fs::read_to_string(root.join("capi/examples/measured.c")).unwrap();
        assert!(page.contains(&example));
        let plain = page.find("## Quick start").unwrap();
        let measured = page.find("## Numbers with an uncertainty").unwrap();
        assert!(plain < measured);
        assert!(page.rfind("### Lower-level form").unwrap() > measured);
        #[cfg(all(unix, not(target_env = "musl")))]
        {
            if !crate::tool_present::tool_present("gcc", "--version") {
                return;
            }
            crate::build_lib();
            let out = root.join("target/debug/measured_example");
            let ok = std::process::Command::new("gcc")
                .args([
                    "-std=c99",
                    "-Wall",
                    "-Wextra",
                    "-Wpedantic",
                    "-Werror",
                    "-I",
                ])
                .arg(root.join("capi/include"))
                .arg(root.join("capi/examples/measured.c"))
                .arg(root.join("target/debug/libricemath_orbit_capi.a"))
                .args(["-ldl", "-lpthread", "-lm", "-o"])
                .arg(&out)
                .status()
                .unwrap();
            assert!(ok.success());
            let run = std::process::Command::new(&out).output().unwrap();
            let text = String::from_utf8(run.stdout).unwrap();
            assert!(page.contains(text.trim_end()));
        }
    }
}
