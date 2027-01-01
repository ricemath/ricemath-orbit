//! Plain API compatibility pins, not an independent accuracy oracle.
//
//! Regenerate deliberately: `bash tools/oracle/gen_plain_api.sh`.
//! The generator compiles this file as a standalone program; tests only read data.
//! Keys are stable: new functions are allowed; removing or changing a pinned row fails.
//
// Functions that have no pin row: they came after the pins and their bits are not stored here.
// not here: constant_acceleration_time: added after the pin file; the edge test is tests/edge_inputs.rs
// not here: cr3bp_acceleration: added after the pin file; the edge test is tests/edge_inputs.rs
// not here: cr3bp_angular_rate: added after the pin file; the edge test is tests/edge_inputs.rs
// not here: cr3bp_from_si: added after the pin file; the edge test is tests/edge_inputs.rs
// not here: cr3bp_mass_ratio: added after the pin file; the edge test is tests/edge_inputs.rs
// not here: cr3bp_time_from_si: added after the pin file; the edge test is tests/edge_inputs.rs
// not here: cr3bp_time_to_si: added after the pin file; the edge test is tests/edge_inputs.rs
// not here: cr3bp_to_si: added after the pin file; the edge test is tests/edge_inputs.rs
// not here: cw_propagate: added after the pin file; the edge test is tests/edge_inputs.rs
// not here: cw_state_transition: added after the pin file; the edge test is tests/edge_inputs.rs
// not here: cw_two_impulse: added after the pin file; the edge test is tests/edge_inputs.rs
// not here: edelbaum_delta_v: added after the pin file; the edge test is tests/edge_inputs.rs
// not here: edelbaum_start_yaw: added after the pin file; the edge test is tests/edge_inputs.rs
// not here: error_kind: added after the pin file; the edge test is tests/edge_inputs.rs
// not here: error_kind_name: added after the pin file; the edge test is tests/edge_inputs.rs
// not here: ground_track_shift: added after the pin file; the edge test is tests/edge_inputs.rs
// not here: hill_drift_per_orbit: added after the pin file; the edge test is tests/edge_inputs.rs
// not here: hill_drift_rate: added after the pin file; the edge test is tests/edge_inputs.rs
// not here: jacobi_constant: added after the pin file; the edge test is tests/edge_inputs.rs
// not here: lagrange_points: added after the pin file; the edge test is tests/edge_inputs.rs
// not here: note_text: added after the pin file; the edge test is tests/edge_inputs.rs
// not here: oberth_excess_speed: added after the pin file; the edge test is tests/edge_inputs.rs
// not here: propagate_covariance: added after the pin file; the edge test is tests/edge_inputs.rs
// not here: propagate_covariance_with_noise: added after the pin file; the edge test is tests/edge_inputs.rs
// not here: repeat_ground_track_semi_major_axis: added after the pin file; the edge test is tests/edge_inputs.rs
// not here: state_transition_matrix: added after the pin file; the edge test is tests/edge_inputs.rs
// not here: version: added after the pin file; the edge test is tests/edge_inputs.rs

use ricemath_orbit::{Float, classical, equinoctial, j2, kepler, maneuver, propagate};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

type Rows = BTreeMap<String, String>;

fn insert(rows: &mut Rows, key: String, value: String) {
    assert!(!rows.contains_key(&key), "duplicate {key}");
    rows.insert(key, value);
}

fn rust_signatures(module: &str, source: &str) -> Rows {
    let mut rows = Rows::new();
    for (offset, _) in source.match_indices("\npub fn ") {
        let rest = source.get(offset + 1..).unwrap();
        let signature = rest.split('{').next().unwrap();
        let name = signature
            .strip_prefix("pub fn ")
            .unwrap()
            .split(['<', '('])
            .next()
            .unwrap();
        insert(
            &mut rows,
            format!("rust:{module}::{name}"),
            signature.split_whitespace().collect::<Vec<_>>().join(" "),
        );
    }
    rows
}

/// Resolve public modules, including explicit paths relative to src/lib.rs.
fn module_paths(lib: &str) -> Vec<(String, String)> {
    let mut paths = Vec::new();
    let mut declared_path = None;
    for line in lib.lines() {
        if let Some(path) = line
            .strip_prefix("#[path = \"")
            .and_then(|s| s.strip_suffix("\"]"))
        {
            declared_path = Some(path.to_owned());
        } else if let Some(module) = line.strip_prefix("pub mod ") {
            let module = module.trim_end_matches(';');
            let path = declared_path
                .take()
                .unwrap_or_else(|| format!("{module}.rs"));
            paths.push((module.to_owned(), path));
        } else if !line.starts_with("#[") {
            declared_path = None;
        }
    }
    paths
}

fn signatures(root: &Path) -> Rows {
    let mut rows = Rows::new();
    let lib = fs::read_to_string(root.join("src/lib.rs")).unwrap();
    rows.extend(rust_signatures("lib", &lib));
    for (module, path) in module_paths(&lib) {
        let path = root.join("src").join(path);
        let source =
            fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        rows.extend(rust_signatures(&module, &source));
    }
    let source = fs::read_to_string(root.join("src/float.rs")).unwrap();
    for line in source.split("macro_rules!").next().unwrap().lines() {
        if let Some(signature) = line.trim().strip_prefix("fn ") {
            let name = signature.split('(').next().unwrap();
            insert(
                &mut rows,
                format!("rust:Float::{name}"),
                format!(
                    "fn {}",
                    signature.split_whitespace().collect::<Vec<_>>().join(" ")
                ),
            );
        }
    }
    let header = fs::read_to_string(root.join("capi/include/ricemath_orbit.h")).unwrap();
    for line in header
        .lines()
        .filter(|s| s.contains("rm_orbit_") && s.ends_with(");"))
    {
        let name = line
            .split('(')
            .next()
            .unwrap()
            .split_whitespace()
            .last()
            .unwrap()
            .trim_start_matches('*');
        insert(
            &mut rows,
            format!("c:{name}"),
            line.split_whitespace().collect::<Vec<_>>().join(" "),
        );
    }
    rows
}

trait PinValue {
    fn pin_value(self) -> String;
}

impl PinValue for f64 {
    fn pin_value(self) -> String {
        format!("{:016x}", self.to_bits())
    }
}
impl PinValue for f32 {
    fn pin_value(self) -> String {
        format!("{:08x}", self.to_bits())
    }
}
impl PinValue for bool {
    fn pin_value(self) -> String {
        self.to_string()
    }
}

fn sample<T: Copy, R: PinValue>(
    rows: &mut Rows,
    name: &str,
    width: &str,
    points: [T; 3],
    call: impl Fn(T) -> Result<R, ricemath_orbit::Error>,
) {
    let values = points.map(|x| {
        call(x)
            .unwrap_or_else(|error| panic!("{name}:{width}: {error}"))
            .pin_value()
    });
    insert(rows, format!("bits:{name}:{width}"), values.join(","));
}

macro_rules! pin {
    ($rows:ident, $name:expr, $x:ident, $call:expr) => {
        sample($rows, $name, "f64", [0.25_f64, 0.5, 0.75], |$x| $call);
        sample($rows, $name, "f32", [0.25_f32, 0.5, 0.75], |$x| $call);
    };
}

fn results(rows: &mut Rows) {
    scalar_results_0(rows);
    scalar_results_1(rows);
    scalar_results_2(rows);
    float_results(rows);
    record_results(rows);
}

fn scalar_results_0(rows: &mut Rows) {
    // Three distinct, exactly representable interior inputs in both precisions.
    pin!(
        rows,
        "true_from_eccentric",
        x,
        ricemath_orbit::true_from_eccentric(x, 0.4)
    );
    pin!(
        rows,
        "eccentric_from_true",
        x,
        ricemath_orbit::eccentric_from_true(x, 0.4)
    );
    pin!(
        rows,
        "mean_from_eccentric",
        x,
        ricemath_orbit::mean_from_eccentric(x, 0.4)
    );
    pin!(
        rows,
        "true_from_hyperbolic",
        x,
        ricemath_orbit::true_from_hyperbolic(x, 1.5)
    );
    pin!(
        rows,
        "hyperbolic_from_true",
        x,
        ricemath_orbit::hyperbolic_from_true(x, 1.5)
    );
    pin!(
        rows,
        "mean_from_hyperbolic",
        x,
        ricemath_orbit::mean_from_hyperbolic(x, 1.5)
    );
    pin!(
        rows,
        "eccentric_from_mean",
        x,
        kepler::eccentric_from_mean(x, 0.4)
    );
    pin!(
        rows,
        "hyperbolic_from_mean",
        x,
        kepler::hyperbolic_from_mean(x, 1.5)
    );
    pin!(
        rows,
        "true_from_parabolic_mean",
        x,
        kepler::true_from_parabolic_mean(x)
    );
    pin!(
        rows,
        "parabolic_mean_from_true",
        x,
        kepler::parabolic_mean_from_true(x)
    );
    pin!(rows, "true_from_mean", x, kepler::true_from_mean(x, 0.4));
    pin!(
        rows,
        "time_of_flight",
        x,
        kepler::time_of_flight(2.0, 0.4, 0.1, x, 1.0)
    );
}

fn scalar_results_1(rows: &mut Rows) {
    pin!(
        rows,
        "true_at_time",
        x,
        kepler::true_at_time(2.0, 0.4, 0.1, x, 1.0)
    );
    pin!(rows, "stumpff_c2", x, ricemath_orbit::stumpff_c2(x));
    pin!(rows, "stumpff_c3", x, ricemath_orbit::stumpff_c3(x));
    pin!(
        rows,
        "universal_anomaly",
        x,
        propagate::universal_anomaly(2.0, 0.1, 0.4, x, 1.0)
    );
    pin!(
        rows,
        "flight_path_angle",
        x,
        classical::flight_path_angle(0.4, x)
    );
    pin!(
        rows,
        "radius_at_true",
        x,
        classical::radius_at_true(2.0, 0.4, x)
    );
    pin!(
        rows,
        "speed_at_true",
        x,
        classical::speed_at_true(2.0, 0.4, x, 1.0)
    );
    pin!(
        rows,
        "true_at_radius",
        x,
        classical::true_at_radius(2.0, 0.4, 1.5 + x)
    );
    pin!(
        rows,
        "mean_longitude_from_true",
        x,
        equinoctial::mean_longitude_from_true(0.3, 0.1, x)
    );
    pin!(
        rows,
        "eccentric_longitude_from_mean",
        x,
        equinoctial::eccentric_longitude_from_mean(0.3, 0.1, x)
    );
    pin!(
        rows,
        "true_longitude_from_mean",
        x,
        equinoctial::true_longitude_from_mean(0.3, 0.1, x)
    );
    pin!(rows, "plane_change", x, maneuver::plane_change(2.0, x));
}

fn scalar_results_2(rows: &mut Rows) {
    pin!(
        rows,
        "combined_plane_change",
        x,
        maneuver::combined_plane_change(2.0, 3.0, x)
    );
    pin!(
        rows,
        "departure_delta_v",
        x,
        maneuver::departure_delta_v(2.0, x, 1.0)
    );
    pin!(
        rows,
        "rendezvous_phase_angle",
        x,
        maneuver::rendezvous_phase_angle(2.0, 3.0 + x, 1.0)
    );
    pin!(
        rows,
        "sun_synchronous_inclination",
        x,
        j2::sun_synchronous_inclination(2.0, 0.1, 0.0001 * x, 1.0, 0.01, 1.0)
    );
    pin!(
        rows,
        "nodal_period",
        x,
        j2::nodal_period(2.0, 0.1, x, 1.0, 0.01, 1.0)
    );
    pin!(
        rows,
        "apsidal_period",
        x,
        j2::apsidal_period(2.0, 0.1, x, 1.0, 0.01, 1.0)
    );
    pin!(
        rows,
        "sun_synchronous_semi_major_axis",
        x,
        j2::sun_synchronous_semi_major_axis(0.1, 2.0, 0.0001 * x, 1.0, 0.01, 1.0)
    );
    pin!(
        rows,
        "dot",
        x,
        Ok::<_, ricemath_orbit::Error>(ricemath_orbit::vector::dot([x, 1.0, 2.0], [3.0, 2.0, 1.0]))
    );
    pin!(
        rows,
        "norm",
        x,
        Ok::<_, ricemath_orbit::Error>(ricemath_orbit::vector::norm([x, 1.0, 2.0]))
    );
    pin!(
        rows,
        "lambert_parabolic_time",
        x,
        ricemath_orbit::lambert::lambert_parabolic_time(
            [1.0, 0.0, 0.0],
            [x, 1.0, 0.0],
            1.0,
            ricemath_orbit::Direction::Prograde
        )
    );
}

fn record_results(rows: &mut Rows) {
    macro_rules! record {
        ($name:ident, $call:expr, $($field:ident),+) => {
            $(pin!(rows, concat!(stringify!($name), ".", stringify!($field)), x,
                $call(x).map(|record| record.$field));)+
        };
    }
    record!(
        hohmann,
        |x| maneuver::hohmann(2.0, 3.0 + x, 1.0),
        dv1,
        dv2,
        tof
    );
    record!(
        bielliptic,
        |x| maneuver::bielliptic(2.0, 5.0, 3.0 + x, 1.0),
        dv1,
        dv2,
        dv3,
        tof
    );
    record!(
        phasing,
        |x| maneuver::phasing(2.0, x, 2, 1.0),
        dv1,
        dv2,
        tof
    );
    record!(
        j2_rates,
        |x| j2::j2_rates(2.0, 0.1, x, 1.0, 0.01, 1.0),
        raan_dot,
        argp_dot,
        mean_anomaly_dot
    );
}

fn float_results(rows: &mut Rows) {
    macro_rules! number {
        ($name:ident $(, $other:expr)?) => {
            pin!(rows, concat!("Float::", stringify!($name)), x,
                Ok(Float::$name(x $(, $other)?)));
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
    number!(is_nan);
    number!(is_finite);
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
    writeln!(
        out,
        "# Generated by bash tools/oracle/gen_plain_api.sh; do not edit."
    )?;
    writeln!(
        out,
        "# Characterization only: libm-backed f32/f64, x = 0.25, 0.5, 0.75."
    )?;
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
        for line in pinned
            .lines()
            .filter(|s| !s.starts_with('#') && !s.is_empty())
        {
            let (key, want) = line.split_once('\t').ok_or("invalid pin row")?;
            if current.get(key).map(String::as_str) != Some(want) {
                return Err(format!(
                    "{key}: plain API changed or missing; expected {want}, got {:?}",
                    current.get(key)
                ));
            }
            count += 1;
        }
        if count == 0 {
            return Err("empty plain API snapshot".into());
        }
        Ok(())
    }

    #[test]
    fn given_module_paths_when_read_then_default_and_explicit_paths_are_kept() {
        let lib = "pub mod plain;\n#[path = \"generated/forms.rs\"]\n#[doc = \"forms\"]\npub mod forms;\npub mod next;\n#[path = \"private.rs\"]\nmod private;\npub mod last;\n";
        let paths = module_paths(lib);
        assert_eq!(
            paths,
            [
                ("plain".into(), "plain.rs".into()),
                ("forms".into(), "generated/forms.rs".into()),
                ("next".into(), "next.rs".into()),
                ("last".into(), "last.rs".into()),
            ]
        );
    }

    #[test]
    fn given_plain_calls_when_compared_then_signatures_and_bits_are_unchanged() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let pins = fs::read_to_string(root.join("tests/data/plain_api.txt")).unwrap();
        compare(&pins, &snapshot(root)).unwrap();
    }

    #[test]
    fn given_each_manifest_with_libm_when_read_then_the_version_is_exact() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let manifests = [
            "Cargo.toml",
            "capi/Cargo.toml",
            "wasm/Cargo.toml",
            "python/Cargo.toml",
        ];
        let mut found = 0;
        for name in manifests {
            let Ok(text) = fs::read_to_string(root.join(name)) else {
                continue;
            };
            for line in text.lines().filter(|l| l.trim_start().starts_with("libm")) {
                found += 1;
                assert!(
                    line.contains("\"=0.2.16\""),
                    "{name}: libm must be =0.2.16: {line}"
                );
                assert!(!line.contains("force-soft-floats"), "{name}: {line}");
            }
        }
        assert!(found > 0, "no libm line was read");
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
        for key in signatures(root)
            .keys()
            .filter_map(|s| s.strip_prefix("rust:"))
        {
            let marker = format!("| `{key}` |");
            let row = table
                .lines()
                .find(|s| s.starts_with(&marker))
                .unwrap_or_else(|| panic!("missing scope row for {key}"));
            let fields: Vec<_> = row.split('|').map(str::trim).collect();
            let classification = fields.get(2).unwrap();
            assert!(
                *classification == "in scope" || classification.starts_with("out: "),
                "{key}: missing scope or reason"
            );
            assert!(
                fields.get(3).is_some_and(|s| !s.is_empty()),
                "{key}: missing limits/reason"
            );
            assert!(
                fields.get(4).is_some_and(|s| !s.is_empty()),
                "{key}: missing seams/reason"
            );
        }
    }
}
