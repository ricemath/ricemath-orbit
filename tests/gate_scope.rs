//! The review gate's scope rules: their self-test, run against tools/gate.sh.
//! Given `tools/gate_scope.py`, when `python3 -I tools/gate_scope.py --self-test` runs, then it exits 0.
//! Given no `python3` or no `tools/` (the crate package), when the test runs, then it passes with a message.

use std::path::Path;
use std::process::Command;

#[test]
fn given_gate_scope_when_self_test_runs_then_it_passes() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate_scope.py");
    if !script.exists() {
        eprintln!("gate_scope self-test skipped: tools/gate_scope.py is not in this package");
        return;
    }
    let Ok(out) = Command::new("python3")
        .arg("-I")
        .arg(&script)
        .arg("--self-test")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
    else {
        eprintln!("gate_scope self-test skipped: python3 is not installed");
        return;
    };
    assert!(
        out.status.success(),
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}
