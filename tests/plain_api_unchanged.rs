//! Plain API compatibility pins, not an independent accuracy oracle.
//!
//! Regenerate deliberately: `python3 -I tools/oracle/gen_plain_api.py`.
//! The generator compiles this file as a standalone program; tests only read data.
//! Keys are stable: new functions are allowed; removing or changing a pinned row fails.

use ricemath_orbit::{Float, classical, equinoctial, j2, kepler, maneuver, propagate};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

type Rows = BTreeMap<String, String>;

fn insert(rows: &mut Rows, key: String, value: String) {
    assert!(rows.insert(key.clone(), value).is_none(), "duplicate {key}");
}

fn rust_signatures(module: &str, source: &str) -> Rows {
    let mut rows = Rows::new();
    for (offset, _) in source.match_indices("\npub fn ") {
        let rest = source.get(offset + 1..).unwrap();
        let signature = rest.split('{').next().unwrap();
        let name = signature.strip_prefix("pub fn ").unwrap()
            .split(['<', '(']).next().unwrap();
        insert(&mut rows, format!("rust:{module}::{name}"),
            signature.split_whitespace().collect::<Vec<_>>().join(" "));
    }
    rows
}

fn signatures(root: &Path) -> Rows {
    let mut rows = Rows::new();
    let lib = fs::read_to_string(root.join("src/lib.rs")).unwrap();
    rows.extend(rust_signatures("lib", &lib));
    for module in lib.lines().filter_map(|s| s.strip_prefix("pub mod ")) {
        let module = module.trim_end_matches(';');
        let source = fs::read_to_string(root.join(format!("src/{module}.rs"))).unwrap();
        rows.extend(rust_signatures(module, &source));
    }
    let source = fs::read_to_string(root.join("src/float.rs")).unwrap();
    for line in source.split("macro_rules!").next().unwrap().lines() {
        if let Some(signature) = line.trim().strip_prefix("fn ") {
            let name = signature.split('(').next().unwrap();
            insert(&mut rows, format!("rust:Float::{name}"),
                format!("fn {}", signature.split_whitespace().collect::<Vec<_>>().join(" ")));
        }
    }
    let header = fs::read_to_string(root.join("capi/include/ricemath_orbit.h")).unwrap();
    for line in header.lines().filter(|s| s.contains("rm_orbit_") && s.ends_with(");")) {
        let name = line.split('(').next().unwrap().split_whitespace().last().unwrap()
            .trim_start_matches('*');
        insert(&mut rows, format!("c:{name}"), line.split_whitespace().collect::<Vec<_>>().join(" "));
    }
    rows
}

fn results(rows: &mut Rows) {
    macro_rules! pin {
        ($name:expr, $x:ident, $call:expr) => {
            for (point, $x) in [0.25_f64, 0.5, 0.75].into_iter().enumerate() {
                let result: f64 = $call.unwrap();
                insert(rows, format!("bits:{}:f64:{point}", $name), format!("{:016x}", result.to_bits()));
            }
            for (point, $x) in [0.25_f32, 0.5, 0.75].into_iter().enumerate() {
                let result: f32 = $call.unwrap();
                insert(rows, format!("bits:{}:f32:{point}", $name), format!("{:08x}", result.to_bits()));
            }
        };
    }
    // Three distinct, exactly representable interior inputs in both precisions.
    pin!("true_from_eccentric", x, ricemath_orbit::true_from_eccentric(x, 0.4));
    pin!("eccentric_from_true", x, ricemath_orbit::eccentric_from_true(x, 0.4));
    pin!("mean_from_eccentric", x, ricemath_orbit::mean_from_eccentric(x, 0.4));
    pin!("true_from_hyperbolic", x, ricemath_orbit::true_from_hyperbolic(x, 1.5));
    pin!("hyperbolic_from_true", x, ricemath_orbit::hyperbolic_from_true(x, 1.5));
    pin!("mean_from_hyperbolic", x, ricemath_orbit::mean_from_hyperbolic(x, 1.5));
    pin!("eccentric_from_mean", x, kepler::eccentric_from_mean(x, 0.4));
    pin!("hyperbolic_from_mean", x, kepler::hyperbolic_from_mean(x, 1.5));
    pin!("true_from_parabolic_mean", x, kepler::true_from_parabolic_mean(x));
    pin!("parabolic_mean_from_true", x, kepler::parabolic_mean_from_true(x));
    pin!("true_from_mean", x, kepler::true_from_mean(x, 0.4));
    pin!("time_of_flight", x, kepler::time_of_flight(2.0, 0.4, 0.1, x, 1.0));
    pin!("true_at_time", x, kepler::true_at_time(2.0, 0.4, 0.1, x, 1.0));
    pin!("stumpff_c2", x, ricemath_orbit::stumpff_c2(x));
    pin!("stumpff_c3", x, ricemath_orbit::stumpff_c3(x));
    pin!("universal_anomaly", x, propagate::universal_anomaly(2.0, 0.1, 0.4, x, 1.0));
    pin!("flight_path_angle", x, classical::flight_path_angle(0.4, x));
    pin!("radius_at_true", x, classical::radius_at_true(2.0, 0.4, x));
    pin!("speed_at_true", x, classical::speed_at_true(2.0, 0.4, x, 1.0));
    pin!("true_at_radius", x, classical::true_at_radius(2.0, 0.4, 1.5 + x));
    pin!("mean_longitude_from_true", x, equinoctial::mean_longitude_from_true(0.3, 0.1, x));
    pin!("eccentric_longitude_from_mean", x, equinoctial::eccentric_longitude_from_mean(0.3, 0.1, x));
    pin!("true_longitude_from_mean", x, equinoctial::true_longitude_from_mean(0.3, 0.1, x));
    pin!("plane_change", x, maneuver::plane_change(2.0, x));
    pin!("combined_plane_change", x, maneuver::combined_plane_change(2.0, 3.0, x));
    pin!("departure_delta_v", x, maneuver::departure_delta_v(2.0, x, 1.0));
    pin!("rendezvous_phase_angle", x, maneuver::rendezvous_phase_angle(2.0, 3.0 + x, 1.0));
    pin!("sun_synchronous_inclination", x, j2::sun_synchronous_inclination(2.0, 0.1, 0.0001 * x, 1.0, 0.01, 1.0));
    pin!("nodal_period", x, j2::nodal_period(2.0, 0.1, x, 1.0, 0.01, 1.0));
    pin!("apsidal_period", x, j2::apsidal_period(2.0, 0.1, x, 1.0, 0.01, 1.0));
    pin!("sun_synchronous_semi_major_axis", x, j2::sun_synchronous_semi_major_axis(0.1, 2.0, 0.0001 * x, 1.0, 0.01, 1.0));
    pin!("dot", x, Ok::<_, ricemath_orbit::Error>(ricemath_orbit::vector::dot([x, 1.0, 2.0], [3.0, 2.0, 1.0])));
    pin!("norm", x, Ok::<_, ricemath_orbit::Error>(ricemath_orbit::vector::norm([x, 1.0, 2.0])));
    pin!("lambert_parabolic_time", x, ricemath_orbit::lambert::lambert_parabolic_time([1.0, 0.0, 0.0], [x, 1.0, 0.0], 1.0, ricemath_orbit::Direction::Prograde));
    float_results(rows);
}

fn float_results(rows: &mut Rows) {
    macro_rules! pin {
        ($name:ident $(, $other:expr)?) => {
            for (point, x) in [0.25_f64, 0.5, 0.75].into_iter().enumerate() {
                let value = Float::$name(x $(, $other)?);
                insert(rows, format!("bits:Float::{}:f64:{point}", stringify!($name)), format!("{value:?}"));
            }
            for (point, x) in [0.25_f32, 0.5, 0.75].into_iter().enumerate() {
                let value = Float::$name(x $(, $other)?);
                insert(rows, format!("bits:Float::{}:f32:{point}", stringify!($name)), format!("{value:?}"));
            }
        };
    }
    macro_rules! number {
        ($name:ident $(, $other:expr)?) => {
            for (point, x) in [0.25_f64, 0.5, 0.75].into_iter().enumerate() {
                let value = Float::$name(x $(, $other)?);
                insert(rows, format!("bits:Float::{}:f64:{point}", stringify!($name)), format!("{:016x}", value.to_bits()));
            }
            for (point, x) in [0.25_f32, 0.5, 0.75].into_iter().enumerate() {
                let value = Float::$name(x $(, $other)?);
                insert(rows, format!("bits:Float::{}:f32:{point}", stringify!($name)), format!("{:x}", value.to_bits()));
            }
        };
    }
    // Float helpers are also part of the public Rust API.
    number!(to_f64);
    number!(abs);
    number!(round);
    number!(sqrt);
    number!(cbrt);
    number!(exp);
    number!(exp_m1);
    number!(ln);
    number!(ln_1p);
    number!(sin);
    number!(cos);
    number!(tan);
    number!(asin);
    number!(acos);
    number!(atan);
    number!(sinh);
    number!(cosh);
    number!(tanh);
    number!(asinh);
    number!(atanh);
    number!(min, 0.5);
    number!(max, 0.5);
    number!(copysign, 0.5);
    number!(hypot, 0.5);
    number!(atan2, 0.5);
    pin!(is_nan);
    pin!(is_finite);
}

fn snapshot(root: &Path) -> Rows {
    let mut rows = signatures(root);
    results(&mut rows);
    rows
}

#[cfg(not(test))]
fn main() -> std::io::Result<()> {
    use std::io::Write;
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    writeln!(out, "# Generated by python3 -I tools/oracle/gen_plain_api.py; do not edit.")?;
    writeln!(out, "# Characterization only: libm-backed f32/f64, x = 0.25, 0.5, 0.75.")?;
    for (key, value) in snapshot(root) {
        writeln!(out, "{key}\t{value}")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn compare(pinned: &str, current: &Rows) -> Result<(), String> {
        let mut count = 0;
        for line in pinned.lines().filter(|s| !s.starts_with('#') && !s.is_empty()) {
            let (key, want) = line.split_once('\t').ok_or("invalid pin row")?;
            if current.get(key).map(String::as_str) != Some(want) {
                return Err(format!("{key}: plain API changed or missing; expected {want}, got {:?}", current.get(key)));
            }
            count += 1;
        }
        if count == 0 { return Err("empty plain API snapshot".into()); }
        Ok(())
    }

    #[test]
    fn given_plain_calls_when_compared_then_signatures_and_bits_are_unchanged() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let pins = fs::read_to_string(root.join("tests/data/plain_api.txt")).unwrap();
        compare(&pins, &snapshot(root)).unwrap();
    }

    #[test]
    fn given_changed_or_missing_pins_when_compared_then_the_function_is_named() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let current = snapshot(root);
        for (key, value) in &current {
            let pinned = format!("{key}\t{value}\n");
            let mut changed = current.clone();
            changed.insert(key.clone(), format!("{value} changed"));
            assert!(compare(&pinned, &changed).unwrap_err().contains(key));
            changed.remove(key);
            assert!(compare(&pinned, &changed).unwrap_err().contains(key));
            changed.insert("new:function".into(), "new signature".into());
            assert!(compare(&pinned, &changed).is_err());
        }
        let mut added = current.clone();
        added.insert("new:function".into(), "new signature".into());
        let pins = fs::read_to_string(root.join("tests/data/plain_api.txt")).unwrap();
        compare(&pins, &added).unwrap();
        assert!(compare("# empty", &current).is_err());
    }

    #[test]
    fn given_scope_table_when_compared_then_every_public_function_is_classified() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let table = fs::read_to_string(root.join("docs/uncertainty-scope.md")).unwrap();
        for key in signatures(root).keys().filter_map(|s| s.strip_prefix("rust:")) {
            let marker = format!("| `{key}` |");
            let row = table.lines().find(|s| s.starts_with(&marker))
                .unwrap_or_else(|| panic!("missing scope row for {key}"));
            let fields: Vec<_> = row.split('|').map(str::trim).collect();
            let classification = fields.get(2).unwrap();
            assert!(*classification == "in scope" || classification.starts_with("out: "), "{key}: missing scope or reason");
            assert!(fields.get(3).is_some_and(|s| !s.is_empty()), "{key}: missing limits/reason");
            assert!(fields.get(4).is_some_and(|s| !s.is_empty()), "{key}: missing seams/reason");
        }
    }
}
