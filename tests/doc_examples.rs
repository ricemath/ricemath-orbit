//! Runnable README examples and checks of the documentation contract.

const BASE: &str = "https://github.com/ricemath/ricemath-orbit/blob/main/";

#[test]
fn readme_has_ordered_sections_and_complete_function_index() -> Result<(), String> {
    // Given the crate root exports, when reading the README, then each function has an index row.
    let readme = include_str!("../README.md");
    let mut rest = readme;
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
                    readme.contains(&format!("| [`{name}`](#{name}) |")),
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
        // A signature block or an import-only block is not a program: it has no test.
        if body.lines().all(|line| {
            line.starts_with("pub fn ") || line.starts_with("fn ") || line.starts_with("use ")
        }) {
            continue;
        }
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
            if let Some(path) = target.strip_prefix(BASE) {
                // An absolute link of the README must name a file or folder of the repository.
                assert!(root.join(path).exists(), "missing target: {target}");
                continue;
            }
            if target.is_empty() || target.starts_with("https://") {
                continue;
            }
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

// --- generated README example tests: each body is a copy of a README block; the printed result is read from the README ---

fn readme_output_after(heading: &str) -> Result<String, String> {
    let readme = include_str!("../README.md");
    let (_, tail) = readme
        .split_once(heading)
        .ok_or_else(|| format!("missing heading {heading}"))?;
    let (_, tail) = tail
        .split_once("```text\n")
        .ok_or("missing printed result block")?;
    let (block, _) = tail.split_once("```").ok_or("unterminated block")?;
    Ok(block.to_owned())
}

#[test]
fn readme_example_true_from_eccentric() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::anomaly::true_from_eccentric;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = true_from_eccentric(1.0_f64, 0.5)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `true_from_eccentric`\n")?,
        "readme_example_true_from_eccentric"
    );
    Ok(())
}

#[test]
fn readme_example_eccentric_from_true() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::anomaly::eccentric_from_true;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = eccentric_from_true(1.0_f64, 0.5)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `eccentric_from_true`\n")?,
        "readme_example_eccentric_from_true"
    );
    Ok(())
}

#[test]
fn readme_example_mean_from_eccentric() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::anomaly::mean_from_eccentric;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = mean_from_eccentric(1.0_f64, 0.5)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `mean_from_eccentric`\n")?,
        "readme_example_mean_from_eccentric"
    );
    Ok(())
}

#[test]
fn readme_example_true_from_hyperbolic() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::anomaly::true_from_hyperbolic;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = true_from_hyperbolic(1.0_f64, 1.5)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `true_from_hyperbolic`\n")?,
        "readme_example_true_from_hyperbolic"
    );
    Ok(())
}

#[test]
fn readme_example_hyperbolic_from_true() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::anomaly::hyperbolic_from_true;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = hyperbolic_from_true(1.0_f64, 1.5)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `hyperbolic_from_true`\n")?,
        "readme_example_hyperbolic_from_true"
    );
    Ok(())
}

#[test]
fn readme_example_mean_from_hyperbolic() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::anomaly::mean_from_hyperbolic;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = mean_from_hyperbolic(1.0_f64, 1.5)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `mean_from_hyperbolic`\n")?,
        "readme_example_mean_from_hyperbolic"
    );
    Ok(())
}

#[test]
fn readme_example_eccentric_from_mean() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::kepler::eccentric_from_mean;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = eccentric_from_mean(1.0_f64, 0.5)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `eccentric_from_mean`\n")?,
        "readme_example_eccentric_from_mean"
    );
    Ok(())
}

#[test]
fn readme_example_hyperbolic_from_mean() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::kepler::hyperbolic_from_mean;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = hyperbolic_from_mean(1.0_f64, 1.5)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `hyperbolic_from_mean`\n")?,
        "readme_example_hyperbolic_from_mean"
    );
    Ok(())
}

#[test]
fn readme_example_true_from_parabolic_mean() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::kepler::true_from_parabolic_mean;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = true_from_parabolic_mean(1.0_f64)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `true_from_parabolic_mean`\n")?,
        "readme_example_true_from_parabolic_mean"
    );
    Ok(())
}

#[test]
fn readme_example_parabolic_mean_from_true() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::kepler::parabolic_mean_from_true;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = parabolic_mean_from_true(1.0_f64)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `parabolic_mean_from_true`\n")?,
        "readme_example_parabolic_mean_from_true"
    );
    Ok(())
}

#[test]
fn readme_example_true_from_mean() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::kepler::true_from_mean;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = true_from_mean(1.0_f64, 0.5)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `true_from_mean`\n")?,
        "readme_example_true_from_mean"
    );
    Ok(())
}

#[test]
fn readme_example_time_of_flight() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::kepler::time_of_flight;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let mu = 398_600.441_8_f64;
    let result = time_of_flight(7200.0_f64, 0.1, 0.0, 1.0, mu)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `time_of_flight`\n")?,
        "readme_example_time_of_flight"
    );
    Ok(())
}

#[test]
fn readme_example_true_at_time() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::kepler::true_at_time;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let mu = 398_600.441_8_f64;
    let result = true_at_time(7200.0_f64, 0.1, 0.0, 600.0, mu)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `true_at_time`\n")?,
        "readme_example_true_at_time"
    );
    Ok(())
}

#[test]
fn readme_example_universal_anomaly() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::propagate::universal_anomaly;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let mu = 398_600.441_8_f64;
    let r0 = 7000.0_f64;
    let alpha = 2.0 / r0 - 7.5 * 7.5 / mu;
    let result = universal_anomaly(r0, 0.0, alpha, 600.0, mu)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `universal_anomaly`\n")?,
        "readme_example_universal_anomaly"
    );
    Ok(())
}

#[test]
fn readme_example_propagate() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::State;
    use ricemath_orbit::propagate::propagate;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let state = State {
        r: [7000.0_f64, 0.0, 0.0],
        v: [0.0, 7.5, 0.0],
    };
    let mu = 398_600.441_8_f64;
    let result = propagate(state, 600.0, mu)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `propagate`\n")?,
        "readme_example_propagate"
    );
    Ok(())
}

#[test]
fn readme_example_propagate_j2_secular() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Classical;
    use ricemath_orbit::propagate::propagate_j2_secular;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let elements = Classical {
        p: 7200.0_f64,
        e: 0.1,
        i: 0.9,
        raan: 1.0,
        argp: 0.5,
        nu: 0.3,
    };
    let mu = 398_600.441_8_f64;
    let j2 = 1.08263e-3_f64;
    let r_eq = 6378.137_f64;
    let result = propagate_j2_secular(elements, 3600.0, mu, j2, r_eq)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `propagate_j2_secular`\n")?,
        "readme_example_propagate_j2_secular"
    );
    Ok(())
}

#[test]
fn readme_example_classical_to_state() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Classical;
    use ricemath_orbit::classical::classical_to_state;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let elements = Classical {
        p: 7200.0_f64,
        e: 0.1,
        i: 0.9,
        raan: 1.0,
        argp: 0.5,
        nu: 0.3,
    };
    let mu = 398_600.441_8_f64;
    let result = classical_to_state(elements, mu)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `classical_to_state`\n")?,
        "readme_example_classical_to_state"
    );
    Ok(())
}

#[test]
fn readme_example_state_to_classical() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::State;
    use ricemath_orbit::classical::state_to_classical;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let state = State {
        r: [7000.0_f64, 0.0, 0.0],
        v: [0.0, 7.5, 0.0],
    };
    let mu = 398_600.441_8_f64;
    let result = state_to_classical(state, mu)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `state_to_classical`\n")?,
        "readme_example_state_to_classical"
    );
    Ok(())
}

#[test]
fn readme_example_equinoctial_to_state() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Equinoctial;
    use ricemath_orbit::equinoctial::equinoctial_to_state;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let elements = Equinoctial {
        p: 7200.0_f64,
        f: 0.05,
        g: 0.02,
        h: 0.1,
        k: 0.05,
        l: 1.0,
    };
    let mu = 398_600.441_8_f64;
    let result = equinoctial_to_state(elements, mu)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `equinoctial_to_state`\n")?,
        "readme_example_equinoctial_to_state"
    );
    Ok(())
}

#[test]
fn readme_example_state_to_equinoctial() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::State;
    use ricemath_orbit::equinoctial::state_to_equinoctial;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let state = State {
        r: [7000.0_f64, 0.0, 0.0],
        v: [0.0, 7.5, 0.0],
    };
    let mu = 398_600.441_8_f64;
    let result = state_to_equinoctial(state, mu)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `state_to_equinoctial`\n")?,
        "readme_example_state_to_equinoctial"
    );
    Ok(())
}

#[test]
fn readme_example_classical_to_equinoctial() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Classical;
    use ricemath_orbit::equinoctial::classical_to_equinoctial;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let elements = Classical {
        p: 7200.0_f64,
        e: 0.1,
        i: 0.9,
        raan: 1.0,
        argp: 0.5,
        nu: 0.3,
    };
    let result = classical_to_equinoctial(elements)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `classical_to_equinoctial`\n")?,
        "readme_example_classical_to_equinoctial"
    );
    Ok(())
}

#[test]
fn readme_example_equinoctial_to_classical() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Equinoctial;
    use ricemath_orbit::equinoctial::equinoctial_to_classical;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let elements = Equinoctial {
        p: 7200.0_f64,
        f: 0.05,
        g: 0.02,
        h: 0.1,
        k: 0.05,
        l: 1.0,
    };
    let result = equinoctial_to_classical(elements)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `equinoctial_to_classical`\n")?,
        "readme_example_equinoctial_to_classical"
    );
    Ok(())
}

#[test]
fn readme_example_classical_to_delaunay() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Classical;
    use ricemath_orbit::classical::classical_to_delaunay;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let elements = Classical {
        p: 7200.0_f64,
        e: 0.1,
        i: 0.9,
        raan: 1.0,
        argp: 0.5,
        nu: 0.3,
    };
    let mu = 398_600.441_8_f64;
    let result = classical_to_delaunay(elements, mu)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `classical_to_delaunay`\n")?,
        "readme_example_classical_to_delaunay"
    );
    Ok(())
}

#[test]
fn readme_example_delaunay_to_classical() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Classical;
    use ricemath_orbit::classical::{classical_to_delaunay, delaunay_to_classical};
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let elements = Classical {
        p: 7200.0_f64,
        e: 0.1,
        i: 0.9,
        raan: 1.0,
        argp: 0.5,
        nu: 0.3,
    };
    let mu = 398_600.441_8_f64;
    let delaunay = classical_to_delaunay(elements, mu)?;
    let result = delaunay_to_classical(delaunay, mu)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `delaunay_to_classical`\n")?,
        "readme_example_delaunay_to_classical"
    );
    Ok(())
}

#[test]
fn readme_example_flight_path_angle() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::classical::flight_path_angle;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = flight_path_angle(0.1_f64, 0.3)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `flight_path_angle`\n")?,
        "readme_example_flight_path_angle"
    );
    Ok(())
}

#[test]
fn readme_example_radius_at_true() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::classical::radius_at_true;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = radius_at_true(7200.0_f64, 0.1, 0.3)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `radius_at_true`\n")?,
        "readme_example_radius_at_true"
    );
    Ok(())
}

#[test]
fn readme_example_speed_at_true() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::classical::speed_at_true;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let mu = 398_600.441_8_f64;
    let result = speed_at_true(7200.0_f64, 0.1, 0.3, mu)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `speed_at_true`\n")?,
        "readme_example_speed_at_true"
    );
    Ok(())
}

#[test]
fn readme_example_true_at_radius() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::classical::true_at_radius;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = true_at_radius(7200.0_f64, 0.1, 7000.0)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `true_at_radius`\n")?,
        "readme_example_true_at_radius"
    );
    Ok(())
}

#[test]
fn readme_example_mean_longitude_from_true() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::equinoctial::mean_longitude_from_true;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = mean_longitude_from_true(0.05_f64, 0.02, 1.0)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `mean_longitude_from_true`\n")?,
        "readme_example_mean_longitude_from_true"
    );
    Ok(())
}

#[test]
fn readme_example_eccentric_longitude_from_mean() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::equinoctial::eccentric_longitude_from_mean;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = eccentric_longitude_from_mean(0.05_f64, 0.02, 1.0)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `eccentric_longitude_from_mean`\n")?,
        "readme_example_eccentric_longitude_from_mean"
    );
    Ok(())
}

#[test]
fn readme_example_true_longitude_from_mean() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::equinoctial::true_longitude_from_mean;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = true_longitude_from_mean(0.05_f64, 0.02, 1.0)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `true_longitude_from_mean`\n")?,
        "readme_example_true_longitude_from_mean"
    );
    Ok(())
}

#[test]
fn readme_example_lambert() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Direction;
    use ricemath_orbit::lambert::lambert;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let r1 = [7000.0_f64, 0.0, 0.0];
    let r2 = [0.0, 8000.0, 0.0];
    let mu = 398_600.441_8_f64;
    let result = lambert(r1, r2, 2000.0, mu, Direction::Prograde)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `lambert`\n")?,
        "readme_example_lambert"
    );
    Ok(())
}

#[test]
fn readme_example_lambert_multi() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Direction;
    use ricemath_orbit::lambert::lambert_multi;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let r1 = [7000.0_f64, 0.0, 0.0];
    let r2 = [0.0, 8000.0, 0.0];
    let mu = 398_600.441_8_f64;
    let result = lambert_multi(r1, r2, 10_000.0, mu, Direction::Prograde, 1, true)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `lambert_multi`\n")?,
        "readme_example_lambert_multi"
    );
    Ok(())
}

#[test]
fn readme_example_lambert_min_energy() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Direction;
    use ricemath_orbit::lambert::lambert_min_energy;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let r1 = [7000.0_f64, 0.0, 0.0];
    let r2 = [0.0, 8000.0, 0.0];
    let mu = 398_600.441_8_f64;
    let result = lambert_min_energy(r1, r2, mu, Direction::Prograde)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `lambert_min_energy`\n")?,
        "readme_example_lambert_min_energy"
    );
    Ok(())
}

#[test]
fn readme_example_lambert_parabolic_time() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Direction;
    use ricemath_orbit::lambert::lambert_parabolic_time;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let r1 = [7000.0_f64, 0.0, 0.0];
    let r2 = [0.0, 8000.0, 0.0];
    let mu = 398_600.441_8_f64;
    let result = lambert_parabolic_time(r1, r2, mu, Direction::Prograde)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `lambert_parabolic_time`\n")?,
        "readme_example_lambert_parabolic_time"
    );
    Ok(())
}

#[test]
fn readme_example_hohmann() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::maneuver::hohmann;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let mu = 398_600.441_8_f64;
    let result = hohmann(6678.0_f64, 42_164.0, mu)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `hohmann`\n")?,
        "readme_example_hohmann"
    );
    Ok(())
}

#[test]
fn readme_example_bielliptic() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::maneuver::bielliptic;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let mu = 398_600.441_8_f64;
    let result = bielliptic(6678.0_f64, 100_000.0, 42_164.0, mu)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `bielliptic`\n")?,
        "readme_example_bielliptic"
    );
    Ok(())
}

#[test]
fn readme_example_plane_change() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::maneuver::plane_change;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = plane_change(7.5_f64, 0.1)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `plane_change`\n")?,
        "readme_example_plane_change"
    );
    Ok(())
}

#[test]
fn readme_example_combined_plane_change() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::maneuver::combined_plane_change;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = combined_plane_change(1.5_f64, 3.0, 0.5)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `combined_plane_change`\n")?,
        "readme_example_combined_plane_change"
    );
    Ok(())
}

#[test]
fn readme_example_departure_delta_v() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::maneuver::departure_delta_v;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let mu = 398_600.441_8_f64;
    let result = departure_delta_v(6678.0_f64, 3.0, mu)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `departure_delta_v`\n")?,
        "readme_example_departure_delta_v"
    );
    Ok(())
}

#[test]
fn readme_example_phasing() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::maneuver::phasing;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let mu = 398_600.441_8_f64;
    let result = phasing(42_164.0_f64, 0.1, 1, mu)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `phasing`\n")?,
        "readme_example_phasing"
    );
    Ok(())
}

#[test]
fn readme_example_rendezvous_phase_angle() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::maneuver::rendezvous_phase_angle;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let mu = 398_600.441_8_f64;
    let result = rendezvous_phase_angle(6678.0_f64, 42_164.0, mu)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `rendezvous_phase_angle`\n")?,
        "readme_example_rendezvous_phase_angle"
    );
    Ok(())
}

#[test]
fn readme_example_j2_rates() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::j2::j2_rates;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let mu = 398_600.441_8_f64;
    let j2 = 1.08263e-3_f64;
    let r_eq = 6378.137_f64;
    let result = j2_rates(7000.0_f64, 0.01, 1.7, mu, j2, r_eq)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `j2_rates`\n")?,
        "readme_example_j2_rates"
    );
    Ok(())
}

#[test]
fn readme_example_sun_synchronous_inclination() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::j2::sun_synchronous_inclination;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let mu = 398_600.441_8_f64;
    let j2 = 1.08263e-3_f64;
    let r_eq = 6378.137_f64;
    let result = sun_synchronous_inclination(7000.0_f64, 0.01, 1.991e-7, mu, j2, r_eq)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `sun_synchronous_inclination`\n")?,
        "readme_example_sun_synchronous_inclination"
    );
    Ok(())
}

#[test]
fn readme_example_nodal_period() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::j2::nodal_period;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let mu = 398_600.441_8_f64;
    let j2 = 1.08263e-3_f64;
    let r_eq = 6378.137_f64;
    let result = nodal_period(7000.0_f64, 0.01, 1.7, mu, j2, r_eq)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `nodal_period`\n")?,
        "readme_example_nodal_period"
    );
    Ok(())
}

#[test]
fn readme_example_apsidal_period() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::j2::apsidal_period;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let mu = 398_600.441_8_f64;
    let j2 = 1.08263e-3_f64;
    let r_eq = 6378.137_f64;
    let result = apsidal_period(7000.0_f64, 0.01, 1.7, mu, j2, r_eq)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `apsidal_period`\n")?,
        "readme_example_apsidal_period"
    );
    Ok(())
}

#[test]
fn readme_example_sun_synchronous_semi_major_axis() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::j2::sun_synchronous_semi_major_axis;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let mu = 398_600.441_8_f64;
    let j2 = 1.08263e-3_f64;
    let r_eq = 6378.137_f64;
    let result = sun_synchronous_semi_major_axis(0.01_f64, 1.7, 1.991e-7, mu, j2, r_eq)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `sun_synchronous_semi_major_axis`\n")?,
        "readme_example_sun_synchronous_semi_major_axis"
    );
    Ok(())
}

#[test]
fn readme_example_stumpff_c2() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::stumpff::stumpff_c2;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = stumpff_c2(0.5_f64)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `stumpff_c2`\n")?,
        "readme_example_stumpff_c2"
    );
    Ok(())
}

#[test]
fn readme_example_stumpff_c3() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::stumpff::stumpff_c3;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = stumpff_c3(0.5_f64)?;
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `stumpff_c3`\n")?,
        "readme_example_stumpff_c3"
    );
    Ok(())
}

#[test]
fn readme_example_add() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::vector::add;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = add([1.0_f64, 2.0, 3.0], [4.0, 5.0, 6.0]);
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `add`\n")?,
        "readme_example_add"
    );
    Ok(())
}

#[test]
fn readme_example_sub() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::vector::sub;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = sub([4.0_f64, 5.0, 6.0], [1.0, 2.0, 3.0]);
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `sub`\n")?,
        "readme_example_sub"
    );
    Ok(())
}

#[test]
fn readme_example_scale() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::vector::scale;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = scale(2.0_f64, [1.0, 2.0, 3.0]);
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `scale`\n")?,
        "readme_example_scale"
    );
    Ok(())
}

#[test]
fn readme_example_dot() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::vector::dot;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = dot([1.0_f64, 2.0, 3.0], [4.0, 5.0, 6.0]);
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `dot`\n")?,
        "readme_example_dot"
    );
    Ok(())
}

#[test]
fn readme_example_cross() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::vector::cross;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = cross([1.0_f64, 0.0, 0.0], [0.0, 1.0, 0.0]);
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `cross`\n")?,
        "readme_example_cross"
    );
    Ok(())
}

#[test]
fn readme_example_norm() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::vector::norm;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = norm([3.0_f64, 4.0, 12.0]);
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `norm`\n")?,
        "readme_example_norm"
    );
    Ok(())
}

#[test]
fn readme_example_to_f64() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = Float::to_f64(2.5_f32);
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `to_f64`\n")?,
        "readme_example_to_f64"
    );
    Ok(())
}

#[test]
fn readme_example_abs() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = Float::abs(-2.5_f64);
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `abs`\n")?,
        "readme_example_abs"
    );
    Ok(())
}

#[test]
fn readme_example_min() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = Float::min(1.0_f64, 2.0);
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `min`\n")?,
        "readme_example_min"
    );
    Ok(())
}

#[test]
fn readme_example_max() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = Float::max(1.0_f64, 2.0);
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `max`\n")?,
        "readme_example_max"
    );
    Ok(())
}

#[test]
fn readme_example_copysign() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = Float::copysign(3.0_f64, -1.0);
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `copysign`\n")?,
        "readme_example_copysign"
    );
    Ok(())
}

#[test]
fn readme_example_round() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = Float::round(2.5_f64);
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `round`\n")?,
        "readme_example_round"
    );
    Ok(())
}

#[test]
fn readme_example_sqrt() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = Float::sqrt(2.0_f64);
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `sqrt`\n")?,
        "readme_example_sqrt"
    );
    Ok(())
}

#[test]
fn readme_example_cbrt() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = Float::cbrt(27.0_f64);
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `cbrt`\n")?,
        "readme_example_cbrt"
    );
    Ok(())
}

#[test]
fn readme_example_hypot() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = Float::hypot(3.0_f64, 4.0);
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `hypot`\n")?,
        "readme_example_hypot"
    );
    Ok(())
}

#[test]
fn readme_example_exp() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = Float::exp(1.0_f64);
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `exp`\n")?,
        "readme_example_exp"
    );
    Ok(())
}

#[test]
fn readme_example_exp_m1() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = Float::exp_m1(1.0e-5_f64);
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `exp_m1`\n")?,
        "readme_example_exp_m1"
    );
    Ok(())
}

#[test]
fn readme_example_ln() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = Float::ln(10.0_f64);
    println!("{result:?}");
    assert_eq!(out, readme_output_after("### `ln`\n")?, "readme_example_ln");
    Ok(())
}

#[test]
fn readme_example_ln_1p() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = Float::ln_1p(1.0e-5_f64);
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `ln_1p`\n")?,
        "readme_example_ln_1p"
    );
    Ok(())
}

#[test]
fn readme_example_sin() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = Float::sin(1.0_f64);
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `sin`\n")?,
        "readme_example_sin"
    );
    Ok(())
}

#[test]
fn readme_example_cos() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = Float::cos(1.0_f64);
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `cos`\n")?,
        "readme_example_cos"
    );
    Ok(())
}

#[test]
fn readme_example_tan() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = Float::tan(1.0_f64);
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `tan`\n")?,
        "readme_example_tan"
    );
    Ok(())
}

#[test]
fn readme_example_asin() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = Float::asin(0.5_f64);
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `asin`\n")?,
        "readme_example_asin"
    );
    Ok(())
}

#[test]
fn readme_example_acos() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = Float::acos(0.5_f64);
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `acos`\n")?,
        "readme_example_acos"
    );
    Ok(())
}

#[test]
fn readme_example_atan() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = Float::atan(1.0_f64);
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `atan`\n")?,
        "readme_example_atan"
    );
    Ok(())
}

#[test]
fn readme_example_atan2() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = Float::atan2(1.0_f64, -1.0);
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `atan2`\n")?,
        "readme_example_atan2"
    );
    Ok(())
}

#[test]
fn readme_example_sinh() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = Float::sinh(1.0_f64);
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `sinh`\n")?,
        "readme_example_sinh"
    );
    Ok(())
}

#[test]
fn readme_example_cosh() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = Float::cosh(1.0_f64);
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `cosh`\n")?,
        "readme_example_cosh"
    );
    Ok(())
}

#[test]
fn readme_example_tanh() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = Float::tanh(1.0_f64);
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `tanh`\n")?,
        "readme_example_tanh"
    );
    Ok(())
}

#[test]
fn readme_example_asinh() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = Float::asinh(1.0_f64);
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `asinh`\n")?,
        "readme_example_asinh"
    );
    Ok(())
}

#[test]
fn readme_example_atanh() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = Float::atanh(0.5_f64);
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `atanh`\n")?,
        "readme_example_atanh"
    );
    Ok(())
}

#[test]
fn readme_example_is_nan() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = Float::is_nan(f64::NAN);
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `is_nan`\n")?,
        "readme_example_is_nan"
    );
    Ok(())
}

#[test]
fn readme_example_is_finite() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    let result = Float::is_finite(1.0_f64);
    println!("{result:?}");
    assert_eq!(
        out,
        readme_output_after("### `is_finite`\n")?,
        "readme_example_is_finite"
    );
    Ok(())
}

#[test]
fn readme_example_quick_start_error() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::{Error, kepler::eccentric_from_mean};
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            out.push_str(&format!($($t)*));
            out.push('\n');
        }};
    }
    // An eccentricity of 1.5 is not valid for an ellipse.
    let result = eccentric_from_mean(1.0_f64, 1.5);
    assert!(matches!(result, Err(Error::InvalidInput { name: "e", .. })));
    if let Err(error) = result {
        println!("{error}");
    }
    assert_eq!(
        out,
        readme_output_after("## Quick start\n")?,
        "readme_example_quick_start_error"
    );
    Ok(())
}
