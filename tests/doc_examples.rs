//! Runnable README examples and checks of the documentation contract.

#[test]
fn readme_has_ordered_sections_and_complete_function_index() -> Result<(), String> {
    // Given the crate root exports, when reading the README, then each function has an index row.
    let readme = include_str!("../README.md");
    let mut rest = readme;
    for heading in [
        "## Install",
        "## Example",
        "## What you can calculate",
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

#[test]
fn solve_kepler_and_barker_equations_block_1() -> Result<(), ricemath_orbit::Error> {
    // Given a mean anomaly, when Kepler's equation is solved, then E gives M back.
    use ricemath_orbit::{Error, eccentric_from_mean, mean_from_eccentric, true_from_mean};
    let (m, e) = (1.0_f64, 0.5);
    let big_e = eccentric_from_mean(m, e)?;
    let nu = true_from_mean(m, e)?;
    let nu_parabola = true_from_mean(1.0_f64, 1.0)?;
    let nu_hyperbola = true_from_mean(1.0_f64, 2.0)?;
    println!("E = {big_e} rad, nu = {nu} rad");
    println!("parabola nu = {nu_parabola} rad, hyperbola nu = {nu_hyperbola} rad");
    assert!((mean_from_eccentric(big_e, e)? - m).abs() < 1e-12);
    Ok::<(), Error>(())
}

#[test]
fn compute_stumpff_functions_block_1() -> Result<(), ricemath_orbit::Error> {
    // Given psi = pi^2, when c2 and c3 are computed, then they match the closed forms.
    use ricemath_orbit::{Error, stumpff_c2, stumpff_c3};
    let pi = core::f64::consts::PI;
    let at_zero = (stumpff_c2(0.0_f64)?, stumpff_c3(0.0_f64)?);
    let c2 = stumpff_c2(pi * pi)?;
    let c3 = stumpff_c3(pi * pi)?;
    println!("c2(0) = {}, c3(0) = {}", at_zero.0, at_zero.1);
    println!("c2(pi^2) = {c2}, c3(pi^2) = {c3}");
    assert!((c2 - 2.0 / (pi * pi)).abs() < 1e-15);
    assert!((c3 - 1.0 / (pi * pi)).abs() < 1e-15);
    Ok::<(), Error>(())
}

#[test]
fn propagate_orbit_with_universal_variables_block_1() -> Result<(), ricemath_orbit::Error> {
    // Given a circular orbit, when propagated a quarter period, then position and speed turn.
    use ricemath_orbit::{Error, State, propagate};
    let start = State {
        r: [1.0_f64, 0.0, 0.0],
        v: [0.0, 1.0, 0.0],
    };
    let end = propagate(start, core::f64::consts::FRAC_PI_2, 1.0)?;
    println!("r = {:?} L, v = {:?} L/t", end.r, end.v);
    assert!((end.r[1] - 1.0).abs() < 1e-12);
    assert!((end.v[0] + 1.0).abs() < 1e-12);
    Ok::<(), Error>(())
}

#[test]
fn convert_orbital_elements_block_1() -> Result<(), ricemath_orbit::Error> {
    // Given a state, when converted to both element sets and back, then it returns.
    use ricemath_orbit::{Error, State, classical_to_equinoctial, classical_to_state};
    use ricemath_orbit::{equinoctial_to_state, state_to_classical};
    let state = State {
        r: [1.0_f64, 0.0, 0.0],
        v: [0.0, 1.1, 0.1],
    };
    let elements = state_to_classical(state, 1.0)?;
    let equinoctial = classical_to_equinoctial(elements)?;
    println!("{elements:?}\n{equinoctial:?}");
    let from_classical = classical_to_state(elements, 1.0)?;
    let from_equinoctial = equinoctial_to_state(equinoctial, 1.0)?;
    assert!((from_classical.v[1] - state.v[1]).abs() < 1e-12);
    assert!((from_equinoctial.v[2] - state.v[2]).abs() < 1e-12);
    Ok::<(), Error>(())
}

#[test]
fn guide_rust_blocks_match_runnable_tests() {
    // Given guide Rust blocks, when matched with tests, then every body is run verbatim.
    let tests = include_str!("doc_examples.rs");
    for page in [
        include_str!("../docs/guide/solve-kepler-and-barker-equations.md"),
        include_str!("../docs/guide/compute-stumpff-functions.md"),
        include_str!("../docs/guide/propagate-orbit-with-universal-variables.md"),
        include_str!("../docs/guide/convert-orbital-elements.md"),
        include_str!("../docs/guide/compute-j2-rates-and-sun-synchronous-inclination.md"),
        include_str!("../docs/guide/compute-orbit-transfer-maneuvers.md"),
        include_str!("../docs/guide/solve-lambert-transfer.md"),
    ] {
        let mut blocks = 0;
        for section in page.split("```rust\n").skip(1) {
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
                "guide example differs from its test: {body}"
            );
            blocks += 1;
        }
        assert!(blocks > 0);
        assert!(page.lines().count() <= 70, "guide page is too long");
    }
}

#[test]
fn guide_links_resolve_and_index_covers_readme_tasks() -> Result<(), Box<dyn core::error::Error>> {
    // Given README tasks, when following documentation links, then each guide and index entry exists.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).canonicalize()?;
    let guide = root.join("docs/guide");
    let index = std::fs::read_to_string(guide.join("index.md"))?;
    assert!(index.contains("## Which function do I need?"));
    for question in [
        "mean anomaly",
        "state vector",
        "time of flight",
        "delta-v",
        "sun-synchronous",
    ] {
        assert!(
            index.contains(question),
            "missing question or synonym: {question}"
        );
    }
    let readme = std::fs::read_to_string(root.join("README.md"))?;
    let (_, tasks) = readme
        .split_once("## What you can calculate")
        .ok_or("missing task group")?;
    let (tasks, _) = tasks
        .split_once("## Find a function")
        .ok_or("missing function section")?;
    for link in tasks.split("](docs/guide/").skip(1) {
        let (target, _) = link.split_once(')').ok_or("unterminated task link")?;
        assert!(guide.join(target).is_file(), "missing guide: {target}");
        if target == "index.md" {
            continue;
        }
        assert!(
            index.contains(&format!("]({target})")),
            "guide absent from index: {target}"
        );
    }
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(&guide)? {
        let path = entry?.path();
        if path.extension().is_some_and(|extension| extension == "md") {
            pages.push(path);
        }
    }
    for page in pages {
        let text = std::fs::read_to_string(&page)?;
        for link in text.split("](").skip(1) {
            let (target, _) = link.split_once(')').ok_or("unterminated link")?;
            let target = target.split('#').next().unwrap_or_default();
            let resolved = page
                .parent()
                .ok_or("missing parent")?
                .join(target)
                .canonicalize()?;
            assert!(
                resolved.starts_with(&root),
                "link leaves repository: {target}"
            );
        }
    }
    Ok(())
}

#[test]
fn solve_lambert_transfer_block_1() -> Result<(), ricemath_orbit::Error> {
    // Given the guide inputs, when the public API runs, then the stated orbit property holds.
    use ricemath_orbit::{Direction, Error, State, lambert, propagate};
    let r1 = [1.0_f64, 0.0, 0.0];
    let r2 = [0.0, 1.0, 0.0];
    let tof = core::f64::consts::FRAC_PI_2;
    let transfer = lambert(r1, r2, tof, 1.0, Direction::Prograde)?;
    println!("v1 = {:?} L/t, v2 = {:?} L/t", transfer.v1, transfer.v2);
    let arrival = propagate(
        State {
            r: r1,
            v: transfer.v1,
        },
        tof,
        1.0,
    )?;
    assert!((transfer.v1[1] - 1.0).abs() <= 128.0 * f64::EPSILON);
    assert!((arrival.r[1] - r2[1]).abs() <= 128.0 * f64::EPSILON);
    Ok::<(), Error>(())
}

#[test]
fn compute_orbit_transfer_maneuvers_block_1() -> Result<(), ricemath_orbit::Error> {
    // Given the guide inputs, when the public API runs, then the stated orbit property holds.
    use ricemath_orbit::{Error, bielliptic, combined_plane_change, hohmann, plane_change};
    let direct = hohmann(1.0_f64, 2.0, 1.0)?;
    let via_apoapsis = bielliptic(1.0_f64, 4.0, 2.0, 1.0)?;
    let direct_budget = direct.dv1.abs() + direct.dv2.abs();
    let via_budget = via_apoapsis.dv1.abs() + via_apoapsis.dv2.abs() + via_apoapsis.dv3.abs();
    let simple = plane_change(1.0_f64, 0.1)?;
    let combined = combined_plane_change(1.0_f64, 0.5, 0.1)?;
    println!("Hohmann: {direct_budget} L/t, {} t", direct.tof);
    println!("bi-elliptic: {via_budget} L/t, {} t", via_apoapsis.tof);
    println!("plane change: {simple} L/t; combined: {combined} L/t");
    assert!(direct.dv1 > 0.0 && direct.dv2 > 0.0);
    assert!(via_apoapsis.dv3 < 0.0);
    assert!(combined <= simple + 0.5);
    Ok::<(), Error>(())
}

#[test]
fn compute_j2_rates_and_sun_synchronous_inclination_block_1() -> Result<(), ricemath_orbit::Error> {
    // Given the guide inputs, when the public API runs, then the stated orbit property holds.
    use ricemath_orbit::{Error, j2_rates, sun_synchronous_inclination};
    let target = 0.0001_f64;
    let inclination = sun_synchronous_inclination(1.0, 0.0, target, 1.0, 0.001, 1.0)?;
    let rates = j2_rates(1.0, 0.0, inclination, 1.0, 0.001, 1.0)?;
    println!("inclination = {inclination} rad");
    println!(
        "node = {}, periapsis = {} rad/t",
        rates.raan_dot, rates.argp_dot
    );
    println!("mean anomaly = {} rad/t", rates.mean_anomaly_dot);
    assert!(inclination > core::f64::consts::FRAC_PI_2);
    assert!((rates.raan_dot - target).abs() <= 32.0 * f64::EPSILON * target);
    Ok::<(), Error>(())
}
