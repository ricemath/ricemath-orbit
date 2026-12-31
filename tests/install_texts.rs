//! Tests for install text checks.

use std::fs;
use std::path::Path;
use std::process::Command;

#[test]
fn install_texts_check_passes_on_repo() {
    let script = Path::new("tools/check_install_texts.py");
    if !script.exists() {
        eprintln!("tools/check_install_texts.py absent (unpacked crate); skipping");
        return;
    }
    let out = Command::new("python3")
        .args(["-I", "tools/check_install_texts.py"])
        .output()
        .expect("run check_install_texts.py");
    assert!(
        out.status.success(),
        "check_install_texts.py failed:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn install_texts_check_rejects_absent_registry_wording() {
    let script = Path::new("tools/check_install_texts.py");
    if !script.exists() {
        eprintln!("tools/check_install_texts.py absent (unpacked crate); skipping");
        return;
    }
    let tmp = std::env::temp_dir().join(format!("orbit-install-texts-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).expect("create temp dir");
    fs::write(tmp.join("README.md"), "The package is not on NuGet yet.\n")
        .expect("write README.md");

    let out = Command::new("python3")
        .args(["-I", "tools/check_install_texts.py"])
        .arg(&tmp)
        .output()
        .expect("run check_install_texts.py on temp dir");
    let _ = fs::remove_dir_all(&tmp);

    assert!(
        !out.status.success(),
        "expected check_install_texts.py to fail on absent registry wording"
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("README.md"),
        "expected stderr to name README.md, got: {stderr}"
    );
}
