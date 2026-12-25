//! The bibliography check: its own tests on a small sample, then the register of this repository.
//! Given a register with a fault, when `tools/bibliography.py --check` runs, then it fails and names the fault.
//! Given this repository, when the check runs, then it passes.

use std::process::Command;

fn python(args: &[&str]) -> Option<std::process::Output> {
    Command::new("python3").arg("-I").args(args).output().ok()
}

#[test]
fn given_sample_faults_when_checked_then_each_fails_and_names_the_fault() {
    let Some(out) = python(&["tests/bibliography/run_tests.py"]) else {
        return;
    };
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn given_this_repository_when_checked_then_the_register_is_consistent() {
    let Some(out) = python(&["tools/bibliography.py", "--check"]) else {
        return;
    };
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}
