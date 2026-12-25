//! Given Rust source, when the documentation lint runs, then missing sections fail.

#![cfg(unix)]

use std::io::Write;
use std::process::{Command, Output, Stdio};

mod tool_present;

fn check(source: &str) -> Output {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/tools/lint/check_fn_docs.py");
    let mut child = Command::new("python3")
        .args([
            "-I",
            "-c",
            "import runpy, sys; check = runpy.run_path(sys.argv[1])['check_source']; faults = check('sample.rs', sys.stdin.read()); print('\\n'.join(faults)); sys.exit(bool(faults))",
            script,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start documentation lint");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

const DOCS: &str = "/// # Usage\n/// Use this function.\n/// # Examples\n/// Example.\n/// # See also\n/// Related function.\n";

#[test]
fn given_missing_sections_when_checked_then_each_is_reported() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    for section in ["Usage", "Examples", "See also", "Errors"] {
        let docs = format!("{DOCS}/// # Errors\n/// Invalid input.\n");
        let source = format!(
            "{}pub fn example() -> Result<(), Error> {{ Ok(()) }}\n",
            docs.replace(&format!("/// # {section}\n"), "")
        );
        let output = check(&source);
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert_eq!(output.status.code(), Some(1), "{stdout}");
        assert!(stdout.contains("sample.rs:"), "{stdout}");
        assert!(stdout.contains(section), "{stdout}");
    }
}

#[test]
fn given_documented_functions_when_checked_then_attributes_and_multiline_results_work() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let valid = check(&format!("{DOCS}#[must_use]\npub fn plain() -> u32 {{ 1 }}"));
    assert!(valid.status.success(), "{valid:?}");
    let callback = check(&format!(
        "{DOCS}pub fn callback<F: Fn() -> Result<(), Error>>(f: F, g: fn() -> Result<(), Error>) {{}}"
    ));
    assert!(callback.status.success(), "{callback:?}");
    let missing = check(&format!(
        "{DOCS}#[must_use]\npub\nfn example<T>(\n value: T,\n) -> core::result::Result<T, Error>\nwhere T: Copy\n{{ Ok(value) }}"
    ));
    assert_eq!(missing.status.code(), Some(1));
    assert!(
        String::from_utf8(missing.stdout)
            .unwrap()
            .contains("Errors")
    );
}

#[test]
fn given_non_items_and_fenced_headings_when_checked_then_they_do_not_satisfy_docs() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let ignored = check(
        "pub(crate) fn internal() {}\nfn private() {}\n// pub fn comment() {}\n/* pub fn block() {} */\nconst TEXT: &str = r###\"pub fn raw() {}\"###;\n",
    );
    assert!(ignored.status.success(), "{ignored:?}");
    let fenced = check(
        "/// ```text\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\npub fn undocumented() {}",
    );
    assert_eq!(fenced.status.code(), Some(1));
    let bare = check("pub fn bare() {}\n");
    assert!(
        String::from_utf8(bare.stdout)
            .unwrap()
            .contains("sample.rs:1")
    );
}

#[test]
fn given_the_crate_when_linted_from_another_directory_then_it_passes() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let output = Command::new("python3")
        .args([
            "-I",
            concat!(env!("CARGO_MANIFEST_DIR"), "/tools/lint/check_fn_docs.py"),
        ])
        .current_dir(std::env::temp_dir())
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
}
