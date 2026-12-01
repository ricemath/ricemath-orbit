//! Runnable README examples and checks of the documentation contract.

#[test]
fn readme_has_ordered_sections_and_complete_function_index() -> Result<(), String> {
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
        let (_, tail) = rest
            .split_once(heading)
            .ok_or_else(|| format!("missing or out-of-order heading: {heading}"))?;
        rest = tail;
    }
    let root = include_str!("../src/lib.rs");
    let (_, exports) = root
        .split_once("// Root-level re-exports of the orbital functions.")
        .unwrap_or_default();
    assert_ne!(exports, "");
    for export in exports.split("pub use ").skip(1) {
        let (declaration, _) = export.split_once(';').unwrap_or_default();
        let (_, names) = declaration.split_once("::").unwrap_or_default();
        for name in names
            .trim()
            .trim_matches(['{', '}'])
            .split(',')
            .map(str::trim)
        {
            if !name.is_empty() {
                assert!(
                    readme.contains(&format!("| `{name}` |")),
                    "missing function: {name}"
                );
            }
        }
    }
    Ok(())
}

#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_orbit::Error> {
    // Given a circular orbit, when propagated a quarter period, then it reaches the next quadrant.
    use ricemath_orbit::{Error, State, propagate};
    // A circular orbit with radius 1 and mu = 1 has period 2 pi.
    let initial = State {
        r: [1.0_f64, 0.0, 0.0],
        v: [0.0, 1.0, 0.0],
    };
    let next = propagate(initial, core::f64::consts::FRAC_PI_2, 1.0)?;
    assert!(next.r[0].abs() <= 128.0 * f64::EPSILON);
    assert!((next.r[1] - 1.0).abs() <= 128.0 * f64::EPSILON);
    Ok::<(), Error>(())
}

#[test]
fn readme_rust_blocks_match_runnable_tests() {
    // Given README Rust blocks, when matched with tests, then every body is run verbatim.
    let readme = include_str!("../README.md");
    let tests = include_str!("doc_examples.rs");
    let mut blocks = 0;
    for section in readme.split("```rust\n").skip(1) {
        let (body, _) = section.split_once("```").unwrap_or_default();
        let mut indented = String::new();
        for line in body.lines() {
            indented.push_str("    ");
            indented.push_str(line);
            indented.push('\n');
        }
        assert_ne!(body, "");
        assert!(
            tests.contains(&indented),
            "README example differs from its test"
        );
        blocks += 1;
    }
    assert!(blocks > 0);
}
