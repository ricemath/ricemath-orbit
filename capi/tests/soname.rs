//! Given a Linux build of the C library, when its dynamic section is read, then its `SONAME` is
//! `libricemath_orbit_capi.so`, and a program linked with the full path of the file records only
//! that short name, not the build folder.

#![cfg(target_os = "linux")]

use core::error::Error;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

type TestResult = Result<(), Box<dyn Error>>;

const SHORT_NAME: &str = "libricemath_orbit_capi.so";

/// Find the built shared library across Cargo's configured target directory and profiles.
fn shared_library() -> Option<PathBuf> {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map_or_else(|| manifest.join("../target"), PathBuf::from);
    let mut candidates = Vec::new();
    if let Some(triple) = std::env::var_os("CARGO_BUILD_TARGET") {
        let triple = PathBuf::from(triple);
        candidates.push(target.join(&triple).join("debug").join(SHORT_NAME));
        candidates.push(target.join(&triple).join("release").join(SHORT_NAME));
    }
    candidates.extend([
        target.join("debug").join(SHORT_NAME),
        target.join("release").join(SHORT_NAME),
        manifest.join("../release").join(SHORT_NAME),
    ]);
    if let Ok(exe) = std::env::current_exe() {
        for ancestor in exe.ancestors() {
            if ancestor.file_name().is_some_and(|name| name == "deps") {
                if let Some(profile) = ancestor.parent() {
                    candidates.push(profile.join(SHORT_NAME));
                }
            }
        }
    }
    candidates.into_iter().find(|path| path.is_file())
}

fn library_or_skip() -> Result<Option<PathBuf>, Box<dyn Error>> {
    if let Some(path) = shared_library() {
        return Ok(Some(path));
    }
    let target_differs = std::env::var("CARGO_BUILD_TARGET")
        .is_ok_and(|target| !target.starts_with(std::env::consts::ARCH));
    let target_triple_differs = std::env::current_exe().is_ok_and(|exe| {
        let target_root = std::env::var_os("CARGO_TARGET_DIR").map_or_else(
            || Path::new(env!("CARGO_MANIFEST_DIR")).join("../target"),
            PathBuf::from,
        );
        let target_root = target_root.canonicalize().unwrap_or(target_root);
        exe.canonicalize()
            .ok()
            .and_then(|path| path.strip_prefix(target_root).ok().map(Path::to_path_buf))
            .and_then(|path| {
                path.components()
                    .next()
                    .map(|component| component.as_os_str().to_owned())
            })
            .and_then(|component| component.to_str().map(str::to_owned))
            .and_then(|triple| triple.split('-').next().map(str::to_owned))
            .is_some_and(|arch| arch != std::env::consts::ARCH)
    });
    if cfg!(target_env = "musl") || target_differs || target_triple_differs {
        let _ = writeln!(
            std::io::stdout().lock(),
            "soname test skipped: shared library is unavailable for this target"
        );
        Ok(None)
    } else {
        Err(format!("missing shared library {SHORT_NAME}").into())
    }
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
    let Some(lib) = library_or_skip()? else {
        return Ok(());
    };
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
    let Some(lib) = library_or_skip()? else {
        return Ok(());
    };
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
