//! Checks that README.md, the crates.io page, is written for users of the crate.

const README: &str = include_str!("../README.md");

fn position(heading: &str) -> Option<usize> {
    README.lines().position(|line| line == heading)
}

#[test]
fn readme_starts_with_name_languages_and_description() {
    // Given the README, when its start is read, then the name, the Languages line and a plain
    // description come before Install.
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-orbit"));
    assert_eq!(lines.next(), Some(""));
    let languages = lines.next().unwrap_or_default();
    assert!(
        languages.starts_with("**Languages:** [Rust]"),
        "{languages}"
    );
    let (start, _) = README.split_once("\n## Install\n").unwrap_or_default();
    assert!(start.contains("helps you calculate how a satellite moves"));
    assert!(start.contains("calculates two-body orbits in Rust"));
}

#[test]
fn readme_sections_are_in_user_order() -> Result<(), String> {
    // Given the README, when headings are found, then they follow the page order.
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
        assert!(at > last, "{heading} is out of order");
        last = at;
    }
    let install_text = README.split("## Install").nth(1).unwrap_or_default();
    let (install_text, _) = install_text
        .split_once("## Quick start")
        .unwrap_or_default();
    assert!(install_text.contains("cargo add ricemath-orbit"));
    assert!(install_text.contains("use ricemath_orbit::"));
    assert!(position("## Other languages").is_none());
    Ok(())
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
        "publish = false",
        "path/to/",
        "ready for the",
        "not yet published",
        "PLAN.md",
    ] {
        assert!(!README.contains(banned), "README contains {banned:?}");
    }
}

#[test]
fn readme_has_release_notes_with_dates_and_footer() {
    // Given the README, when it is searched, then it has dated release notes and the footer.
    let (_, notes) = README
        .split_once("\n## Release notes\n")
        .unwrap_or_default();
    let (notes, _) = notes.split_once("\n## Help\n").unwrap_or_default();
    let newest = notes
        .find("### Rust 0.1.1 \u{2014} 2026-12-08")
        .unwrap_or(usize::MAX);
    let oldest = notes
        .find("### Rust 0.1.0 \u{2014} 2026-12-08")
        .unwrap_or(usize::MAX);
    assert!(
        newest < oldest,
        "release notes are missing or not newest first"
    );
    assert!(notes.contains("/CHANGELOG.md)"));
    assert!(README.contains("[justanyone.com](https://justanyone.com)"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice."));
    assert!(README.contains("[MIT licence]") && README.contains("[Apache Licence 2.0]"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
}

#[test]
fn readme_links_are_absolute_or_inside_the_page() {
    // Given the README, when its links are read, then each is an https link or a `#` link.
    for link in README.split("](").skip(1) {
        let target = link.split(')').next().unwrap_or_default();
        assert!(
            target.starts_with("https://") || target.starts_with('#'),
            "relative link: {target}"
        );
    }
}

#[test]
fn readme_function_sections_have_every_field() {
    // Given the README, when each function section is read, then it has all the fields.
    let (_, functions) = README.split_once("\n## Functions\n").unwrap_or_default();
    let (functions, _) = functions.split_once("\n## Errors\n").unwrap_or_default();
    let mut count = 0;
    for section in functions.split("\n### `").skip(1) {
        let name = section.split('`').next().unwrap_or_default();
        for field in [
            "**In plain words:**",
            "**Call:**",
            "**Inputs:**",
            "**Result:**",
            "**Errors:**",
            "**Example:**",
            "**Method:**",
        ] {
            assert!(section.contains(field), "{name} has no {field}");
        }
        count += 1;
    }
    assert!(count >= 80, "only {count} function sections");
}
