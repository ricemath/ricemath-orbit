//! Checks the C release workflow file and the C API document.

use std::fs;
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn read(rel: &str) -> std::io::Result<String> {
    fs::read_to_string(root().join(rel))
}

fn check_workflow(text: &str) -> Result<(), String> {
    for needle in ["'v*'", "'c-v*'", "workflow_dispatch:", "SHA256SUMS.txt"] {
        if !text.contains(needle) {
            return Err(format!("missing {needle}"));
        }
    }
    for target in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
    ] {
        if !text.contains(target) {
            return Err(format!("missing target {target}"));
        }
    }
    for line in text.lines() {
        if let Some(pos) = line.find("uses:") {
            let spec = line[pos + 5..].split('#').next().unwrap_or("").trim();
            let sha = spec.rsplit('@').next().unwrap_or("");
            if !spec.contains('@') || sha.len() != 40 || !sha.chars().all(|c| c.is_ascii_hexdigit())
            {
                return Err(format!("unpinned action: {line}"));
            }
        }
    }
    let release = text.split("\n  release:").nth(1).ok_or("no release job")?;
    let cond = release
        .lines()
        .find(|l| l.trim_start().starts_with("if:"))
        .ok_or("release job has no if")?;
    if !cond.contains("github.event_name == 'push'") || !cond.contains("refs/tags/c-v") {
        return Err("release job not gated on tag push".into());
    }
    Ok(())
}

#[test]
fn workflow_is_valid() -> Result<(), Box<dyn core::error::Error>> {
    check_workflow(&read(".github/workflows/c-release.yml")?)?;
    Ok(())
}

#[test]
fn macos_targets_use_supported_native_runners() -> std::io::Result<()> {
    let text = read(".github/workflows/c-release.yml")?;
    for (target, runner) in [
        ("x86_64-apple-darwin", "macos-15-intel"),
        ("aarch64-apple-darwin", "macos-15"),
    ] {
        assert!(
            text.contains(&format!("- target: {target}\n            os: {runner}\n")),
            "{target} must build on its supported native runner {runner}"
        );
    }
    Ok(())
}

#[test]
fn workflow_check_fails_when_release_is_not_gated() -> std::io::Result<()> {
    let text = read(".github/workflows/c-release.yml")?.replace(
        "github.event_name == 'push'",
        "github.event_name == 'workflow_dispatch'",
    );
    assert!(check_workflow(&text).is_err());
    Ok(())
}

#[test]
fn workflow_check_fails_when_pin_removed() -> std::io::Result<()> {
    let text = read(".github/workflows/c-release.yml")?
        .replace("@3d3c42e5aac5ba805825da76410c181273ba90b1", "@v7");
    assert!(check_workflow(&text).is_err());
    Ok(())
}

#[test]
fn docs_list_prebuilt_archives() -> std::io::Result<()> {
    let doc = read("docs/c-api.md")?;
    assert!(doc.contains("## Prebuilt archives"));
    assert!(doc.contains("https://github.com/ricemath/ricemath-orbit/releases"));
    assert!(doc.contains("ricemath-orbit-capi-<version>-<target>"));
    assert!(doc.contains("sha256sum -c SHA256SUMS.txt"));
    Ok(())
}

#[test]
fn workflow_has_ten_archives_with_level_flags() -> std::io::Result<()> {
    let text = read(".github/workflows/c-release.yml")?;
    let matrix = text.split("    runs-on:").next().unwrap_or("");
    assert_eq!(matrix.matches("- target:").count(), 10);
    assert_eq!(matrix.matches("level: baseline").count(), 6);
    assert_eq!(matrix.matches("level: x86-64-v3").count(), 2);
    assert_eq!(matrix.matches("level: x86-64-v4").count(), 2);
    assert!(matrix.contains("- target: aarch64-pc-windows-msvc\n            os: windows-11-arm\n"));
    assert!(text.contains("RUSTFLAGS=-C target-cpu=$LEVEL -C target-feature=-fma"));
    assert!(!text.contains("target-cpu=native"));
    assert!(text.contains("test \"${#archives[@]}\" -eq 10"));
    assert!(text.contains("-arch=$arch -host_arch=$arch"));
    assert!(text.contains("built and not run"));
    assert!(text.contains("test_replay.py"));
    Ok(())
}

#[test]
fn docs_table_lists_normal_archive_first() -> std::io::Result<()> {
    let doc = read("docs/c-api.md")?;
    let first = doc
        .find("-x86_64-unknown-linux-gnu` |")
        .ok_or(std::io::ErrorKind::NotFound)?;
    let level = doc
        .find("-x86-64-v3` |")
        .ok_or(std::io::ErrorKind::NotFound)?;
    assert!(first < level);
    assert!(doc.contains("/lib64/ld-linux-x86-64.so.2 --help"));
    assert!(doc.contains("aarch64-pc-windows-msvc"));
    Ok(())
}

#[test]
fn workflow_checks_the_library_name_and_runs_it_relocated() -> std::io::Result<()> {
    // Given the C release workflow, when its steps are read, then it checks the install name or
    // SONAME of the staged shared library, and runs the staged library from a copied folder with
    // the build folder moved away.
    let text = read(".github/workflows/c-release.yml")?;
    for needle in [
        "Check the name of the staged shared library",
        "otool -D \"$PACKAGE/lib/$SHARED\"",
        "readelf -d \"$PACKAGE/lib/$SHARED\"",
        "@rpath/lib${LIB_CAPI_FILE}.dylib",
        "lib${LIB_CAPI_FILE}.so",
        "Run the staged library from a folder with no build folder",
        "cp -R \"$PACKAGE\" \"$relocated\"",
        "mv \"target/$TARGET/release\" \"target/moved-release-$TARGET\"",
        "-Wl,-rpath,\"$relocated/lib\"",
        "target/capi-smoke-relocated",
    ] {
        assert!(text.contains(needle), "missing {needle}");
    }
    Ok(())
}
