//! Release workflow checks, read as text at run time.

#![cfg(unix)]
//! Given each workflow, when it is read, then each program it calls is installed in the same job.
//! Given an undefined `$LIB_` name, when the test runs, then it fails and names it.
//! Given the tag-check step of cpan.yml, when run with bash, then v0.2.0 and perl-v0.2.0 pass and v0.2.1 fails.
//! Given no `.github/workflows/` folder (the crate package), when the test runs, then it passes with a message.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn workflows() -> Option<PathBuf> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if dir.is_dir() {
        Some(dir)
    } else {
        eprintln!("release workflow checks skipped: .github/workflows is not in this package");
        None
    }
}

/// Split a workflow into jobs: (job name, text). Jobs start at a two-space key under `jobs:`.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line == "jobs:" {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        if line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':') {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn files() -> Vec<(String, String)> {
    let Some(dir) = workflows() else {
        return Vec::new();
    };
    let mut v = Vec::new();
    for e in fs::read_dir(dir).expect("read workflows") {
        let p = e.expect("entry").path();
        if p.extension().is_some_and(|x| x == "yml") {
            let name = p.file_name().unwrap().to_string_lossy().into_owned();
            v.push((name, fs::read_to_string(&p).expect("read workflow")));
        }
    }
    v
}

fn lib_names(text: &str) -> Vec<String> {
    let b = text.as_bytes();
    let mut v = Vec::new();
    let mut i = 0;
    while i + 4 <= b.len() {
        let boundary = i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_');
        if boundary && &b[i..i + 4] == b"LIB_" {
            let mut j = i;
            while j < b.len()
                && (b[j].is_ascii_uppercase() || b[j].is_ascii_digit() || b[j] == b'_')
            {
                j += 1;
            }
            v.push(text[i..j].to_string());
            i = j;
        } else {
            i += 1;
        }
    }
    v
}

fn undefined_lib_names(text: &str) -> Vec<String> {
    let mut bad = Vec::new();
    for n in lib_names(text) {
        let defined = text
            .lines()
            .any(|l| l.trim_start().starts_with(&format!("{n}:")));
        if !defined && !bad.contains(&n) {
            bad.push(n);
        }
    }
    bad
}

fn install_problems(name: &str, job: &str, text: &str) -> Vec<String> {
    let mut p = Vec::new();
    let has = |s: &str| job.contains(s);
    let first = |s: &str| job.find(s);
    if let Some(c) = first("cpanm ") {
        let inst = first("install -y cpanminus");
        if inst.is_none_or(|i| i > c) {
            p.push(format!("{name}: cpanm used before it is installed"));
        }
        if !has("PERL5LIB=$HOME/perl5/lib/perl5\" >> \"$GITHUB_ENV\"") {
            p.push(format!("{name}: PERL5LIB is not put in GITHUB_ENV"));
        }
    }
    if let Some(c) = first("-m pytest") {
        let inst = job
            .lines()
            .any(|l| l.contains("pip install") && l.contains("pytest"));
        let before = job.find("pip install").is_some_and(|i| i < c);
        if !inst || !before {
            p.push(format!("{name}: pytest used and not installed"));
        }
    }
    let uses_java = job.lines().any(|l| {
        let l = l.trim_start();
        !l.starts_with('#')
            && (l.contains("mvn ")
                || l.contains("javac")
                || l.contains("java ")
                || l.contains("runner-java"))
    });
    if uses_java && !has("actions/setup-java@") {
        p.push(format!("{name}: Java used without a setup-java step"));
    }
    if uses_java && (text.contains("JAVA_HOME_25") || text.contains("runner-java")) {
        p.push(format!("{name}: Java is searched and not set up"));
    }
    p
}

#[test]
fn given_each_workflow_when_read_then_called_programs_are_installed() {
    let mut problems = Vec::new();
    for (file, text) in files() {
        for (job, body) in jobs(&text) {
            problems.extend(install_problems(&format!("{file}/{job}"), &body, &text));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn given_each_workflow_when_read_then_each_lib_name_is_defined() {
    let mut problems = Vec::new();
    for (file, text) in files() {
        for n in undefined_lib_names(&text) {
            problems.push(format!("{file}: {n} is used and not defined"));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn given_a_workflow_with_an_undefined_lib_name_then_the_check_names_it() {
    let text = "env:\n  LIB_A: x\njobs:\n  a:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n";
    assert_eq!(undefined_lib_names(text), vec!["LIB_B".to_string()]);
    let bad = "jobs:\n  a:\n    steps:\n      - run: cpanm --notest X\n";
    let (n, b) = jobs(bad).remove(0);
    let found = install_problems(&n, &b, bad);
    assert_eq!(found.len(), 2, "{found:?}");
}

/// The `run: |` text of the step named `Verify tag version ...` in cpan.yml.
fn tag_step(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let at = lines
        .iter()
        .position(|l| l.contains("name: Verify tag version"))
        .expect("tag step");
    let run = (at..lines.len())
        .find(|&i| lines[i].trim() == "run: |")
        .expect("run block");
    let mut out = String::new();
    for l in &lines[run + 1..] {
        if !l.is_empty() && !l.starts_with("          ") {
            break;
        }
        out.push_str(l.strip_prefix("          ").unwrap_or(""));
        out.push('\n');
    }
    out
}

fn run_tag_step(script: &str, tag: &str) -> bool {
    let base = std::env::temp_dir().join(format!("tagstep-{}-{}", std::process::id(), tag));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(base.join("dist")).unwrap();
    fs::create_dir_all(base.join("bin")).unwrap();
    fs::write(base.join("dist/Math-RiceMath-Orbit-v0.2.0.tar.gz"), "").unwrap();
    // A stand-in python3, so that the MetaCPAN question makes no network call.
    fs::write(base.join("bin/python3"), "#!/bin/sh\nexit 0\n").unwrap();
    let path = format!(
        "{}:{}",
        base.join("bin").display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let perms = {
        use std::os::unix::fs::PermissionsExt;
        fs::Permissions::from_mode(0o755)
    };
    fs::set_permissions(base.join("bin/python3"), perms).unwrap();
    let ok = Command::new("bash")
        .arg("-c")
        .arg(script)
        .current_dir(&base)
        .env("PATH", path)
        .env("GITHUB_REF_NAME", tag)
        .status()
        .map(|s| s.success());
    let _ = fs::remove_dir_all(&base);
    ok.expect("bash runs")
}

#[test]
fn given_the_cpan_tag_step_when_run_then_it_matches_the_tarball_version() {
    let Some(dir) = workflows() else { return };
    if Command::new("bash").arg("-c").arg("true").status().is_err() {
        eprintln!("cpan tag step skipped: bash is not installed");
        return;
    }
    let script = tag_step(&fs::read_to_string(dir.join("cpan.yml")).expect("cpan.yml"));
    assert!(run_tag_step(&script, "v0.2.0"));
    assert!(run_tag_step(&script, "perl-v0.2.0"));
    assert!(!run_tag_step(&script, "v0.2.1"));
}
