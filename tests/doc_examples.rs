//! Runnable README examples and checks of the documentation contract.

thread_local! {
    static OUT: core::cell::RefCell<String> = const { core::cell::RefCell::new(String::new()) };
}

fn take_out() -> String {
    OUT.with(|o| core::mem::take(&mut *o.borrow_mut()))
}

macro_rules! println {
    ($($t:tt)*) => {{
        OUT.with(|o| {
            let mut o = o.borrow_mut();
            o.push_str(&format!($($t)*));
            o.push('\n');
        });
    }};
}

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
                    readme.contains(&format!("- [`{name}`](#{name}):")),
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

/// Remove layout so a broken line equals its one-line form.
fn squash(text: &str) -> String {
    text.split_whitespace()
        .collect::<String>()
        .replace(",)", ")")
        .replace(",}", "}")
        .replace(",]", "]")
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
            line.starts_with("pub fn ")
                || line.starts_with("fn ")
                || line.starts_with("use ")
                || line.starts_with("    ")
                || line.starts_with(')')
                || line == "};"
        }) {
            continue;
        }
        // The README breaks long lines the rustfmt way; compare without layout.
        assert!(
            squash(tests).contains(&squash(&indented)),
            "README example differs from its test"
        );
        blocks += 1;
    }
    assert!(blocks > 0);
}

#[test]
fn number_type_examples_block_1() {
    use ricemath_orbit::kepler::eccentric_from_mean;

    println!("{:?}", eccentric_from_mean(1.0_f64, 0.5)); // Ok(1.4987011335178484)
    println!("{:?}", eccentric_from_mean(1.0_f32, 0.5_f32)); // Ok(1.4987011)
}

#[test]
fn number_type_examples_block_2() {
    use ricemath_orbit::kepler::eccentric_from_mean_ratio;

    println!(
        "{:?}",
        eccentric_from_mean_ratio((1_i64, 2_i64), (1_i64, 2_i64))
    ); // Ok(0.887862211570866)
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
    let result = true_from_eccentric(1.0_f64, 0.5)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `true_from_eccentric`\n")?,
        "readme_example_true_from_eccentric"
    );
    Ok(())
}

#[test]
fn readme_example_eccentric_from_true() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::anomaly::eccentric_from_true;
    let result = eccentric_from_true(1.0_f64, 0.5)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `eccentric_from_true`\n")?,
        "readme_example_eccentric_from_true"
    );
    Ok(())
}

#[test]
fn readme_example_mean_from_eccentric() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::anomaly::mean_from_eccentric;
    let result = mean_from_eccentric(1.0_f64, 0.5)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `mean_from_eccentric`\n")?,
        "readme_example_mean_from_eccentric"
    );
    Ok(())
}

#[test]
fn readme_example_true_from_hyperbolic() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::anomaly::true_from_hyperbolic;
    let result = true_from_hyperbolic(1.0_f64, 1.5)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `true_from_hyperbolic`\n")?,
        "readme_example_true_from_hyperbolic"
    );
    Ok(())
}

#[test]
fn readme_example_hyperbolic_from_true() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::anomaly::hyperbolic_from_true;
    let result = hyperbolic_from_true(1.0_f64, 1.5)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `hyperbolic_from_true`\n")?,
        "readme_example_hyperbolic_from_true"
    );
    Ok(())
}

#[test]
fn readme_example_mean_from_hyperbolic() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::anomaly::mean_from_hyperbolic;
    let result = mean_from_hyperbolic(1.0_f64, 1.5)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `mean_from_hyperbolic`\n")?,
        "readme_example_mean_from_hyperbolic"
    );
    Ok(())
}

#[test]
fn readme_example_eccentric_from_mean() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::kepler::eccentric_from_mean;
    let result = eccentric_from_mean(1.0_f64, 0.5)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `eccentric_from_mean`\n")?,
        "readme_example_eccentric_from_mean"
    );
    Ok(())
}

#[test]
fn readme_example_hyperbolic_from_mean() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::kepler::hyperbolic_from_mean;
    let result = hyperbolic_from_mean(1.0_f64, 1.5)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `hyperbolic_from_mean`\n")?,
        "readme_example_hyperbolic_from_mean"
    );
    Ok(())
}

#[test]
fn readme_example_true_from_parabolic_mean() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::kepler::true_from_parabolic_mean;
    let result = true_from_parabolic_mean(1.0_f64)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `true_from_parabolic_mean`\n")?,
        "readme_example_true_from_parabolic_mean"
    );
    Ok(())
}

#[test]
fn readme_example_parabolic_mean_from_true() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::kepler::parabolic_mean_from_true;
    let result = parabolic_mean_from_true(1.0_f64)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `parabolic_mean_from_true`\n")?,
        "readme_example_parabolic_mean_from_true"
    );
    Ok(())
}

#[test]
fn readme_example_true_from_mean() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::kepler::true_from_mean;
    let result = true_from_mean(1.0_f64, 0.5)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `true_from_mean`\n")?,
        "readme_example_true_from_mean"
    );
    Ok(())
}

#[test]
fn readme_example_time_of_flight() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::kepler::time_of_flight;
    let mu = 398_600.441_8_f64;
    let result = time_of_flight(7200.0_f64, 0.1, 0.0, 1.0, mu)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `time_of_flight`\n")?,
        "readme_example_time_of_flight"
    );
    Ok(())
}

#[test]
fn readme_example_true_at_time() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::kepler::true_at_time;
    let mu = 398_600.441_8_f64;
    let result = true_at_time(7200.0_f64, 0.1, 0.0, 600.0, mu)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `true_at_time`\n")?,
        "readme_example_true_at_time"
    );
    Ok(())
}

#[test]
fn readme_example_universal_anomaly() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::propagate::universal_anomaly;
    let mu = 398_600.441_8_f64;
    let r0 = 7000.0_f64;
    let alpha = 2.0 / r0 - 7.5 * 7.5 / mu;
    let result = universal_anomaly(r0, 0.0, alpha, 600.0, mu)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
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
    let state = State {
        r: [7000.0_f64, 0.0, 0.0],
        v: [0.0, 7.5, 0.0],
    };
    let mu = 398_600.441_8_f64;
    let result = propagate(state, 600.0, mu)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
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
        take_out(),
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
        take_out(),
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
    let state = State {
        r: [7000.0_f64, 0.0, 0.0],
        v: [0.0, 7.5, 0.0],
    };
    let mu = 398_600.441_8_f64;
    let result = state_to_classical(state, mu)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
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
        take_out(),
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
    let state = State {
        r: [7000.0_f64, 0.0, 0.0],
        v: [0.0, 7.5, 0.0],
    };
    let mu = 398_600.441_8_f64;
    let result = state_to_equinoctial(state, mu)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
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
        take_out(),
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
        take_out(),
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
        take_out(),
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
        take_out(),
        readme_output_after("### `delaunay_to_classical`\n")?,
        "readme_example_delaunay_to_classical"
    );
    Ok(())
}

#[test]
fn readme_example_flight_path_angle() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::classical::flight_path_angle;
    let result = flight_path_angle(0.1_f64, 0.3)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `flight_path_angle`\n")?,
        "readme_example_flight_path_angle"
    );
    Ok(())
}

#[test]
fn readme_example_radius_at_true() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::classical::radius_at_true;
    let result = radius_at_true(7200.0_f64, 0.1, 0.3)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `radius_at_true`\n")?,
        "readme_example_radius_at_true"
    );
    Ok(())
}

#[test]
fn readme_example_speed_at_true() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::classical::speed_at_true;
    let mu = 398_600.441_8_f64;
    let result = speed_at_true(7200.0_f64, 0.1, 0.3, mu)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `speed_at_true`\n")?,
        "readme_example_speed_at_true"
    );
    Ok(())
}

#[test]
fn readme_example_true_at_radius() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::classical::true_at_radius;
    let result = true_at_radius(7200.0_f64, 0.1, 7000.0)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `true_at_radius`\n")?,
        "readme_example_true_at_radius"
    );
    Ok(())
}

#[test]
fn readme_example_mean_longitude_from_true() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::equinoctial::mean_longitude_from_true;
    let result = mean_longitude_from_true(0.05_f64, 0.02, 1.0)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `mean_longitude_from_true`\n")?,
        "readme_example_mean_longitude_from_true"
    );
    Ok(())
}

#[test]
fn readme_example_eccentric_longitude_from_mean() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::equinoctial::eccentric_longitude_from_mean;
    let result = eccentric_longitude_from_mean(0.05_f64, 0.02, 1.0)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `eccentric_longitude_from_mean`\n")?,
        "readme_example_eccentric_longitude_from_mean"
    );
    Ok(())
}

#[test]
fn readme_example_true_longitude_from_mean() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::equinoctial::true_longitude_from_mean;
    let result = true_longitude_from_mean(0.05_f64, 0.02, 1.0)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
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
    let r1 = [7000.0_f64, 0.0, 0.0];
    let r2 = [0.0, 8000.0, 0.0];
    let mu = 398_600.441_8_f64;
    let result = lambert(r1, r2, 2000.0, mu, Direction::Prograde)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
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
    let r1 = [7000.0_f64, 0.0, 0.0];
    let r2 = [0.0, 8000.0, 0.0];
    let mu = 398_600.441_8_f64;
    let result = lambert_multi(r1, r2, 10_000.0, mu, Direction::Prograde, 1, true)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `lambert_multi`\n")?,
        "readme_example_lambert_multi"
    );
    Ok(())
}

#[test]
fn readme_example_lambert_izzo() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Direction;
    use ricemath_orbit::lambert_izzo::lambert_izzo;
    let r1 = [7000.0_f64, 0.0, 0.0];
    let r2 = [0.0, 8000.0, 0.0];
    let mu = 398_600.441_8_f64;
    let result = lambert_izzo(r1, r2, 2_000.0, mu, Direction::Prograde)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `lambert_izzo`\n")?,
        "readme_example_lambert_izzo"
    );
    Ok(())
}

#[test]
fn readme_example_lambert_izzo_multi() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Direction;
    use ricemath_orbit::lambert_izzo::lambert_izzo_multi;
    let r1 = [7000.0_f64, 0.0, 0.0];
    let r2 = [0.0, 8000.0, 0.0];
    let mu = 398_600.441_8_f64;
    let result = lambert_izzo_multi(r1, r2, 10_000.0, mu, Direction::Prograde, 1, true)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `lambert_izzo_multi`\n")?,
        "readme_example_lambert_izzo_multi"
    );
    Ok(())
}

#[test]
fn readme_example_lambert_min_energy() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Direction;
    use ricemath_orbit::lambert::lambert_min_energy;
    let r1 = [7000.0_f64, 0.0, 0.0];
    let r2 = [0.0, 8000.0, 0.0];
    let mu = 398_600.441_8_f64;
    let result = lambert_min_energy(r1, r2, mu, Direction::Prograde)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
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
    let r1 = [7000.0_f64, 0.0, 0.0];
    let r2 = [0.0, 8000.0, 0.0];
    let mu = 398_600.441_8_f64;
    let result = lambert_parabolic_time(r1, r2, mu, Direction::Prograde)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `lambert_parabolic_time`\n")?,
        "readme_example_lambert_parabolic_time"
    );
    Ok(())
}

#[test]
fn readme_example_hohmann() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::maneuver::hohmann;
    let mu = 398_600.441_8_f64;
    let result = hohmann(6678.0_f64, 42_164.0, mu)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `hohmann`\n")?,
        "readme_example_hohmann"
    );
    Ok(())
}

#[test]
fn readme_example_bielliptic() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::maneuver::bielliptic;
    let mu = 398_600.441_8_f64;
    let result = bielliptic(6678.0_f64, 100_000.0, 42_164.0, mu)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `bielliptic`\n")?,
        "readme_example_bielliptic"
    );
    Ok(())
}

#[test]
fn readme_example_plane_change() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::maneuver::plane_change;
    let result = plane_change(7.5_f64, 0.1)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `plane_change`\n")?,
        "readme_example_plane_change"
    );
    Ok(())
}

#[test]
fn readme_example_combined_plane_change() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::maneuver::combined_plane_change;
    let result = combined_plane_change(1.5_f64, 3.0, 0.5)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `combined_plane_change`\n")?,
        "readme_example_combined_plane_change"
    );
    Ok(())
}

#[test]
fn readme_example_departure_delta_v() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::maneuver::departure_delta_v;
    let mu = 398_600.441_8_f64;
    let result = departure_delta_v(6678.0_f64, 3.0, mu)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `departure_delta_v`\n")?,
        "readme_example_departure_delta_v"
    );
    Ok(())
}

#[test]
fn readme_example_phasing() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::maneuver::phasing;
    let mu = 398_600.441_8_f64;
    let result = phasing(42_164.0_f64, 0.1, 1, mu)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `phasing`\n")?,
        "readme_example_phasing"
    );
    Ok(())
}

#[test]
fn readme_example_rendezvous_phase_angle() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::maneuver::rendezvous_phase_angle;
    let mu = 398_600.441_8_f64;
    let result = rendezvous_phase_angle(6678.0_f64, 42_164.0, mu)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `rendezvous_phase_angle`\n")?,
        "readme_example_rendezvous_phase_angle"
    );
    Ok(())
}

#[test]
fn readme_example_j2_rates() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::j2::j2_rates;
    let mu = 398_600.441_8_f64;
    let j2 = 1.08263e-3_f64;
    let r_eq = 6378.137_f64;
    let result = j2_rates(7000.0_f64, 0.01, 1.7, mu, j2, r_eq)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `j2_rates`\n")?,
        "readme_example_j2_rates"
    );
    Ok(())
}

#[test]
fn readme_example_sun_synchronous_inclination() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::j2::sun_synchronous_inclination;
    let mu = 398_600.441_8_f64;
    let j2 = 1.08263e-3_f64;
    let r_eq = 6378.137_f64;
    let result = sun_synchronous_inclination(7000.0_f64, 0.01, 1.991e-7, mu, j2, r_eq)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `sun_synchronous_inclination`\n")?,
        "readme_example_sun_synchronous_inclination"
    );
    Ok(())
}

#[test]
fn readme_example_nodal_period() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::j2::nodal_period;
    let mu = 398_600.441_8_f64;
    let j2 = 1.08263e-3_f64;
    let r_eq = 6378.137_f64;
    let result = nodal_period(7000.0_f64, 0.01, 1.7, mu, j2, r_eq)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `nodal_period`\n")?,
        "readme_example_nodal_period"
    );
    Ok(())
}

#[test]
fn readme_example_apsidal_period() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::j2::apsidal_period;
    let mu = 398_600.441_8_f64;
    let j2 = 1.08263e-3_f64;
    let r_eq = 6378.137_f64;
    let result = apsidal_period(7000.0_f64, 0.01, 1.7, mu, j2, r_eq)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `apsidal_period`\n")?,
        "readme_example_apsidal_period"
    );
    Ok(())
}

#[test]
fn readme_example_sun_synchronous_semi_major_axis() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::j2::sun_synchronous_semi_major_axis;
    let mu = 398_600.441_8_f64;
    let j2 = 1.08263e-3_f64;
    let r_eq = 6378.137_f64;
    let result = sun_synchronous_semi_major_axis(0.01_f64, 1.7, 1.991e-7, mu, j2, r_eq)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `sun_synchronous_semi_major_axis`\n")?,
        "readme_example_sun_synchronous_semi_major_axis"
    );
    Ok(())
}

#[test]
fn readme_example_stumpff_c2() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::stumpff::stumpff_c2;
    let result = stumpff_c2(0.5_f64)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `stumpff_c2`\n")?,
        "readme_example_stumpff_c2"
    );
    Ok(())
}

#[test]
fn readme_example_stumpff_c3() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::stumpff::stumpff_c3;
    let result = stumpff_c3(0.5_f64)?;
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `stumpff_c3`\n")?,
        "readme_example_stumpff_c3"
    );
    Ok(())
}

#[test]
fn readme_example_add() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::vector::add;
    let result = add([1.0_f64, 2.0, 3.0], [4.0, 5.0, 6.0]);
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `add`\n")?,
        "readme_example_add"
    );
    Ok(())
}

#[test]
fn readme_example_sub() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::vector::sub;
    let result = sub([4.0_f64, 5.0, 6.0], [1.0, 2.0, 3.0]);
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `sub`\n")?,
        "readme_example_sub"
    );
    Ok(())
}

#[test]
fn readme_example_scale() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::vector::scale;
    let result = scale(2.0_f64, [1.0, 2.0, 3.0]);
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `scale`\n")?,
        "readme_example_scale"
    );
    Ok(())
}

#[test]
fn readme_example_dot() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::vector::dot;
    let result = dot([1.0_f64, 2.0, 3.0], [4.0, 5.0, 6.0]);
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `dot`\n")?,
        "readme_example_dot"
    );
    Ok(())
}

#[test]
fn readme_example_cross() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::vector::cross;
    let result = cross([1.0_f64, 0.0, 0.0], [0.0, 1.0, 0.0]);
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `cross`\n")?,
        "readme_example_cross"
    );
    Ok(())
}

#[test]
fn readme_example_norm() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::vector::norm;
    let result = norm([3.0_f64, 4.0, 12.0]);
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `norm`\n")?,
        "readme_example_norm"
    );
    Ok(())
}

#[test]
fn readme_example_to_f64() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let result = Float::to_f64(2.5_f32);
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `to_f64`\n")?,
        "readme_example_to_f64"
    );
    Ok(())
}

#[test]
fn readme_example_abs() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let result = Float::abs(-2.5_f64);
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `abs`\n")?,
        "readme_example_abs"
    );
    Ok(())
}

#[test]
fn readme_example_min() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let result = Float::min(1.0_f64, 2.0);
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `min`\n")?,
        "readme_example_min"
    );
    Ok(())
}

#[test]
fn readme_example_max() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let result = Float::max(1.0_f64, 2.0);
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `max`\n")?,
        "readme_example_max"
    );
    Ok(())
}

#[test]
fn readme_example_copysign() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let result = Float::copysign(3.0_f64, -1.0);
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `copysign`\n")?,
        "readme_example_copysign"
    );
    Ok(())
}

#[test]
fn readme_example_round() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let result = Float::round(2.5_f64);
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `round`\n")?,
        "readme_example_round"
    );
    Ok(())
}

#[test]
fn readme_example_sqrt() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let result = Float::sqrt(2.0_f64);
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `sqrt`\n")?,
        "readme_example_sqrt"
    );
    Ok(())
}

#[test]
fn readme_example_cbrt() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let result = Float::cbrt(27.0_f64);
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `cbrt`\n")?,
        "readme_example_cbrt"
    );
    Ok(())
}

#[test]
fn readme_example_hypot() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let result = Float::hypot(3.0_f64, 4.0);
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `hypot`\n")?,
        "readme_example_hypot"
    );
    Ok(())
}

#[test]
fn readme_example_exp() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let result = Float::exp(1.0_f64);
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `exp`\n")?,
        "readme_example_exp"
    );
    Ok(())
}

#[test]
fn readme_example_exp_m1() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let result = Float::exp_m1(1.0e-5_f64);
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `exp_m1`\n")?,
        "readme_example_exp_m1"
    );
    Ok(())
}

#[test]
fn readme_example_ln() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let result = Float::ln(10.0_f64);
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `ln`\n")?,
        "readme_example_ln"
    );
    Ok(())
}

#[test]
fn readme_example_ln_1p() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let result = Float::ln_1p(1.0e-5_f64);
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `ln_1p`\n")?,
        "readme_example_ln_1p"
    );
    Ok(())
}

#[test]
fn readme_example_sin() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let result = Float::sin(1.0_f64);
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `sin`\n")?,
        "readme_example_sin"
    );
    Ok(())
}

#[test]
fn readme_example_cos() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let result = Float::cos(1.0_f64);
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `cos`\n")?,
        "readme_example_cos"
    );
    Ok(())
}

#[test]
fn readme_example_tan() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let result = Float::tan(1.0_f64);
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `tan`\n")?,
        "readme_example_tan"
    );
    Ok(())
}

#[test]
fn readme_example_asin() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let result = Float::asin(0.5_f64);
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `asin`\n")?,
        "readme_example_asin"
    );
    Ok(())
}

#[test]
fn readme_example_acos() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let result = Float::acos(0.5_f64);
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `acos`\n")?,
        "readme_example_acos"
    );
    Ok(())
}

#[test]
fn readme_example_atan() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let result = Float::atan(1.0_f64);
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `atan`\n")?,
        "readme_example_atan"
    );
    Ok(())
}

#[test]
fn readme_example_atan2() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let result = Float::atan2(1.0_f64, -1.0);
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `atan2`\n")?,
        "readme_example_atan2"
    );
    Ok(())
}

#[test]
fn readme_example_sinh() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let result = Float::sinh(1.0_f64);
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `sinh`\n")?,
        "readme_example_sinh"
    );
    Ok(())
}

#[test]
fn readme_example_cosh() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let result = Float::cosh(1.0_f64);
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `cosh`\n")?,
        "readme_example_cosh"
    );
    Ok(())
}

#[test]
fn readme_example_tanh() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let result = Float::tanh(1.0_f64);
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `tanh`\n")?,
        "readme_example_tanh"
    );
    Ok(())
}

#[test]
fn readme_example_asinh() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let result = Float::asinh(1.0_f64);
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `asinh`\n")?,
        "readme_example_asinh"
    );
    Ok(())
}

#[test]
fn readme_example_atanh() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let result = Float::atanh(0.5_f64);
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `atanh`\n")?,
        "readme_example_atanh"
    );
    Ok(())
}

#[test]
fn readme_example_is_nan() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let result = Float::is_nan(f64::NAN);
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `is_nan`\n")?,
        "readme_example_is_nan"
    );
    Ok(())
}

#[test]
fn readme_example_is_finite() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::Float;
    let result = Float::is_finite(1.0_f64);
    println!("{result:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `is_finite`\n")?,
        "readme_example_is_finite"
    );
    Ok(())
}

#[test]
fn readme_example_quick_start_error() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::{Error, kepler::eccentric_from_mean};
    // An eccentricity of 1.5 is not valid for an ellipse.
    let result = eccentric_from_mean(1.0_f64, 1.5);
    assert!(matches!(result, Err(Error::InvalidInput { name: "e", .. })));
    if let Err(error) = result {
        println!("{error}");
    }
    assert_eq!(
        take_out(),
        readme_output_after("## Quick start\n")?,
        "readme_example_quick_start_error"
    );
    Ok(())
}

#[test]
fn readme_example_tle_checksum() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    let digit = ricemath_orbit::tle::tle_checksum("1 -5-");
    println!("{digit}");
    assert_eq!(
        take_out(),
        readme_output_after("### `tle_checksum`\n")?,
        "readme_example_tle_checksum"
    );
    Ok(())
}

#[test]
fn readme_example_parse_tle() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::tle::{parse_tle, tle_checksum};
    let b1 = "1 00005U 58002B   00179.78495062  .00000023  00000-0  28098-4 0  473";
    let b2 = "2 00005  34.2682 348.7242 1859667 331.7664  19.3264 10.82419157 4130";
    let l1 = format!("{b1}{}", tle_checksum(b1));
    let l2 = format!("{b2}{}", tle_checksum(b2));
    let tle = parse_tle(&l1, &l2).unwrap();
    println!("{} {}", tle.satnum, tle.epoch_year);
    assert_eq!(
        take_out(),
        readme_output_after("### `parse_tle`\n")?,
        "readme_example_parse_tle"
    );
    Ok(())
}

#[test]
fn readme_example_sgp4_init() -> Result<(), Box<dyn core::error::Error>> {
    // Given a parsed TLE, when SGP4 is used, then the documented example succeeds.
    use ricemath_orbit::{GravityConstants, sgp4_init, tle::parse_tle};
    let tle = parse_tle(
        "1 00005U 58002B   00179.78495062  .00000023  00000-0  28098-4 0  4753",
        "2 00005  34.2682 348.7242 1859667 331.7664  19.3264 10.82419157413667",
    )?;
    let result = sgp4_init(&tle, GravityConstants::default());
    println!("{}", result.is_ok());
    assert_eq!(take_out(), "true\n");
    Ok(())
}

#[test]
fn readme_example_sgp4_propagate() -> Result<(), Box<dyn core::error::Error>> {
    // Given a parsed TLE, when SGP4 is used, then the documented example succeeds.
    use ricemath_orbit::{GravityConstants, sgp4_init, tle::parse_tle};
    let tle = parse_tle(
        "1 00005U 58002B   00179.78495062  .00000023  00000-0  28098-4 0  4753",
        "2 00005  34.2682 348.7242 1859667 331.7664  19.3264 10.82419157413667",
    )?;
    let model = sgp4_init(&tle, GravityConstants::default())?;
    let state = ricemath_orbit::sgp4_propagate(&model, 360.0)?;
    println!(
        "{}",
        state.r.iter().chain(state.v.iter()).all(|x| x.is_finite())
    );
    assert_eq!(take_out(), "true\n");
    Ok(())
}

#[test]
fn readme_uncertainty_blocks() -> Result<(), String> {
    // Given the README section on uncertainty, when both calls run, then the values have equal bits.
    use ricemath_orbit::kepler::{true_from_mean, true_from_mean_u};
    use ricemath_orbit::uncertain::Measured;
    let run = || -> Result<(f64, f64), ricemath_orbit::uncertain::UncertainError> {
        let nu = true_from_mean(1.0_f64, 0.1)?;
        let nu_u = true_from_mean_u(
            Measured::new(1.0_f64, 0.01)?,
            Measured::new(0.1_f64, 0.005)?,
        )?;
        Ok((nu, nu_u.value))
    };
    let (plain, measured) = run().map_err(|e| e.to_string())?;
    assert_eq!(plain.to_bits(), measured.to_bits());
    Ok(())
}

#[test]
fn readme_example_cw_state_transition() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::relative::cw_state_transition;
    let m = cw_state_transition(0.00113_f64, 1700.0)?;
    println!("{:?}", m[0]);
    assert_eq!(
        take_out(),
        readme_output_after("### `cw_state_transition`\n")?,
        "readme_example_cw_state_transition"
    );
    Ok(())
}

#[test]
fn readme_example_cw_propagate() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::relative::cw_propagate;
    let (r, v) = cw_propagate(
        [100.0_f64, -250.0, 40.0],
        [0.2, -0.1, 0.05],
        0.00113,
        1700.0,
    )?;
    println!("{r:?} {v:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `cw_propagate`\n")?,
        "readme_example_cw_propagate"
    );
    Ok(())
}

#[test]
fn readme_example_cw_two_impulse() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::relative::cw_two_impulse;
    let (dv1, dv2) = cw_two_impulse(
        [100.0_f64, -250.0, 40.0],
        [0.2, -0.1, 0.05],
        0.00113,
        1700.0,
    )?;
    println!("{dv1:?} {dv2:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `cw_two_impulse`\n")?,
        "readme_example_cw_two_impulse"
    );
    Ok(())
}

#[test]
fn readme_example_hill_drift_per_orbit() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::relative::hill_drift_per_orbit;
    let drift = hill_drift_per_orbit(10.0_f64)?;
    println!("{drift:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `hill_drift_per_orbit`\n")?,
        "readme_example_hill_drift_per_orbit"
    );
    Ok(())
}

#[test]
fn readme_example_hill_drift_rate() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::relative::hill_drift_rate;
    let rate = hill_drift_rate(0.00113_f64, 10.0)?;
    println!("{rate:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `hill_drift_rate`\n")?,
        "readme_example_hill_drift_rate"
    );
    Ok(())
}

#[test]
fn readme_example_edelbaum_delta_v() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::low_thrust::edelbaum_delta_v;
    let dv = edelbaum_delta_v(7.726_f64, 3.0747, 0.497_418_836_818_383_9)?;
    println!("{dv:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `edelbaum_delta_v`\n")?,
        "readme_example_edelbaum_delta_v"
    );
    Ok(())
}

#[test]
fn readme_example_edelbaum_start_yaw() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::low_thrust::edelbaum_start_yaw;
    let yaw = edelbaum_start_yaw(7.726_f64, 3.0747, 0.497_418_836_818_383_9)?;
    println!("{yaw:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `edelbaum_start_yaw`\n")?,
        "readme_example_edelbaum_start_yaw"
    );
    Ok(())
}

#[test]
fn readme_example_constant_acceleration_time() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::low_thrust::constant_acceleration_time;
    let t = constant_acceleration_time(5.95_f64, 0.000_1)?;
    println!("{t:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `constant_acceleration_time`\n")?,
        "readme_example_constant_acceleration_time"
    );
    Ok(())
}

#[test]
fn readme_example_oberth_excess_speed() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::low_thrust::oberth_excess_speed;
    let mu = 398_600.441_8_f64;
    let v = oberth_excess_speed(0.0_f64, 1.0, 7000.0, mu)?;
    println!("{v:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `oberth_excess_speed`\n")?,
        "readme_example_oberth_excess_speed"
    );
    Ok(())
}

#[test]
fn readme_example_ground_track_shift() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::low_thrust::ground_track_shift;
    let shift = ground_track_shift(5400.0_f64, 7.292_115_9e-5)?;
    println!("{shift:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `ground_track_shift`\n")?,
        "readme_example_ground_track_shift"
    );
    Ok(())
}

#[test]
fn readme_example_repeat_ground_track_semi_major_axis() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::low_thrust::repeat_ground_track_semi_major_axis;
    let mu = 398_600.441_8_f64;
    let a = repeat_ground_track_semi_major_axis(15, 1, 7.292_115_9e-5_f64, mu)?;
    println!("{a:?}");
    assert_eq!(
        take_out(),
        readme_output_after("### `repeat_ground_track_semi_major_axis`\n")?,
        "readme_example_repeat_ground_track_semi_major_axis"
    );
    Ok(())
}

#[test]
fn readme_example_cr3bp_mass_ratio() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::three_body::cr3bp_mass_ratio;
    let m = cr3bp_mass_ratio(81.0_f64, 1.0)?;
    println!("{:?}", m);
    assert_eq!(
        take_out(),
        readme_output_after("### `cr3bp_mass_ratio`\n")?,
        "readme_example_cr3bp_mass_ratio"
    );
    Ok(())
}

#[test]
fn readme_example_cr3bp_acceleration() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::three_body::cr3bp_acceleration;
    let a = cr3bp_acceleration(
        [0.5_f64, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        0.012_150_585_609_624_04_f64,
    )?;
    println!("{:?}", a);
    assert_eq!(
        take_out(),
        readme_output_after("### `cr3bp_acceleration`\n")?,
        "readme_example_cr3bp_acceleration"
    );
    Ok(())
}

#[test]
fn readme_example_jacobi_constant() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::three_body::jacobi_constant;
    let c = jacobi_constant(
        [0.5_f64, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        0.012_150_585_609_624_04_f64,
    )?;
    println!("{:?}", c);
    assert_eq!(
        take_out(),
        readme_output_after("### `jacobi_constant`\n")?,
        "readme_example_jacobi_constant"
    );
    Ok(())
}

#[test]
fn readme_example_lagrange_points() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::three_body::lagrange_points;
    let p = lagrange_points(0.012_150_585_609_624_04_f64)?;
    println!("{:?}", p.l1);
    assert_eq!(
        take_out(),
        readme_output_after("### `lagrange_points`\n")?,
        "readme_example_lagrange_points"
    );
    Ok(())
}

#[test]
fn readme_example_cr3bp_angular_rate() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::three_body::cr3bp_angular_rate;
    let n = cr3bp_angular_rate(4.035e14_f64, 3.844e8)?;
    println!("{:?}", n);
    assert_eq!(
        take_out(),
        readme_output_after("### `cr3bp_angular_rate`\n")?,
        "readme_example_cr3bp_angular_rate"
    );
    Ok(())
}

#[test]
fn readme_example_cr3bp_to_si() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::State;
    use ricemath_orbit::three_body::cr3bp_to_si;
    let s = cr3bp_to_si(
        State {
            r: [1.0_f64, 0.0, 0.0],
            v: [0.0, 1.0, 0.0],
        },
        3.844e8,
        2.6653e-6,
    )?;
    println!("{:?}", s.v);
    assert_eq!(
        take_out(),
        readme_output_after("### `cr3bp_to_si`\n")?,
        "readme_example_cr3bp_to_si"
    );
    Ok(())
}

#[test]
fn readme_example_cr3bp_from_si() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::State;
    use ricemath_orbit::three_body::cr3bp_from_si;
    let s = cr3bp_from_si(
        State {
            r: [3.844e8_f64, 0.0, 0.0],
            v: [0.0, 1000.0, 0.0],
        },
        3.844e8,
        2.6653e-6,
    )?;
    println!("{:?}", s.v);
    assert_eq!(
        take_out(),
        readme_output_after("### `cr3bp_from_si`\n")?,
        "readme_example_cr3bp_from_si"
    );
    Ok(())
}

#[test]
fn readme_example_cr3bp_time_to_si() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::three_body::cr3bp_time_to_si;
    let t = cr3bp_time_to_si(2.0_f64, 2.6653e-6)?;
    println!("{:?}", t);
    assert_eq!(
        take_out(),
        readme_output_after("### `cr3bp_time_to_si`\n")?,
        "readme_example_cr3bp_time_to_si"
    );
    Ok(())
}

#[test]
fn readme_example_cr3bp_time_from_si() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::three_body::cr3bp_time_from_si;
    let t = cr3bp_time_from_si(750_000.0_f64, 2.6653e-6)?;
    println!("{:?}", t);
    assert_eq!(
        take_out(),
        readme_output_after("### `cr3bp_time_from_si`\n")?,
        "readme_example_cr3bp_time_from_si"
    );
    Ok(())
}

#[test]
fn readme_example_state_transition_matrix() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::State;
    use ricemath_orbit::covariance::state_transition_matrix;
    let m = state_transition_matrix(
        State {
            r: [1.0_f64, 0.0, 0.0],
            v: [0.0, 1.0, 0.0],
        },
        1.0,
        1.0,
    )?;
    println!("{:?}", m[0]);
    assert_eq!(
        take_out(),
        readme_output_after("### `state_transition_matrix`\n")?,
        "readme_example_state_transition_matrix"
    );
    Ok(())
}

#[test]
fn readme_example_propagate_covariance() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::State;
    use ricemath_orbit::covariance::propagate_covariance;
    let p = [
        [1e-6_f64, 0.0, 0.0, 0.0, 0.0, 0.0],
        [0.0, 1e-6, 0.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 1e-6, 0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0, 1e-12, 0.0, 0.0],
        [0.0, 0.0, 0.0, 0.0, 1e-12, 0.0],
        [0.0, 0.0, 0.0, 0.0, 0.0, 1e-12],
    ];
    let c = propagate_covariance(
        State {
            r: [1.0_f64, 0.0, 0.0],
            v: [0.0, 1.0, 0.0],
        },
        p,
        1.0,
        1.0,
    )?;
    println!("{:?}", c[0]);
    assert_eq!(
        take_out(),
        readme_output_after("### `propagate_covariance`\n")?,
        "readme_example_propagate_covariance"
    );
    Ok(())
}

#[test]
fn readme_example_propagate_covariance_with_noise() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README example, when it runs, then its printed result is the block after it.
    use ricemath_orbit::State;
    use ricemath_orbit::covariance::propagate_covariance_with_noise;
    let p = [
        [1e-6_f64, 0.0, 0.0, 0.0, 0.0, 0.0],
        [0.0, 1e-6, 0.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 1e-6, 0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0, 1e-12, 0.0, 0.0],
        [0.0, 0.0, 0.0, 0.0, 1e-12, 0.0],
        [0.0, 0.0, 0.0, 0.0, 0.0, 1e-12],
    ];
    let c = propagate_covariance_with_noise(
        State {
            r: [1.0_f64, 0.0, 0.0],
            v: [0.0, 1.0, 0.0],
        },
        p,
        p,
        1.0,
        1.0,
    )?;
    println!("{:?}", c[0]);
    assert_eq!(
        take_out(),
        readme_output_after("### `propagate_covariance_with_noise`\n")?,
        "readme_example_propagate_covariance_with_noise"
    );
    Ok(())
}

fn worked_output_after(heading: &str) -> Result<String, String> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let page_path = root.join("docs/pages/examples.md");
    if !page_path.parent().is_some_and(std::path::Path::is_dir) {
        eprintln!("docs/pages is absent in this unpacked crate; skipping page example check");
        return Ok(String::new());
    }
    let page = std::fs::read_to_string(page_path).map_err(|error| error.to_string())?;
    let (_, tail) = page
        .split_once(heading)
        .ok_or_else(|| format!("missing heading {heading}"))?;
    let (_, tail) = tail
        .split_once("Printed result:\n\n```text\n")
        .ok_or_else(|| format!("missing printed result after {heading}"))?;
    let (block, _) = tail
        .split_once("\n```")
        .ok_or("unterminated printed result")?;
    Ok(format!("{block}\n"))
}

#[test]
fn worked_examples_printed_results_match_page() -> Result<(), Box<dyn core::error::Error>> {
    // Given the worked examples, when their Rust calculations run, then each printed result matches.
    use ricemath_orbit::{State, kepler::eccentric_from_mean, maneuver::hohmann, propagate};
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/pages").is_dir() {
        eprintln!("docs/pages is absent in this unpacked crate; skipping page example check");
        return Ok(());
    }

    let eccentric_anomaly = eccentric_from_mean(1.0_f64, 0.5)?;
    println!("E = {eccentric_anomaly:.6} rad");
    assert_eq!(
        take_out(),
        worked_output_after("## Find position from elapsed time\n")?
    );

    let start = State {
        r: [1.0_f64, 0.0, 0.0],
        v: [0.0, 1.0, 0.0],
    };
    let end = propagate(start, core::f64::consts::FRAC_PI_2, 1.0)?;
    println!(
        "r = [{:.6}, {:.6}, {:.6}] km, v = [{:.6}, {:.6}, {:.6}] km/s",
        end.r[0], end.r[1], end.r[2], end.v[0], end.v[1], end.v[2]
    );
    assert_eq!(
        take_out(),
        worked_output_after("## Move a circular orbit forward\n")?
    );

    let transfer = hohmann(6678.0_f64, 42164.0, 398_600.441_8)?;
    println!(
        "dv1 = {:.6} km/s, dv2 = {:.6} km/s, tof = {:.6} s",
        transfer.dv1, transfer.dv2, transfer.tof
    );
    assert_eq!(
        take_out(),
        worked_output_after("## Raise an Earth orbit\n")?
    );

    let page = std::fs::read_to_string(root.join("docs/pages/examples.md"))?;
    let library = root.join("target/release/libricemath_orbit_capi.so");
    let mut python_examples = 0;
    for section in page.split("```python\n").skip(1) {
        let (code, tail) = section
            .split_once("```")
            .ok_or("unterminated Python example")?;
        let (_, tail) = tail
            .split_once("Printed result:\n\n```text\n")
            .ok_or("missing Python example result")?;
        let (expected, _) = tail
            .split_once("\n```")
            .ok_or("unterminated Python example result")?;
        let output = std::process::Command::new("python3")
            .arg("-c")
            .arg(code)
            .current_dir(root)
            .env("PYTHONPATH", root.join("python"))
            .env("RICEMATH_ORBIT_LIB", &library)
            .output()?;
        assert!(
            output.status.success(),
            "Python example failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let stdout = String::from_utf8(output.stdout)?;
        assert_eq!(stdout, format!("{expected}\n"));
        python_examples += 1;
    }
    assert_eq!(python_examples, 3, "expected all Python examples to run");
    Ok(())
}

#[test]
fn readme_example_eccentric_from_mean_batch() -> Result<(), Box<dyn core::error::Error>> {
    // Given table columns, when the documented batch runs, then its printed status matches.
    let mut out = [0.0; 2];
    println!(
        "{:?}",
        ricemath_orbit::batch::eccentric_from_mean_batch(&[0.25, 0.5], &[0.4, 0.4], &mut out)
    );
    assert_eq!(
        take_out(),
        readme_output_after("### `eccentric_from_mean_batch`\n")?
    );
    Ok(())
}

#[test]
fn readme_example_edelbaum_delta_v_u() -> Result<(), Box<dyn core::error::Error>> {
    // Given measured inputs, when the README example runs, then its printed result matches.
    use ricemath_orbit::uncertain::Measured;
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r = ricemath_orbit::uncertain_rest::edelbaum_delta_v_u(
        m(7.0, 0.01),
        m(7.0, 0.01),
        m(0.1, 0.0005),
    )
    .unwrap();
    assert!(r.std_dev >= 0.0);
    println!("ok");
    assert_eq!(
        take_out(),
        readme_output_after("### `edelbaum_delta_v_u`\n")?
    );
    Ok(())
}

#[test]
fn readme_example_true_from_mean_batch() -> Result<(), Box<dyn core::error::Error>> {
    // Given table columns, when the documented batch runs, then its printed status matches.
    let mut out = [0.0; 2];
    println!(
        "{:?}",
        ricemath_orbit::batch::true_from_mean_batch(&[0.25, 0.5], &[0.4, 0.4], &mut out)
    );
    assert_eq!(
        take_out(),
        readme_output_after("### `true_from_mean_batch`\n")?
    );
    Ok(())
}

#[test]
fn readme_example_edelbaum_start_yaw_u() -> Result<(), Box<dyn core::error::Error>> {
    // Given measured inputs, when the README example runs, then its printed result matches.
    use ricemath_orbit::uncertain::Measured;
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r = ricemath_orbit::uncertain_rest::edelbaum_start_yaw_u(
        m(7.0, 0.01),
        m(7.0, 0.01),
        m(0.1, 0.0005),
    )
    .unwrap();
    assert!(r.std_dev >= 0.0);
    println!("ok");
    assert_eq!(
        take_out(),
        readme_output_after("### `edelbaum_start_yaw_u`\n")?
    );
    Ok(())
}

#[test]
fn readme_example_stumpff_c2_batch() -> Result<(), Box<dyn core::error::Error>> {
    // Given table columns, when the documented batch runs, then its printed status matches.
    let mut out = [0.0; 2];
    println!(
        "{:?}",
        ricemath_orbit::batch::stumpff_c2_batch(&[0.25, 0.5], &mut out)
    );
    assert_eq!(take_out(), readme_output_after("### `stumpff_c2_batch`\n")?);
    Ok(())
}

#[test]
fn readme_example_cr3bp_angular_rate_batch() -> Result<(), Box<dyn core::error::Error>> {
    // Given table columns, when the documented batch runs, then its printed status matches.
    let mut out = [0.0; 2];
    println!(
        "{:?}",
        ricemath_orbit::batch::cr3bp_angular_rate_batch(&[1.0, 2.0], &[0.5, 0.75], &mut out)
    );
    assert_eq!(
        take_out(),
        readme_output_after("### `cr3bp_angular_rate_batch`\n")?
    );
    Ok(())
}

#[test]
fn readme_example_constant_acceleration_time_u() -> Result<(), Box<dyn core::error::Error>> {
    // Given measured inputs, when the README example runs, then its printed result matches.
    use ricemath_orbit::uncertain::Measured;
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r = ricemath_orbit::uncertain_rest::constant_acceleration_time_u(
        m(3.0, 0.01),
        m(1.0e-3, 0.000_003),
    )
    .unwrap();
    assert!(r.std_dev >= 0.0);
    println!("ok");
    assert_eq!(
        take_out(),
        readme_output_after("### `constant_acceleration_time_u`\n")?
    );
    Ok(())
}

#[test]
fn readme_example_oberth_excess_speed_u() -> Result<(), Box<dyn core::error::Error>> {
    // Given measured inputs, when the README example runs, then its printed result matches.
    use ricemath_orbit::uncertain::Measured;
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r = ricemath_orbit::uncertain_rest::oberth_excess_speed_u(
        m(1.0, 0.002),
        m(1.0, 0.002),
        m(7000.0, 7.0),
        m(398_600.441_8, 0.4),
    )
    .unwrap();
    assert!(r.std_dev >= 0.0);
    println!("ok");
    assert_eq!(
        take_out(),
        readme_output_after("### `oberth_excess_speed_u`\n")?
    );
    Ok(())
}

#[test]
fn readme_example_ground_track_shift_u() -> Result<(), Box<dyn core::error::Error>> {
    // Given measured inputs, when the README example runs, then its printed result matches.
    use ricemath_orbit::uncertain::Measured;
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r = ricemath_orbit::uncertain_rest::ground_track_shift_u(
        m(5400.0, 10.0),
        m(7.292_115_9e-5, 1.0e-7),
    )
    .unwrap();
    assert!(r.std_dev >= 0.0);
    println!("ok");
    assert_eq!(
        take_out(),
        readme_output_after("### `ground_track_shift_u`\n")?
    );
    Ok(())
}

#[test]
fn readme_example_repeat_ground_track_semi_major_axis_u() -> Result<(), Box<dyn core::error::Error>>
{
    // Given measured inputs, when the README example runs, then its printed result matches.
    use ricemath_orbit::uncertain::Measured;
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r = ricemath_orbit::uncertain_rest::repeat_ground_track_semi_major_axis_u(
        15,
        1,
        m(7.292_115_9e-5, 1.0e-8),
        m(398_600.441_8, 0.4),
    )
    .unwrap();
    assert!(r.std_dev >= 0.0);
    println!("ok");
    assert_eq!(
        take_out(),
        readme_output_after("### `repeat_ground_track_semi_major_axis_u`\n")?
    );
    Ok(())
}

#[test]
fn readme_example_hill_drift_per_orbit_u() -> Result<(), Box<dyn core::error::Error>> {
    // Given measured inputs, when the README example runs, then its printed result matches.
    use ricemath_orbit::uncertain::Measured;
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r = ricemath_orbit::uncertain_rest::hill_drift_per_orbit_u(m(1.0, 0.003)).unwrap();
    assert!(r.std_dev >= 0.0);
    println!("ok");
    assert_eq!(
        take_out(),
        readme_output_after("### `hill_drift_per_orbit_u`\n")?
    );
    Ok(())
}

#[test]
fn readme_example_hill_drift_rate_u() -> Result<(), Box<dyn core::error::Error>> {
    // Given measured inputs, when the README example runs, then its printed result matches.
    use ricemath_orbit::uncertain::Measured;
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r = ricemath_orbit::uncertain_rest::hill_drift_rate_u(m(0.001, 0.000_003), m(10.0, 0.03))
        .unwrap();
    assert!(r.std_dev >= 0.0);
    println!("ok");
    assert_eq!(
        take_out(),
        readme_output_after("### `hill_drift_rate_u`\n")?
    );
    Ok(())
}

#[test]
fn readme_example_cr3bp_mass_ratio_u() -> Result<(), Box<dyn core::error::Error>> {
    // Given measured inputs, when the README example runs, then its printed result matches.
    use ricemath_orbit::uncertain::Measured;
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r =
        ricemath_orbit::uncertain_rest::cr3bp_mass_ratio_u(m(81.0, 0.2), m(1.0, 0.003)).unwrap();
    assert!(r.std_dev >= 0.0);
    println!("ok");
    assert_eq!(
        take_out(),
        readme_output_after("### `cr3bp_mass_ratio_u`\n")?
    );
    Ok(())
}

#[test]
fn readme_example_cr3bp_angular_rate_u() -> Result<(), Box<dyn core::error::Error>> {
    // Given measured inputs, when the README example runs, then its printed result matches.
    use ricemath_orbit::uncertain::Measured;
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r =
        ricemath_orbit::uncertain_rest::cr3bp_angular_rate_u(m(4.0e14, 1.0e12), m(3.84e8, 1.0e6))
            .unwrap();
    assert!(r.std_dev >= 0.0);
    println!("ok");
    assert_eq!(
        take_out(),
        readme_output_after("### `cr3bp_angular_rate_u`\n")?
    );
    Ok(())
}

#[test]
fn readme_example_cr3bp_time_to_si_u() -> Result<(), Box<dyn core::error::Error>> {
    // Given measured inputs, when the README example runs, then its printed result matches.
    use ricemath_orbit::uncertain::Measured;
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r =
        ricemath_orbit::uncertain_rest::cr3bp_time_to_si_u(m(2.0, 0.005), m(0.5, 0.001)).unwrap();
    assert!(r.std_dev >= 0.0);
    println!("ok");
    assert_eq!(
        take_out(),
        readme_output_after("### `cr3bp_time_to_si_u`\n")?
    );
    Ok(())
}

#[test]
fn readme_example_cr3bp_time_from_si_u() -> Result<(), Box<dyn core::error::Error>> {
    // Given measured inputs, when the README example runs, then its printed result matches.
    use ricemath_orbit::uncertain::Measured;
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r =
        ricemath_orbit::uncertain_rest::cr3bp_time_from_si_u(m(4.0, 0.01), m(0.5, 0.001)).unwrap();
    assert!(r.std_dev >= 0.0);
    println!("ok");
    assert_eq!(
        take_out(),
        readme_output_after("### `cr3bp_time_from_si_u`\n")?
    );
    Ok(())
}

#[test]
fn readme_example_scale_u() -> Result<(), Box<dyn core::error::Error>> {
    // Given measured inputs, when the README example runs, then its printed result matches.
    use ricemath_orbit::uncertain::Measured;
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let a = [m(0.0, 0.0), m(7.5, 0.01), m(-0.5, 0.01)];
    let r = ricemath_orbit::uncertain_vectors::scale_u(m(10.0, 0.1), a).unwrap();
    assert!(r[1].std_dev > 0.0);
    println!("ok");
    assert_eq!(take_out(), readme_output_after("### `scale_u`\n")?);
    Ok(())
}

#[test]
fn readme_example_jacobi_constant_u() -> Result<(), Box<dyn core::error::Error>> {
    // Given measured inputs, when the README example runs, then its printed result matches.
    use ricemath_orbit::uncertain::Measured;
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r = [m(0.5, 0.001), m(0.1, 0.001), m(0.0, 0.0)];
    let v = [m(0.0, 0.001), m(0.5, 0.001), m(0.0, 0.0)];
    let c = ricemath_orbit::uncertain_vectors::jacobi_constant_u(r, v, m(0.01215, 1e-5)).unwrap();
    assert!(c.std_dev > 0.0);
    println!("ok");
    assert_eq!(
        take_out(),
        readme_output_after("### `jacobi_constant_u`\n")?
    );
    Ok(())
}

#[test]
fn readme_example_cr3bp_acceleration_u() -> Result<(), Box<dyn core::error::Error>> {
    // Given measured inputs, when the README example runs, then its printed result matches.
    use ricemath_orbit::uncertain::Measured;
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r = [m(0.5, 0.001), m(0.1, 0.001), m(0.0, 0.0)];
    let v = [m(0.0, 0.001), m(0.5, 0.001), m(0.0, 0.0)];
    let a =
        ricemath_orbit::uncertain_vectors::cr3bp_acceleration_u(r, v, m(0.01215, 1e-5)).unwrap();
    assert!(a[0].std_dev > 0.0);
    println!("ok");
    assert_eq!(
        take_out(),
        readme_output_after("### `cr3bp_acceleration_u`\n")?
    );
    Ok(())
}

#[test]
fn readme_example_cw_propagate_u() -> Result<(), Box<dyn core::error::Error>> {
    // Given measured inputs, when the README example runs, then its printed result matches.
    use ricemath_orbit::uncertain::Measured;
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r0 = [m(100.0, 0.1), m(-250.0, 0.1), m(40.0, 0.1)];
    let v0 = [m(0.2, 0.001), m(-0.1, 0.001), m(0.05, 0.001)];
    let s =
        ricemath_orbit::uncertain_vectors::cw_propagate_u(r0, v0, m(0.00113, 1e-6), m(1700.0, 1.0))
            .unwrap();
    assert!(s[0].std_dev > 0.0);
    println!("ok");
    assert_eq!(take_out(), readme_output_after("### `cw_propagate_u`\n")?);
    Ok(())
}

#[test]
fn readme_example_cw_two_impulse_u() -> Result<(), Box<dyn core::error::Error>> {
    // Given measured inputs, when the README example runs, then its printed result matches.
    use ricemath_orbit::uncertain::Measured;
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r0 = [m(100.0, 0.1), m(0.0, 0.1), m(0.0, 0.0)];
    let v0 = [m(0.0, 0.001), m(0.0, 0.001), m(0.0, 0.0)];
    let s = ricemath_orbit::uncertain_vectors::cw_two_impulse_u(
        r0,
        v0,
        m(0.0011, 1e-6),
        m(2000.0, 1.0),
    )
    .unwrap();
    assert!(s[0].std_dev >= 0.0);
    println!("ok");
    assert_eq!(take_out(), readme_output_after("### `cw_two_impulse_u`\n")?);
    Ok(())
}

#[test]
fn readme_example_lambert_parabolic_time_u() -> Result<(), Box<dyn core::error::Error>> {
    // Given measured inputs, when the README example runs, then its printed result matches.
    use ricemath_orbit::{
        Direction, uncertain::Measured, uncertain_vectors::lambert_parabolic_time_u,
    };
    let m = |v, s| Measured::new(v, s).unwrap();
    let r1 = [m(7000.0, 7.0), m(0.0, 0.0), m(0.0, 0.0)];
    let r2 = [m(0.0, 0.0), m(7000.0, 7.0), m(0.0, 0.0)];
    let time =
        lambert_parabolic_time_u(r1, r2, m(398_600.441_8, 400.0), Direction::Prograde).unwrap();
    assert!(time.std_dev > 0.0);
    println!("ok");
    assert_eq!(
        take_out(),
        readme_output_after("### `lambert_parabolic_time_u`\n")?
    );
    Ok(())
}

#[test]
fn readme_example_add_u() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_orbit::uncertain::Measured;
    let m = |v| Measured::new(v, 0.01).unwrap();
    let a = [m(3.0), m(4.0), m(1.0)];
    let r = ricemath_orbit::uncertain_vectors::add_u(a, [m(2.0), m(-1.0), m(5.0)]).unwrap();
    assert!(r[0].std_dev > 0.0);
    println!("ok");
    assert_eq!(take_out(), readme_output_after("### `add_u`\n")?);
    Ok(())
}

#[test]
fn readme_example_sub_u() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_orbit::uncertain::Measured;
    let m = |v| Measured::new(v, 0.01).unwrap();
    let a = [m(3.0), m(4.0), m(1.0)];
    let r = ricemath_orbit::uncertain_vectors::sub_u(a, [m(2.0), m(-1.0), m(5.0)]).unwrap();
    assert!(r[0].std_dev > 0.0);
    println!("ok");
    assert_eq!(take_out(), readme_output_after("### `sub_u`\n")?);
    Ok(())
}

#[test]
fn readme_example_dot_u() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_orbit::uncertain::Measured;
    let m = |v| Measured::new(v, 0.01).unwrap();
    let a = [m(3.0), m(4.0), m(1.0)];
    let r = ricemath_orbit::uncertain_vectors::dot_u(a, [m(2.0), m(-1.0), m(5.0)]).unwrap();
    assert!(r.std_dev > 0.0);
    println!("ok");
    assert_eq!(take_out(), readme_output_after("### `dot_u`\n")?);
    Ok(())
}

#[test]
fn readme_example_cross_u() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_orbit::uncertain::Measured;
    let m = |v| Measured::new(v, 0.01).unwrap();
    let a = [m(3.0), m(4.0), m(1.0)];
    let r = ricemath_orbit::uncertain_vectors::cross_u(a, [m(2.0), m(-1.0), m(5.0)]).unwrap();
    assert!(r[0].std_dev > 0.0);
    println!("ok");
    assert_eq!(take_out(), readme_output_after("### `cross_u`\n")?);
    Ok(())
}

#[test]
fn readme_example_norm_u() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_orbit::uncertain::Measured;
    let m = |v| Measured::new(v, 0.01).unwrap();
    let a = [m(3.0), m(4.0), m(1.0)];
    let r = ricemath_orbit::uncertain_vectors::norm_u(a).unwrap();
    assert!(r.std_dev > 0.0);
    println!("ok");
    assert_eq!(take_out(), readme_output_after("### `norm_u`\n")?);
    Ok(())
}
