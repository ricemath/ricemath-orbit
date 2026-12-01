//! Runnable README examples and checks of the documentation contract.

#[test]
fn readme_has_ordered_sections_and_complete_function_index() {
    // Given the crate root exports, when reading the README, then each function has an index row.
    let readme = include_str!("../README.md");
    let mut rest = readme;
    for heading in [
        "## What you can compute",
        "## Install and propagate an orbit",
        "## Find a function and its units",
        "## Handle errors and choose a float type",
        "## Check accuracy and validation",
        "## Citations and licence",
    ] {
        let (_, tail) = rest.split_once(heading).unwrap_or_else(|| {
            assert!(false, "missing or out-of-order heading: {heading}");
            ("", "")
        });
        rest = tail;
    }
    let root = include_str!("../src/lib.rs");
    let (_, exports) = root.split_once("// Root-level re-exports of the orbital functions.").unwrap_or_default();
    assert!(!exports.is_empty());
    for export in exports.split("pub use ").skip(1) {
        let (declaration, _) = export.split_once(';').unwrap_or_default();
        let (_, names) = declaration.split_once("::").unwrap_or_default();
        for name in names.trim_matches(['{', '}']).split(',').map(str::trim) {
            if !name.is_empty() {
                assert!(readme.contains(&format!("| `{name}` |")), "missing function: {name}");
            }
        }
    }
}
