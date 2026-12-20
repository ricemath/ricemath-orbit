//! Checks that README.md, the crates.io page, is written for users of the crate.

const README: &str = include_str!("../README.md");

fn position(heading: &str) -> Option<usize> {
    README.lines().position(|line| line == heading)
}

#[test]
fn readme_starts_with_crate_name_languages_and_description() {
    // Given the README, when its first lines are read, then the name, the Languages line and a description come first.
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-orbit"));
    assert_eq!(lines.next(), Some(""));
    let languages = lines.next().unwrap_or_default();
    assert!(
        languages.starts_with("**Languages:** [Rust]("),
        "{languages}"
    );
    assert_eq!(lines.next(), Some(""));
    let intro = lines.next().unwrap_or_default();
    assert!(
        intro.contains("helps you calculate"),
        "first paragraph: {intro}"
    );
    assert!(position("## Install").unwrap_or(0) > 4);
}

#[test]
fn readme_sections_are_in_user_order() -> Result<(), String> {
    // Given the README, when headings are found, then they are in the order of the page contract.
    let mut last = 0;
    for heading in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ] {
        let at = position(heading).ok_or_else(|| format!("missing {heading}"))?;
        assert!(at > last, "out of order: {heading}");
        last = at;
    }
    assert!(position("## Other languages").is_none());
    let install = README.split("## Install").nth(1).unwrap_or_default();
    let (install, _) = install.split_once("## Quick start").unwrap_or_default();
    assert!(install.contains("cargo add ricemath-orbit"));
    Ok(())
}

#[test]
fn each_function_has_a_full_section() -> Result<(), String> {
    // Given the function guide, when the README is read, then each function has all seven fields.
    let guide = include_str!("../docs/pages/functions.md");
    let mut count = 0;
    for heading in guide.lines().filter(|line| line.starts_with("### ")) {
        let name = heading.trim_start_matches("### ");
        let (_, tail) = README
            .split_once(&format!("### `{name}`\n"))
            .ok_or_else(|| format!("missing section: {name}"))?;
        let section = tail.split("\n### ").next().unwrap_or_default();
        let section = section.split("\n## ").next().unwrap_or_default();
        for field in [
            "**In plain words:**",
            "**Call:**",
            "**Inputs:**",
            "**Result:**",
            "**Errors:**",
            "**Example:**",
            "**Method:**",
        ] {
            assert!(section.contains(field), "{name}: missing {field}");
        }
        assert!(section.contains("```text\n"), "{name}: no printed result");
        count += 1;
    }
    assert!(count >= 80);
    Ok(())
}

#[test]
fn readme_has_release_notes_footer_and_no_progress_table() {
    // Given the README, when it is searched, then it has dated release notes, the footer and no progress text.
    assert!(README.contains("**0.1.2 (2026-12-14)**"));
    assert!(README.contains("**0.1.1 (2026-12-08)**"));
    assert!(README.contains("**0.1.0 (2026-12-08)**"));
    assert!(README.contains("justanyone.com"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice"));
    assert!(README.contains("MIT licence"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
    assert!(!README.contains("not yet published"));
    assert!(!README.contains("| Progress"));
}

#[test]
fn readme_has_no_repository_work_text() {
    // Given the README, when it is searched, then no text about the work on the repository is found.
    for banned in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "fixture",
        "PLAN.md",
        "lint standard",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(banned), "README contains {banned:?}");
    }
}
