//! Runnable README examples and checks of the documentation contract.
//! Each README `rust` block runs here word for word, with `println!` collected into a string.

use std::cell::RefCell;

thread_local! {
    static OUT: RefCell<String> = const { RefCell::new(String::new()) };
}

// A local `println!` collects the printed text so that a test can compare it with the README.
macro_rules! println {
    ($($arg:tt)*) => {
        OUT.with(|out| {
            let mut out = out.borrow_mut();
            out.push_str(&format!($($arg)*));
            out.push('\n');
        })
    };
}

fn printed() -> String {
    OUT.with(|out| core::mem::take(&mut *out.borrow_mut()))
}

/// Returns the `text` block that follows the `n`th `rust` block of README.md.
fn readme_output(n: usize) -> String {
    let readme = include_str!("../README.md");
    let section = readme.split("```rust\n").nth(n + 1).unwrap_or_default();
    let (_, after) = section.split_once("```\n").unwrap_or_default();
    let (_, after) = after.split_once("```text\n").unwrap_or_default();
    let (output, _) = after.split_once("```").unwrap_or_default();
    output.to_string()
}

fn indent(body: &str) -> String {
    let mut indented = String::new();
    for line in body.lines() {
        if !line.is_empty() {
            indented.push_str("    ");
            indented.push_str(line);
        }
        indented.push('\n');
    }
    indented
}

#[test]
fn readme_rust_blocks_match_runnable_tests() {
    // Given README Rust blocks, when matched with tests, then every body is run verbatim.
    let readme = include_str!("../README.md");
    let tests = include_str!("doc_examples.rs");
    let mut blocks = 0;
    for section in readme.split("```rust\n").skip(1) {
        let (body, _) = section.split_once("```").unwrap_or_default();
        assert_ne!(body, "");
        assert!(
            tests.contains(&indent(body)),
            "README example differs from its test: {body}"
        );
        assert_ne!(readme_output(blocks), "", "no output block after: {body}");
        blocks += 1;
    }
    assert_eq!(blocks, tests.matches("#[test]\nfn readme_example_").count());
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
            .split_once(&format!("\n{heading}\n"))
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
                assert!(
                    readme.contains(&format!("\n### `{name}`\n")),
                    "missing function section: {name}"
                );
            }
        }
    }
    Ok(())
}

#[test]
fn readme_example_000_quick_start_result() {
    // Given the README example quick_start_result, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::{State, propagate};

    fn main() {
        // A circular orbit with radius 1 and mu = 1 has period 2 pi.
        let initial = State {
            r: [1.0_f64, 0.0, 0.0],
            v: [0.0, 1.0, 0.0],
        };
        match propagate(initial, core::f64::consts::FRAC_PI_2, 1.0) {
            Ok(next) => println!("{:?}", next),
            Err(error) => println!("error: {error}"),
        }
    }
    main();
    assert_eq!(printed(), readme_output(0));
}
#[test]
fn readme_example_001_quick_start_error() {
    // Given the README example quick_start_error, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::true_from_eccentric;

    fn main() {
        // An oval path needs 0 <= e < 1, so e = 1.5 is not valid.
        match true_from_eccentric(1.0_f64, 1.5) {
            Ok(nu) => println!("true anomaly: {nu}"),
            Err(error) => println!("error: {error}"),
        }
    }
    main();
    assert_eq!(printed(), readme_output(1));
}
#[test]
fn readme_example_002_true_from_eccentric() {
    // Given the README example true_from_eccentric, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::true_from_eccentric;
    println!("{:?}", true_from_eccentric(1.0_f64, 0.5));
    assert_eq!(printed(), readme_output(2));
}
#[test]
fn readme_example_003_eccentric_from_true() {
    // Given the README example eccentric_from_true, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::eccentric_from_true;
    println!("{:?}", eccentric_from_true(1.0_f64, 0.5));
    assert_eq!(printed(), readme_output(3));
}
#[test]
fn readme_example_004_mean_from_eccentric() {
    // Given the README example mean_from_eccentric, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::mean_from_eccentric;
    println!("{:?}", mean_from_eccentric(1.0_f64, 0.5));
    assert_eq!(printed(), readme_output(4));
}
#[test]
fn readme_example_005_true_from_hyperbolic() {
    // Given the README example true_from_hyperbolic, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::true_from_hyperbolic;
    println!("{:?}", true_from_hyperbolic(1.0_f64, 1.5));
    assert_eq!(printed(), readme_output(5));
}
#[test]
fn readme_example_006_hyperbolic_from_true() {
    // Given the README example hyperbolic_from_true, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::hyperbolic_from_true;
    println!("{:?}", hyperbolic_from_true(1.0_f64, 1.5));
    assert_eq!(printed(), readme_output(6));
}
#[test]
fn readme_example_007_mean_from_hyperbolic() {
    // Given the README example mean_from_hyperbolic, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::mean_from_hyperbolic;
    println!("{:?}", mean_from_hyperbolic(1.0_f64, 1.5));
    assert_eq!(printed(), readme_output(7));
}
#[test]
fn readme_example_008_eccentric_from_mean() {
    // Given the README example eccentric_from_mean, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::eccentric_from_mean;
    println!("{:?}", eccentric_from_mean(1.0_f64, 0.5));
    assert_eq!(printed(), readme_output(8));
}
#[test]
fn readme_example_009_hyperbolic_from_mean() {
    // Given the README example hyperbolic_from_mean, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::hyperbolic_from_mean;
    println!("{:?}", hyperbolic_from_mean(1.0_f64, 1.5));
    assert_eq!(printed(), readme_output(9));
}
#[test]
fn readme_example_010_true_from_parabolic_mean() {
    // Given the README example true_from_parabolic_mean, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::true_from_parabolic_mean;
    println!("{:?}", true_from_parabolic_mean(1.0_f64));
    assert_eq!(printed(), readme_output(10));
}
#[test]
fn readme_example_011_parabolic_mean_from_true() {
    // Given the README example parabolic_mean_from_true, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::parabolic_mean_from_true;
    println!("{:?}", parabolic_mean_from_true(1.0_f64));
    assert_eq!(printed(), readme_output(11));
}
#[test]
fn readme_example_012_true_from_mean() {
    // Given the README example true_from_mean, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::true_from_mean;
    println!("{:?}", true_from_mean(1.0_f64, 0.5));
    assert_eq!(printed(), readme_output(12));
}
#[test]
fn readme_example_013_time_of_flight() {
    // Given the README example time_of_flight, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::kepler::time_of_flight;
    println!(
        "{:?}",
        time_of_flight(7000.0_f64, 0.01, 0.0, 1.0, 398600.4418_f64)
    );
    assert_eq!(printed(), readme_output(13));
}
#[test]
fn readme_example_014_true_at_time() {
    // Given the README example true_at_time, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::kepler::true_at_time;
    println!(
        "{:?}",
        true_at_time(7000.0_f64, 0.01, 0.0, 600.0, 398600.4418_f64)
    );
    assert_eq!(printed(), readme_output(14));
}
#[test]
fn readme_example_015_universal_anomaly() {
    // Given the README example universal_anomaly, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::universal_anomaly;
    println!(
        "{:?}",
        universal_anomaly(7000.0_f64, 0.0, 1.0 / 7000.0, 600.0, 398600.4418_f64)
    );
    assert_eq!(printed(), readme_output(15));
}
#[test]
fn readme_example_016_propagate() {
    // Given the README example propagate, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::{State, propagate};
    let state = State {
        r: [7000.0_f64, 0.0, 0.0],
        v: [0.0, 7.5, 1.0],
    };
    println!("{:?}", propagate(state, 600.0, 398600.4418_f64));
    assert_eq!(printed(), readme_output(16));
}
#[test]
fn readme_example_017_propagate_j2_secular() {
    // Given the README example propagate_j2_secular, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::Classical;
    use ricemath_orbit::propagate::propagate_j2_secular;
    let elements = Classical {
        p: 7000.0_f64,
        e: 0.01,
        i: 0.9,
        raan: 0.5,
        argp: 1.0,
        nu: 0.3,
    };
    println!(
        "{:?}",
        propagate_j2_secular(
            elements,
            600.0,
            398600.4418_f64,
            1.08263e-3_f64,
            6378.137_f64
        )
    );
    assert_eq!(printed(), readme_output(17));
}
#[test]
fn readme_example_018_classical_to_state() {
    // Given the README example classical_to_state, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::{Classical, classical_to_state};
    let elements = Classical {
        p: 7000.0_f64,
        e: 0.01,
        i: 0.9,
        raan: 0.5,
        argp: 1.0,
        nu: 0.3,
    };
    println!("{:?}", classical_to_state(elements, 398600.4418_f64));
    assert_eq!(printed(), readme_output(18));
}
#[test]
fn readme_example_019_state_to_classical() {
    // Given the README example state_to_classical, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::{State, state_to_classical};
    let state = State {
        r: [7000.0_f64, 0.0, 0.0],
        v: [0.0, 7.5, 1.0],
    };
    println!("{:?}", state_to_classical(state, 398600.4418_f64));
    assert_eq!(printed(), readme_output(19));
}
#[test]
fn readme_example_020_equinoctial_to_state() {
    // Given the README example equinoctial_to_state, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::{Equinoctial, equinoctial_to_state};
    let elements = Equinoctial {
        p: 7000.0_f64,
        f: 0.01,
        g: 0.02,
        h: 0.1,
        k: 0.05,
        l: 0.3,
    };
    println!("{:?}", equinoctial_to_state(elements, 398600.4418_f64));
    assert_eq!(printed(), readme_output(20));
}
#[test]
fn readme_example_021_state_to_equinoctial() {
    // Given the README example state_to_equinoctial, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::{State, state_to_equinoctial};
    let state = State {
        r: [7000.0_f64, 0.0, 0.0],
        v: [0.0, 7.5, 1.0],
    };
    println!("{:?}", state_to_equinoctial(state, 398600.4418_f64));
    assert_eq!(printed(), readme_output(21));
}
#[test]
fn readme_example_022_classical_to_equinoctial() {
    // Given the README example classical_to_equinoctial, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::{Classical, classical_to_equinoctial};
    let elements = Classical {
        p: 7000.0_f64,
        e: 0.01,
        i: 0.9,
        raan: 0.5,
        argp: 1.0,
        nu: 0.3,
    };
    println!("{:?}", classical_to_equinoctial(elements));
    assert_eq!(printed(), readme_output(22));
}
#[test]
fn readme_example_023_equinoctial_to_classical() {
    // Given the README example equinoctial_to_classical, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::{Equinoctial, equinoctial_to_classical};
    let elements = Equinoctial {
        p: 7000.0_f64,
        f: 0.01,
        g: 0.02,
        h: 0.1,
        k: 0.05,
        l: 0.3,
    };
    println!("{:?}", equinoctial_to_classical(elements));
    assert_eq!(printed(), readme_output(23));
}
#[test]
fn readme_example_024_classical_to_delaunay() {
    // Given the README example classical_to_delaunay, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::Classical;
    use ricemath_orbit::classical::classical_to_delaunay;
    let elements = Classical {
        p: 7000.0_f64,
        e: 0.01,
        i: 0.9,
        raan: 0.5,
        argp: 1.0,
        nu: 0.3,
    };
    println!("{:?}", classical_to_delaunay(elements, 398600.4418_f64));
    assert_eq!(printed(), readme_output(24));
}
#[test]
fn readme_example_025_delaunay_to_classical() {
    // Given the README example delaunay_to_classical, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::classical::{Delaunay, delaunay_to_classical};
    let d = Delaunay {
        big_l: 52821.0_f64,
        big_g: 52800.0,
        big_h: 32000.0,
        l: 0.3,
        g: 1.0,
        h: 0.5,
    };
    println!("{:?}", delaunay_to_classical(d, 398600.4418_f64));
    assert_eq!(printed(), readme_output(25));
}
#[test]
fn readme_example_026_flight_path_angle() {
    // Given the README example flight_path_angle, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::classical::flight_path_angle;
    println!("{:?}", flight_path_angle(0.1_f64, 0.5));
    assert_eq!(printed(), readme_output(26));
}
#[test]
fn readme_example_027_radius_at_true() {
    // Given the README example radius_at_true, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::classical::radius_at_true;
    println!("{:?}", radius_at_true(7000.0_f64, 0.01, 0.3));
    assert_eq!(printed(), readme_output(27));
}
#[test]
fn readme_example_028_speed_at_true() {
    // Given the README example speed_at_true, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::classical::speed_at_true;
    println!(
        "{:?}",
        speed_at_true(7000.0_f64, 0.01, 0.3, 398600.4418_f64)
    );
    assert_eq!(printed(), readme_output(28));
}
#[test]
fn readme_example_029_true_at_radius() {
    // Given the README example true_at_radius, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::classical::true_at_radius;
    println!("{:?}", true_at_radius(7000.0_f64, 0.01, 7000.0));
    assert_eq!(printed(), readme_output(29));
}
#[test]
fn readme_example_030_mean_longitude_from_true() {
    // Given the README example mean_longitude_from_true, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::equinoctial::mean_longitude_from_true;
    println!("{:?}", mean_longitude_from_true(0.01_f64, 0.02, 0.3));
    assert_eq!(printed(), readme_output(30));
}
#[test]
fn readme_example_031_eccentric_longitude_from_mean() {
    // Given the README example eccentric_longitude_from_mean, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::equinoctial::eccentric_longitude_from_mean;
    println!("{:?}", eccentric_longitude_from_mean(0.01_f64, 0.02, 0.3));
    assert_eq!(printed(), readme_output(31));
}
#[test]
fn readme_example_032_true_longitude_from_mean() {
    // Given the README example true_longitude_from_mean, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::equinoctial::true_longitude_from_mean;
    println!("{:?}", true_longitude_from_mean(0.01_f64, 0.02, 0.3));
    assert_eq!(printed(), readme_output(32));
}
#[test]
fn readme_example_033_lambert() {
    // Given the README example lambert, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::{Direction, lambert};
    let r1 = [7000.0_f64, 0.0, 0.0];
    let r2 = [0.0, 7500.0, 0.0];
    println!(
        "{:?}",
        lambert(r1, r2, 2000.0, 398600.4418_f64, Direction::Prograde)
    );
    assert_eq!(printed(), readme_output(33));
}
#[test]
fn readme_example_034_lambert_multi() {
    // Given the README example lambert_multi, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::Direction;
    use ricemath_orbit::lambert::lambert_multi;
    let r1 = [7000.0_f64, 0.0, 0.0];
    let r2 = [0.0, 7500.0, 0.0];
    println!(
        "{:?}",
        lambert_multi(
            r1,
            r2,
            12000.0,
            398600.4418_f64,
            Direction::Prograde,
            1,
            true
        )
    );
    assert_eq!(printed(), readme_output(34));
}
#[test]
fn readme_example_035_lambert_min_energy() {
    // Given the README example lambert_min_energy, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::Direction;
    use ricemath_orbit::lambert::lambert_min_energy;
    let r1 = [7000.0_f64, 0.0, 0.0];
    let r2 = [0.0, 7500.0, 0.0];
    println!(
        "{:?}",
        lambert_min_energy(r1, r2, 398600.4418_f64, Direction::Prograde)
    );
    assert_eq!(printed(), readme_output(35));
}
#[test]
fn readme_example_036_lambert_parabolic_time() {
    // Given the README example lambert_parabolic_time, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::Direction;
    use ricemath_orbit::lambert::lambert_parabolic_time;
    let r1 = [7000.0_f64, 0.0, 0.0];
    let r2 = [0.0, 7500.0, 0.0];
    println!(
        "{:?}",
        lambert_parabolic_time(r1, r2, 398600.4418_f64, Direction::Prograde)
    );
    assert_eq!(printed(), readme_output(36));
}
#[test]
fn readme_example_037_hohmann() {
    // Given the README example hohmann, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::hohmann;
    println!("{:?}", hohmann(7000.0_f64, 42164.0, 398600.4418_f64));
    assert_eq!(printed(), readme_output(37));
}
#[test]
fn readme_example_038_bielliptic() {
    // Given the README example bielliptic, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::bielliptic;
    println!(
        "{:?}",
        bielliptic(7000.0_f64, 100000.0, 42164.0, 398600.4418_f64)
    );
    assert_eq!(printed(), readme_output(38));
}
#[test]
fn readme_example_039_plane_change() {
    // Given the README example plane_change, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::plane_change;
    println!("{:?}", plane_change(7.5_f64, 0.1));
    assert_eq!(printed(), readme_output(39));
}
#[test]
fn readme_example_040_combined_plane_change() {
    // Given the README example combined_plane_change, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::combined_plane_change;
    println!("{:?}", combined_plane_change(7.5_f64, 3.1, 0.5));
    assert_eq!(printed(), readme_output(40));
}
#[test]
fn readme_example_041_departure_delta_v() {
    // Given the README example departure_delta_v, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::maneuver::departure_delta_v;
    println!("{:?}", departure_delta_v(7000.0_f64, 3.0, 398600.4418_f64));
    assert_eq!(printed(), readme_output(41));
}
#[test]
fn readme_example_042_phasing() {
    // Given the README example phasing, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::maneuver::phasing;
    println!("{:?}", phasing(42164.0_f64, 0.1, 2, 398600.4418_f64));
    assert_eq!(printed(), readme_output(42));
}
#[test]
fn readme_example_043_rendezvous_phase_angle() {
    // Given the README example rendezvous_phase_angle, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::maneuver::rendezvous_phase_angle;
    println!(
        "{:?}",
        rendezvous_phase_angle(7000.0_f64, 42164.0, 398600.4418_f64)
    );
    assert_eq!(printed(), readme_output(43));
}
#[test]
fn readme_example_044_j2_rates() {
    // Given the README example j2_rates, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::j2_rates;
    println!(
        "{:?}",
        j2_rates(
            7000.0_f64,
            0.01,
            0.9,
            398600.4418_f64,
            1.08263e-3_f64,
            6378.137_f64
        )
    );
    assert_eq!(printed(), readme_output(44));
}
#[test]
fn readme_example_045_sun_synchronous_inclination() {
    // Given the README example sun_synchronous_inclination, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::sun_synchronous_inclination;
    println!(
        "{:?}",
        sun_synchronous_inclination(
            7000.0_f64,
            0.0,
            1.99e-7,
            398600.4418_f64,
            1.08263e-3_f64,
            6378.137_f64
        )
    );
    assert_eq!(printed(), readme_output(45));
}
#[test]
fn readme_example_046_nodal_period() {
    // Given the README example nodal_period, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::j2::nodal_period;
    println!(
        "{:?}",
        nodal_period(
            7000.0_f64,
            0.01,
            0.9,
            398600.4418_f64,
            1.08263e-3_f64,
            6378.137_f64
        )
    );
    assert_eq!(printed(), readme_output(46));
}
#[test]
fn readme_example_047_apsidal_period() {
    // Given the README example apsidal_period, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::j2::apsidal_period;
    println!(
        "{:?}",
        apsidal_period(
            7000.0_f64,
            0.01,
            0.9,
            398600.4418_f64,
            1.08263e-3_f64,
            6378.137_f64
        )
    );
    assert_eq!(printed(), readme_output(47));
}
#[test]
fn readme_example_048_sun_synchronous_semi_major_axis() {
    // Given the README example sun_synchronous_semi_major_axis, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::j2::sun_synchronous_semi_major_axis;
    println!(
        "{:?}",
        sun_synchronous_semi_major_axis(
            0.0_f64,
            1.7,
            1.99e-7,
            398600.4418_f64,
            1.08263e-3_f64,
            6378.137_f64
        )
    );
    assert_eq!(printed(), readme_output(48));
}
#[test]
fn readme_example_049_stumpff_c2() {
    // Given the README example stumpff_c2, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::stumpff_c2;
    println!("{:?}", stumpff_c2(0.5_f64));
    assert_eq!(printed(), readme_output(49));
}
#[test]
fn readme_example_050_stumpff_c3() {
    // Given the README example stumpff_c3, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::stumpff_c3;
    println!("{:?}", stumpff_c3(0.5_f64));
    assert_eq!(printed(), readme_output(50));
}
#[test]
fn readme_example_051_add() {
    // Given the README example add, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::vector::add;
    println!("{:?}", add([1.0_f64, 2.0, 3.0], [4.0_f64, 5.0, 6.0]));
    assert_eq!(printed(), readme_output(51));
}
#[test]
fn readme_example_052_sub() {
    // Given the README example sub, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::vector::sub;
    println!("{:?}", sub([1.0_f64, 2.0, 3.0], [4.0_f64, 5.0, 6.0]));
    assert_eq!(printed(), readme_output(52));
}
#[test]
fn readme_example_053_scale() {
    // Given the README example scale, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::vector::scale;
    println!("{:?}", scale(2.0_f64, [1.0_f64, 2.0, 3.0]));
    assert_eq!(printed(), readme_output(53));
}
#[test]
fn readme_example_054_dot() {
    // Given the README example dot, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::vector::dot;
    println!("{:?}", dot([1.0_f64, 2.0, 3.0], [4.0_f64, 5.0, 6.0]));
    assert_eq!(printed(), readme_output(54));
}
#[test]
fn readme_example_055_cross() {
    // Given the README example cross, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::vector::cross;
    println!("{:?}", cross([1.0_f64, 2.0, 3.0], [4.0_f64, 5.0, 6.0]));
    assert_eq!(printed(), readme_output(55));
}
#[test]
fn readme_example_056_norm() {
    // Given the README example norm, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::vector::norm;
    println!("{:?}", norm([1.0_f64, 2.0, 3.0]));
    assert_eq!(printed(), readme_output(56));
}
#[test]
fn readme_example_057_to_f64() {
    // Given the README example to_f64, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::Float;
    println!("{:?}", Float::to_f64(1.5_f32));
    assert_eq!(printed(), readme_output(57));
}
#[test]
fn readme_example_058_abs() {
    // Given the README example abs, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::Float;
    println!("{:?}", Float::abs(-2.5_f64));
    assert_eq!(printed(), readme_output(58));
}
#[test]
fn readme_example_059_min() {
    // Given the README example min, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::Float;
    println!("{:?}", Float::min(1.0_f64, 2.0));
    assert_eq!(printed(), readme_output(59));
}
#[test]
fn readme_example_060_max() {
    // Given the README example max, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::Float;
    println!("{:?}", Float::max(1.0_f64, 2.0));
    assert_eq!(printed(), readme_output(60));
}
#[test]
fn readme_example_061_copysign() {
    // Given the README example copysign, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::Float;
    println!("{:?}", Float::copysign(3.0_f64, -1.0));
    assert_eq!(printed(), readme_output(61));
}
#[test]
fn readme_example_062_round() {
    // Given the README example round, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::Float;
    println!("{:?}", Float::round(2.5_f64));
    assert_eq!(printed(), readme_output(62));
}
#[test]
fn readme_example_063_sqrt() {
    // Given the README example sqrt, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::Float;
    println!("{:?}", Float::sqrt(2.0_f64));
    assert_eq!(printed(), readme_output(63));
}
#[test]
fn readme_example_064_cbrt() {
    // Given the README example cbrt, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::Float;
    println!("{:?}", Float::cbrt(27.0_f64));
    assert_eq!(printed(), readme_output(64));
}
#[test]
fn readme_example_065_hypot() {
    // Given the README example hypot, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::Float;
    println!("{:?}", Float::hypot(3.0_f64, 4.0));
    assert_eq!(printed(), readme_output(65));
}
#[test]
fn readme_example_066_exp() {
    // Given the README example exp, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::Float;
    println!("{:?}", Float::exp(1.0_f64));
    assert_eq!(printed(), readme_output(66));
}
#[test]
fn readme_example_067_exp_m1() {
    // Given the README example exp_m1, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::Float;
    println!("{:?}", Float::exp_m1(1.0e-3_f64));
    assert_eq!(printed(), readme_output(67));
}
#[test]
fn readme_example_068_ln() {
    // Given the README example ln, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::Float;
    println!("{:?}", Float::ln(10.0_f64));
    assert_eq!(printed(), readme_output(68));
}
#[test]
fn readme_example_069_ln_1p() {
    // Given the README example ln_1p, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::Float;
    println!("{:?}", Float::ln_1p(1.0e-3_f64));
    assert_eq!(printed(), readme_output(69));
}
#[test]
fn readme_example_070_sin() {
    // Given the README example sin, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::Float;
    println!("{:?}", Float::sin(1.0_f64));
    assert_eq!(printed(), readme_output(70));
}
#[test]
fn readme_example_071_cos() {
    // Given the README example cos, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::Float;
    println!("{:?}", Float::cos(1.0_f64));
    assert_eq!(printed(), readme_output(71));
}
#[test]
fn readme_example_072_tan() {
    // Given the README example tan, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::Float;
    println!("{:?}", Float::tan(1.0_f64));
    assert_eq!(printed(), readme_output(72));
}
#[test]
fn readme_example_073_asin() {
    // Given the README example asin, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::Float;
    println!("{:?}", Float::asin(0.5_f64));
    assert_eq!(printed(), readme_output(73));
}
#[test]
fn readme_example_074_acos() {
    // Given the README example acos, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::Float;
    println!("{:?}", Float::acos(0.5_f64));
    assert_eq!(printed(), readme_output(74));
}
#[test]
fn readme_example_075_atan() {
    // Given the README example atan, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::Float;
    println!("{:?}", Float::atan(1.0_f64));
    assert_eq!(printed(), readme_output(75));
}
#[test]
fn readme_example_076_atan2() {
    // Given the README example atan2, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::Float;
    println!("{:?}", Float::atan2(1.0_f64, 2.0));
    assert_eq!(printed(), readme_output(76));
}
#[test]
fn readme_example_077_sinh() {
    // Given the README example sinh, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::Float;
    println!("{:?}", Float::sinh(1.0_f64));
    assert_eq!(printed(), readme_output(77));
}
#[test]
fn readme_example_078_cosh() {
    // Given the README example cosh, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::Float;
    println!("{:?}", Float::cosh(1.0_f64));
    assert_eq!(printed(), readme_output(78));
}
#[test]
fn readme_example_079_tanh() {
    // Given the README example tanh, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::Float;
    println!("{:?}", Float::tanh(1.0_f64));
    assert_eq!(printed(), readme_output(79));
}
#[test]
fn readme_example_080_asinh() {
    // Given the README example asinh, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::Float;
    println!("{:?}", Float::asinh(1.0_f64));
    assert_eq!(printed(), readme_output(80));
}
#[test]
fn readme_example_081_atanh() {
    // Given the README example atanh, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::Float;
    println!("{:?}", Float::atanh(0.5_f64));
    assert_eq!(printed(), readme_output(81));
}
#[test]
fn readme_example_082_is_nan() {
    // Given the README example is_nan, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::Float;
    println!("{:?}", Float::is_nan(f64::NAN));
    assert_eq!(printed(), readme_output(82));
}
#[test]
fn readme_example_083_is_finite() {
    // Given the README example is_finite, when it runs, then it prints the block after it.
    let _ = printed();
    use ricemath_orbit::Float;
    println!("{:?}", Float::is_finite(1.0_f64));
    assert_eq!(printed(), readme_output(83));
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
        .split_once("## Functions")
        .ok_or("missing task group")?;
    let (tasks, _) = tasks
        .split_once("\n### ")
        .ok_or("missing function section")?;
    for link in tasks
        .split("](https://github.com/ricemath/ricemath-orbit/blob/main/docs/guide/")
        .skip(1)
    {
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
            let base = "https://github.com/ricemath/ricemath-orbit/blob/main/";
            let tree = "https://github.com/ricemath/ricemath-orbit/tree/main/";
            if target.is_empty()
                || (target.starts_with("https://")
                    && !target.starts_with(base)
                    && !target.starts_with(tree))
            {
                continue;
            }
            let local = target
                .strip_prefix(base)
                .or_else(|| target.strip_prefix(tree));
            if let Some(local) = local {
                assert!(root.join(local).exists(), "missing link target: {target}");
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
