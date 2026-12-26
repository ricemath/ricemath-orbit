//! Native replay of every fixture row through `call`; the output is the reference for the
//! WebAssembly replay (`wasm/tests/replay.mjs`) and for the other language replays.
//!
//! One `R` line for each row, fields separated by a tab: `R`, type (`f64` or `f32`), function
//! number, case (file and line), arguments and results as 16 hex digits of `to_bits` joined by
//! commas (`-` for none), status, and the detail field (the name of the failed input) or `-`.
//! The last line is `END <count>`. A row that gives the wrong kind of outcome, or a `BadCall`,
//! is a failure: a message on stderr and exit code 1.
use core::ffi::c_char;
use core::fmt::Write as _;
use ricemath_orbit_wasm::{EXTRA_FUNCTION_NAMES, FUNCTION_NAMES, Fault, TEXT_FUNCTION_NAMES, call};
use std::io::{self, Write as _};
use std::process::ExitCode;

/// Fixture files by name, and the type of the file.
#[rustfmt::skip]
const FILES: [(&str, &str, bool); 24] = [
    ("values", include_str!("../../tests/fixtures/values.tsv"), false),
    ("values_f32", include_str!("../../tests/fixtures/values_f32.tsv"), true),
    ("conic_point", include_str!("../../tests/data/conic_point.tsv"), false),
    ("conic_point_f32", include_str!("../../tests/data/conic_point_f32.tsv"), true),
    ("delaunay", include_str!("../../tests/data/delaunay.tsv"), false),
    ("delaunay_f32", include_str!("../../tests/data/delaunay_f32.tsv"), true),
    ("equinoctial_longitude", include_str!("../../tests/data/equinoctial_longitude.tsv"), false),
    ("equinoctial_longitude_f32", include_str!("../../tests/data/equinoctial_longitude_f32.tsv"), true),
    ("j2_periods", include_str!("../../tests/data/j2_periods.tsv"), false),
    ("j2_periods_f32", include_str!("../../tests/data/j2_periods_f32.tsv"), true),
    ("j2_propagation", include_str!("../../tests/data/j2_propagation.tsv"), false),
    ("j2_propagation_f32", include_str!("../../tests/data/j2_propagation_f32.tsv"), true),
    ("lambert_bounds", include_str!("../../tests/data/lambert_bounds.tsv"), false),
    ("lambert_bounds_f32", include_str!("../../tests/data/lambert_bounds_f32.tsv"), true),
    ("lambert_multi", include_str!("../../tests/data/lambert_multi.tsv"), false),
    ("lambert_multi_f32", include_str!("../../tests/data/lambert_multi_f32.tsv"), true),
    ("lambert_izzo", include_str!("../../tests/data/lambert_izzo.tsv"), false),
    ("lambert_izzo_f32", include_str!("../../tests/data/lambert_izzo.tsv"), true),
    ("phasing", include_str!("../../tests/data/phasing.tsv"), false),
    ("phasing_f32", include_str!("../../tests/data/phasing_f32.tsv"), true),
    ("time_of_flight", include_str!("../../tests/data/time_of_flight.tsv"), false),
    ("time_of_flight_f32", include_str!("../../tests/data/time_of_flight_f32.tsv"), true),
    ("relative", include_str!("../../tests/data/relative.tsv"), false),
    ("relative_f32", include_str!("../../tests/data/relative.tsv"), true),
];

fn hex(values: &[f64]) -> String {
    if values.is_empty() {
        return "-".to_owned();
    }
    let parts: Vec<String> = values
        .iter()
        .map(|v| format!("{:016x}", v.to_bits()))
        .collect();
    parts.join(",")
}

/// The numbers of one cell: a direction word, or numbers separated by commas.
fn cell_values(cell: &str) -> Result<Vec<f64>, String> {
    match cell {
        "prograde" => Ok(vec![0.0]),
        "retrograde" => Ok(vec![1.0]),
        _ => cell
            .split(',')
            .map(|t| {
                t.parse::<f64>()
                    .map_err(|_| format!("bad argument {cell:?}"))
            })
            .collect(),
    }
}

fn text_of(field: &[c_char]) -> String {
    let bytes: Vec<u8> = field
        .iter()
        .map(|c| c.to_ne_bytes())
        .map(|[b]| b)
        .take_while(|&b| b != 0)
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

fn validate(
    outcome: Result<(), Fault>,
    expected: &str,
    case: &str,
) -> Result<(i32, String), String> {
    match outcome {
        Err(Fault::Sgp4(code, reason)) => Err(format!("{case}: Sgp4 {code}: {reason}")),
        Err(Fault::Named(code, field, reason)) => {
            Err(format!("{case}: Named {code} {field}: {reason}"))
        }
        Ok(()) if expected == "-" => Ok((0, "-".to_owned())),
        Ok(()) => Err(format!("{case}: expected {expected}, got Ok")),
        Err(Fault::BadCall(reason)) => Err(format!("{case}: BadCall: {reason}")),
        Err(Fault::Core(fault)) => {
            let d = fault.detail();
            let field = text_of(&d.field);
            let kind = d.code & 0xFF;
            // Some files give the bare name of the input; `NoValue` is the other error.
            let good = if expected == "NoValue" || expected == "!" {
                kind == 2
            } else {
                kind == 1 && field == expected.strip_prefix("InvalidInput:").unwrap_or(expected)
            };
            if !good {
                return Err(format!(
                    "{case}: expected {expected}, got status {} {field}",
                    d.code
                ));
            }
            Ok((
                d.code,
                if field.is_empty() {
                    "-".to_owned()
                } else {
                    field
                },
            ))
        }
    }
}

// Vector helpers have no oracle table; derive their probes from a valid state fixture.
fn vector_rows(args: &[f64], f32_form: bool, out: &mut String) -> Result<usize, String> {
    let ty = if f32_form { "f32" } else { "f64" };
    for (number, count) in [(49, 6), (50, 6), (51, 4), (52, 6), (53, 6), (54, 3)] {
        let input = args.get(..count).ok_or("short vector probe")?;
        let mut result = Vec::new();
        let outcome = if f32_form {
            call::<f32>(number, input, &mut result)
        } else {
            call::<f64>(number, input, &mut result)
        };
        validate(outcome, "-", "vector probe")?;
        writeln!(
            out,
            "R\t{ty}\t{number}\tvector_{ty}:{number}\t{}\t{}\t0\t-",
            hex(input),
            hex(&result)
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(6)
}

/// The number of a function in the module, from its name.
fn function_number(function: &str) -> Option<u32> {
    FUNCTION_NAMES
        .iter()
        .position(|f| f.to_bytes() == function.as_bytes())
        .or_else(|| {
            EXTRA_FUNCTION_NAMES
                .iter()
                .position(|f| f.to_bytes() == function.as_bytes())
                .map(|p| FUNCTION_NAMES.len() + TEXT_FUNCTION_NAMES.len() + p)
        })
        .and_then(|p| u32::try_from(p).ok())
}

/// The argument values of one row, in the order that the module takes them.
fn row_arguments(
    function: &str,
    cells: &[&str],
    columns: &[&str],
    (first, error_at): (usize, usize),
    variant_at: Option<usize>,
) -> Result<Vec<f64>, String> {
    let mut args = Vec::new();
    let no_tof = matches!(function, "lambert_min_energy" | "lambert_parabolic_time");
    for (column, cell) in cells
        .iter()
        .zip(columns)
        .skip(first)
        .take(error_at - first)
        .map(|(c, n)| (n, c))
    {
        // These two functions take no time of flight: the column is a placeholder.
        if *cell != "-" && !(no_tof && *column == "tof") {
            args.extend(cell_values(cell)?);
        }
    }
    // The plain Lambert rows give the direction as the option of the variant.
    let option = variant_at
        .and_then(|v| cells.get(v))
        .and_then(|v| v.split_once('/'))
        .map(|p| p.0);
    if let (Some(option), "lambert") = (option, function) {
        args.extend(cell_values(option)?);
    }
    // The oracle files give `n, t, r0, v0`; the module takes `r0, v0, n, t`.
    if matches!(function, "cw_propagate" | "cw_two_impulse") && args.len() == 8 {
        args.rotate_left(2);
    }
    Ok(args)
}

/// Replays one file; appends the `R` lines to `out`; returns the row count.
fn replay(name: &str, text: &str, f32_form: bool, out: &mut String) -> Result<usize, String> {
    let header = text
        .lines()
        .rfind(|l| l.strip_prefix("# ").unwrap_or(l).starts_with("function\t"))
        .ok_or(format!("{name}: no header"))?;
    let header = header.strip_prefix("# ").unwrap_or(header);
    let columns: Vec<&str> = header.split('\t').collect();
    let error_at = columns
        .iter()
        .position(|c| *c == "error")
        .ok_or(format!("{name}: no error column"))?;
    let variant_at = columns.iter().position(|c| *c == "variant");
    let first = variant_at.map_or(1, |v| v + 1);
    let mut rows = 0;
    let (mut result, mut vectors) = (Vec::new(), false);
    for (n, line) in text.lines().enumerate() {
        if line.is_empty() || line.starts_with('#') || line.starts_with("function\t") {
            continue;
        }
        let cells: Vec<&str> = line.split('\t').collect();
        let case = format!("{name}:{}", n + 1);
        let function = cells.first().ok_or(format!("{case}: empty row"))?;
        let number =
            function_number(function).ok_or(format!("{case}: unknown function {function}"))?;
        let mut args = row_arguments(function, &cells, &columns, (first, error_at), variant_at)
            .map_err(|e| format!("{case}: {e}"))?;
        // A row may pad its argument columns after the last real argument: use the longest
        // prefix that has the count of the function.
        let mut used = args.len();
        let outcome = loop {
            let prefix = args.get(..used).unwrap_or_default();
            let outcome = if f32_form {
                call::<f32>(number, prefix, &mut result)
            } else {
                call::<f64>(number, prefix, &mut result)
            };
            match outcome {
                Err(Fault::BadCall("wrong argument count")) if used > 0 => used -= 1,
                other => break other,
            }
        };
        args.truncate(used);
        let expected = cells.get(error_at).ok_or(format!("{case}: short row"))?;
        let (status, detail) = validate(outcome, expected, &case)?;
        if status != 0 {
            result.clear();
        }
        let ty = if f32_form { "f32" } else { "f64" };
        writeln!(
            out,
            "R\t{ty}\t{number}\t{case}\t{}\t{}\t{status}\t{detail}",
            hex(&args),
            hex(&result)
        )
        .map_err(|e| e.to_string())?;
        rows += 1;
        if !vectors && *function == "propagate" && status == 0 {
            rows += vector_rows(&args, f32_form, out)?;
            vectors = true;
        }
    }
    Ok(rows)
}

fn main() -> ExitCode {
    let mut out = String::new();
    let mut total = 0;
    for (name, text, f32_form) in FILES {
        match replay(name, text, f32_form, &mut out) {
            Ok(rows) => total += rows,
            Err(message) => {
                let _ = writeln!(io::stderr().lock(), "fixture_results: {message}");
                return ExitCode::FAILURE;
            }
        }
    }
    if writeln!(io::stdout().lock(), "{out}END {total}").is_err() {
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
