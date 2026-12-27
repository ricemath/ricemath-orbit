//! Given a Linux build of the C library, when its dynamic section is read, then its `SONAME` is
//! `libricemath_orbit_capi.so`, and a program linked with the full path of the file records only
//! that short name, not the build folder.

#![cfg(target_os = "linux")]

use core::error::Error;
use std::path::{Path, PathBuf};
use std::process::Command;

type TestResult = Result<(), Box<dyn Error>>;

const SHORT_NAME: &str = "libricemath_orbit_capi.so";

/// The built shared library. `cargo test` builds only the rlib, so the test builds the cdylib
/// into the same profile folder: the folder whose parent is the target folder.
fn shared_library() -> Result<PathBuf, Box<dyn Error>> {
    let exe = std::env::current_exe()?;
    let profile = exe
        .ancestors()
        .find(|a| {
            a.parent()
                .and_then(Path::file_name)
                .is_some_and(|n| n == "target")
        })
        .ok_or("no target profile folder")?
        .to_path_buf();
    let mut build = Command::new(env!("CARGO"));
    build.args([
        "build",
        "--offline",
        "--locked",
        "-p",
        "ricemath-orbit-capi",
        "--lib",
    ]);
    if profile.file_name().is_some_and(|n| n == "release") {
        build.arg("--release");
    }
    let status = build.current_dir(env!("CARGO_MANIFEST_DIR")).status()?;
    assert!(status.success(), "building the shared library failed");
    Ok(profile.join(SHORT_NAME))
}

/// The dynamic section of a file, as text, from readelf -d.
fn dynamic_section(path: &Path) -> Result<String, Box<dyn Error>> {
    let out = Command::new("readelf").arg("-d").arg(path).output()?;
    assert!(
        out.status.success(),
        "readelf -d failed on {}",
        path.display()
    );
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// The names in the NEEDED entries of a dynamic section.
fn needed(section: &str) -> Vec<String> {
    section
        .lines()
        .filter(|l| l.contains("(NEEDED)"))
        .filter_map(|l| l.split('[').nth(1)?.split(']').next().map(str::to_owned))
        .collect()
}

#[test]
fn soname_is_the_short_name() -> TestResult {
    let lib = shared_library()?;
    assert!(lib.exists(), "missing {}", lib.display());
    let section = dynamic_section(&lib)?;
    let expected = format!("Library soname: [{SHORT_NAME}]");
    assert!(
        section.contains(&expected),
        "SONAME is not {SHORT_NAME}:\n{section}"
    );
    Ok(())
}

#[test]
fn program_linked_by_full_path_needs_only_the_short_name() -> TestResult {
    let lib = shared_library()?;
    assert!(lib.exists(), "missing {}", lib.display());
    let dir = std::env::temp_dir().join(format!("capi-soname-{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    let exe = dir.join("smoke");
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let status = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(manifest.join("include"))
        .arg(manifest.join("tests/smoke.c"))
        .arg(&lib)
        .args(["-lm", "-ldl", "-lpthread", "-o"])
        .arg(&exe)
        .status()?;
    assert!(status.success(), "linking with the full path failed");
    let names = needed(&dynamic_section(&exe)?);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(
        names.iter().any(|n| n == SHORT_NAME),
        "NEEDED has no {SHORT_NAME}: {names:?}"
    );
    assert!(
        names.iter().all(|n| !n.contains('/')),
        "NEEDED has a path: {names:?}"
    );
    Ok(())
}
