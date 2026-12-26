//! Given the release-ci workflow, when its jobs are read, then each of the three jobs tests the
//! unpacked crate package, as a user gets it. This test reads a file of the repository, so the
//! platform jobs do not run it; `tools/gate.sh` does.

use std::fs;
use std::path::PathBuf;

fn workflow() -> std::io::Result<String> {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.github/workflows/release-ci.yml");
    fs::read_to_string(path)
}

/// The text of one job: from its key to the next job key.
fn job<'a>(text: &'a str, name: &str) -> Result<&'a str, String> {
    let start = text
        .find(&format!("\n  {name}:\n"))
        .ok_or_else(|| format!("missing job {name}"))?;
    let rest = &text[start + 1..];
    let end = rest
        .match_indices("\n  ")
        .map(|(at, _)| at)
        .find(|&at| {
            let line = rest[at + 1..].lines().next().unwrap_or("");
            line.starts_with("  ") && !line.starts_with("   ") && line.ends_with(':') && at > 0
        })
        .unwrap_or(rest.len());
    Ok(&rest[..end])
}

#[test]
fn each_job_tests_the_unpacked_package() -> Result<(), Box<dyn core::error::Error>> {
    // Given release-ci.yml, when each job is read, then it packs, unpacks and tests the crate.
    let text = workflow()?;
    for name in ["native", "musl", "emulated"] {
        let body = job(&text, name)?;
        assert!(
            body.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}: no cargo package"
        );
        assert!(body.contains("tar -xzf"), "{name}: no unpack step");
        assert!(
            body.contains("\"$LIB_CRATE\"-"),
            "{name}: the crate name is not LIB_CRATE"
        );
    }
    assert!(job(&text, "native")?.contains("cargo test --release"));
    assert!(job(&text, "musl")?.contains("cargo test --release"));
    let emulated = job(&text, "emulated")?;
    assert!(emulated.contains("cross test --release --target ${{ matrix.target }}"));
    assert!(emulated.contains("CROSS_CONFIG"));
    Ok(())
}

#[test]
fn native_and_alpine_check_for_exactly_one_crate_file() -> Result<(), Box<dyn core::error::Error>> {
    // Given release-ci.yml, when the native and Alpine jobs are read, then each checks for one .crate file.
    let text = workflow()?;
    for name in ["native", "musl"] {
        assert!(
            job(&text, name)?.contains("expected exactly one .crate file"),
            "{name}: no check for one .crate file"
        );
    }
    Ok(())
}

#[test]
fn windows_path_goes_through_cygpath() -> Result<(), Box<dyn core::error::Error>> {
    // Given release-ci.yml, when the native job is read, then the Windows path goes through cygpath.
    let text = workflow()?;
    let native = job(&text, "native")?;
    assert!(native.contains("\"$RUNNER_OS\" = Windows"));
    assert!(native.contains("cygpath -u \"$pkg_dir\""));
    Ok(())
}

#[test]
fn cross_config_names_each_target_of_the_job() -> Result<(), Box<dyn core::error::Error>> {
    // Given .github/cross.toml, when read, then each target has a table and two use the native runner.
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.github/cross.toml");
    let text = fs::read_to_string(path)?;
    let workflow = workflow()?;
    for target in [
        "i686-unknown-linux-gnu",
        "armv7-unknown-linux-gnueabihf",
        "s390x-unknown-linux-gnu",
        "riscv64gc-unknown-linux-gnu",
        "powerpc64le-unknown-linux-gnu",
    ] {
        assert!(workflow.contains(target), "{target} is not in the job");
        assert!(
            text.contains(&format!("[target.{target}]")),
            "{target} has no table"
        );
    }
    assert_eq!(text.matches("runner = \"native\"").count(), 2);
    Ok(())
}
