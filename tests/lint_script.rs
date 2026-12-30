//! Tests of `tools/lint.sh` in a temporary git repository with two language folders and a false linter.
//! Given a clean branch, when `sh tools/lint.sh` runs, then it names no language.
//! Given a new file in one language folder, when it runs, then it lints this language only.
//! Given a finding, when it runs, then it exits 1 and names the language.
//! Given a tool that is not installed, when the script needs it, then it fails.
//! Given no `tools/lint.sh` or no `git` (the crate package), when the tests run, then they pass with a message.

#![cfg(unix)]

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const SYSTEM_TOOLS: [&str; 13] = [
    "git", "sh", "dirname", "mktemp", "rm", "cat", "sort", "cut", "grep", "sed", "tee", "touch",
    "env",
];

fn find_tool(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join(name))
        .find(|candidate| candidate.is_file())
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
    fs::write(path, text).expect("write");
}

/// A temporary repository: the script, `perl/` and `matlab/`, one commit, and a remote branch at that commit.
/// Returns `None` when the package has no script or the machine has no `git`.
fn make_repo(name: &str, fake_perl_exit: i32, with_perl_tools: bool) -> Option<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = fs::read_to_string(root.join("tools/lint.sh")).ok();
    let Some(script) = script else {
        eprintln!("lint_script skipped: tools/lint.sh is not in this package");
        return None;
    };
    let tools: Vec<(&str, PathBuf)> = SYSTEM_TOOLS
        .iter()
        .filter_map(|tool| find_tool(tool).map(|found| (*tool, found)))
        .collect();
    if tools.len() != SYSTEM_TOOLS.len() {
        eprintln!("lint_script skipped: a system tool (git or sh) is not installed");
        return None;
    }
    let base = std::env::temp_dir().join(format!(
        "ricemath-lint-script-{}-{name}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&base);
    let bin = base.join("bin");
    fs::create_dir_all(&bin).expect("bin");
    for (tool, found) in &tools {
        symlink(found, bin.join(tool)).expect("link");
    }
    let linters: [(&str, i32); 3] = [
        ("perlcritic", fake_perl_exit),
        ("podchecker", 0),
        ("mh_lint", 0),
    ];
    for (tool, code) in linters {
        if tool != "mh_lint" && !with_perl_tools {
            continue;
        }
        write(&bin.join(tool), &format!("#!/bin/sh\nexit {code}\n"));
        fs::set_permissions(
            bin.join(tool),
            std::os::unix::fs::PermissionsExt::from_mode(0o755),
        )
        .expect("mode");
    }
    let repo = base.join("repo");
    write(&repo.join("tools/lint.sh"), &script);
    write(&repo.join("perl/lib/A.pm"), "package A;\n1;\n");
    write(&repo.join("matlab/a.m"), "x = 1;\n");
    for args in [
        vec!["init", "-q"],
        vec!["add", "-A"],
        vec![
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.invalid",
            "commit",
            "-q",
            "-m",
            "start",
        ],
        vec!["update-ref", "refs/remotes/origin/main", "HEAD"],
    ] {
        let out = run(&repo, &["git"], &args, &bin);
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    Some(repo)
}

fn run(repo: &Path, program: &[&str], args: &[&str], bin: &Path) -> Output {
    Command::new(bin.join(program[0]))
        .args(args)
        .current_dir(repo)
        .env_clear()
        .env("PATH", bin)
        .env("HOME", repo.join("no-home"))
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .output()
        .expect("run")
}

fn lint(repo: &Path, args: &[&str]) -> (i32, String) {
    let bin = repo.parent().expect("base").join("bin");
    let mut all = vec!["tools/lint.sh"];
    all.extend_from_slice(args);
    let out = run(repo, &["sh"], &all, &bin);
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.code().unwrap_or(-1), text)
}

#[test]
fn given_clean_branch_when_lint_runs_then_no_language_is_named() {
    let Some(repo) = make_repo("clean", 0, true) else {
        return;
    };
    let (code, text) = lint(&repo, &[]);
    assert_eq!(code, 0, "{text}");
    assert!(!text.contains("lint:"), "{text}");
}

#[test]
fn given_new_file_in_one_language_when_lint_runs_then_only_that_language_is_linted() {
    let Some(repo) = make_repo("one", 0, true) else {
        return;
    };
    write(&repo.join("matlab/b.m"), "y = 2;\n");
    let (code, text) = lint(&repo, &[]);
    assert_eq!(code, 0, "{text}");
    assert!(text.contains("lint: matlab is done"), "{text}");
    assert!(!text.contains("perl"), "{text}");
}

#[test]
fn given_finding_when_lint_runs_then_it_exits_1_and_names_the_language() {
    let Some(repo) = make_repo("finding", 1, true) else {
        return;
    };
    write(&repo.join("perl/lib/B.pm"), "package B;\n1;\n");
    let (code, text) = lint(&repo, &[]);
    assert_eq!(code, 1, "{text}");
    assert!(text.contains("lint: perl has findings"), "{text}");
    assert!(!text.contains("matlab"), "{text}");
}

#[test]
fn given_missing_tool_when_lint_needs_it_then_it_fails() {
    let Some(repo) = make_repo("missing", 0, false) else {
        return;
    };
    let (code, text) = lint(&repo, &["perl"]);
    assert_eq!(code, 1, "{text}");
    assert!(text.contains("lint: perl has findings"), "{text}");
}
