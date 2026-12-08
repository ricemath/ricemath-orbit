//! Checks that README.md, the crates.io page, is written for users of the crate.

const README: &str = include_str!("../README.md");

fn position(heading: &str) -> Option<usize> {
    README.lines().position(|line| line == heading)
}

#[test]
fn readme_starts_with_crate_name_and_description() {
    // Given the README, when its first lines are read, then the name and a description come first.
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-orbit"));
    assert_eq!(lines.next(), Some(""));
    let intro = lines.next().unwrap_or_default();
    assert!(intro.contains("calculates"), "first paragraph: {intro}");
}

#[test]
fn readme_sections_are_in_user_order() -> Result<(), String> {
    // Given the README, when headings are found, then Install, Example and Citations are in order.
    let install = position("## Install").ok_or("missing ## Install")?;
    let example = position("## Example").ok_or("missing ## Example")?;
    let citations = position("## Citations and licence").ok_or("missing citations")?;
    assert!(install < example && example < citations);
    if let Some(languages) = position("## Other languages") {
        assert!(example < languages && languages < citations);
    }
    let install_text = README.split("## Install").nth(1).unwrap_or_default();
    let (install_text, _) = install_text.split_once("## Example").unwrap_or_default();
    assert!(install_text.contains("cargo add ricemath-orbit"));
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
    ] {
        assert!(!README.contains(banned), "README contains {banned:?}");
    }
}

#[test]
fn readme_links_each_language_with_a_status() -> Result<(), String> {
    // Given the README, when Other languages is read, then each language has a header, status and link.
    let (_, languages) = README
        .split_once("## Other languages")
        .ok_or("missing ## Other languages")?;
    let (languages, _) = languages
        .split_once("\n## ")
        .ok_or("missing section after languages")?;
    let mut rest = languages;
    for (header, document) in [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ] {
        let (_, tail) = rest
            .split_once(&format!("{header}\n"))
            .ok_or_else(|| format!("missing or out-of-order header: {header}"))?;
        let section = tail.split("\n### ").next().unwrap_or_default();
        assert!(
            section.contains("Status: complete, not yet published.")
                || section.contains("Status: partial."),
            "no status under {header}"
        );
        assert!(
            section.contains(&format!("See [{document}]({document}).")),
            "no link under {header}"
        );
        rest = tail;
    }
    Ok(())
}
