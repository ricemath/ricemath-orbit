//! The examples of docs/guide/numbers-with-an-uncertainty.md run here, and their output must equal
//! the output printed on the page.

use ricemath_orbit::kepler::{true_from_mean, true_from_mean_u};
use ricemath_orbit::uncertain::Measured;

const PAGE: &str = include_str!("../docs/guide/numbers-with-an-uncertainty.md");

/// Returns the body of the fenced block that follows `marker` on the page.
fn block_after(marker: &str) -> Result<&'static str, String> {
    let (_, tail) = PAGE
        .split_once(marker)
        .ok_or_else(|| format!("missing marker: {marker}"))?;
    let (_, tail) = tail.split_once("```text\n").ok_or("missing output block")?;
    let (body, _) = tail.split_once("```").ok_or("unclosed output block")?;
    Ok(body)
}

#[test]
fn rust_plain_example_prints_what_the_page_shows() -> Result<(), String> {
    // Given the plain Rust example, when it runs, then it prints the output on the page.
    let nu = true_from_mean(1.0_f64, 0.1).map_err(|e| e.to_string())?;
    let out = format!("{nu:.6}\n");
    assert_eq!(out, block_after("<!-- output: rust plain -->")?);
    Ok(())
}

#[test]
fn rust_uncertain_example_prints_what_the_page_shows() -> Result<(), String> {
    // Given the uncertain Rust example, when it runs, then it prints the output on the page.
    let m = Measured::new(1.0_f64, 0.01).map_err(|e| e.to_string())?;
    let e = Measured::new(0.1_f64, 0.005).map_err(|e| e.to_string())?;
    let r = true_from_mean_u(m, e).map_err(|e| e.to_string())?;
    let out = format!("{:.6} +/- {:.6}\n", r.value, r.std_dev);
    assert_eq!(out, block_after("<!-- output: rust uncertain -->")?);
    // The value has the same bits as the plain result.
    let plain = true_from_mean(1.0_f64, 0.1).map_err(|e| e.to_string())?;
    assert_eq!(r.value.to_bits(), plain.to_bits());
    Ok(())
}

#[test]
fn near_limit_warning_is_shown_and_named() -> Result<(), String> {
    // Given an eccentricity within 2 std_dev of 1, when called, then the warning names the input.
    let m = Measured::new(1.0_f64, 0.01).map_err(|e| e.to_string())?;
    let e = Measured::new(0.99_f64, 0.01).map_err(|e| e.to_string())?;
    let r = true_from_mean_u(m, e).map_err(|e| e.to_string())?;
    let w = r.warning.ok_or("no warning")?;
    let line = format!("{:.6} +/- {:.6} (warning: {w})\n", r.value, r.std_dev);
    assert_eq!(w.input, "e");
    assert_eq!(block_after("<!-- output: rust warning -->")?, line);
    Ok(())
}

#[test]
fn page_orders_sections_and_links() {
    // Given the page, when read, then the second section is the unchanged plain call.
    let heads: Vec<&str> = PAGE.lines().filter(|l| l.starts_with("## ")).collect();
    assert_eq!(
        heads.get(1),
        Some(&"## Without uncertainty nothing changes")
    );
    assert!(include_str!("../docs/guide/index.md").contains("numbers-with-an-uncertainty.md"));
    assert!(include_str!("../docs/pages/functions.md").contains("numbers-with-an-uncertainty.md"));
}
