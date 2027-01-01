//! Batch bindings keep scalar-only generators and documented SIMD decisions consistent.
use std::process::Command;

#[test]
fn r_scalar_generator_accepts_batch_header() {
    let result = Command::new("python3")
        .args(["-I", "r/data-raw/gen_wrappers.py", "--check"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run R wrapper generator");
    assert!(
        result.status.success(),
        "{}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[test]
fn benchmark_page_explains_each_batch_simd_decision() {
    let page = include_str!("../docs/benchmarks.md");
    for (name, decision) in [
        ("eccentric_from_mean", "No:"),
        ("true_from_mean", "No:"),
        ("stumpff_c2", "No:"),
        ("cr3bp_angular_rate", "Yes:"),
    ] {
        let row = page
            .lines()
            .find(|line| line.starts_with(&format!("| `{name}` / `{name}_batch` |")))
            .expect("batch choice and SIMD decision");
        let cells: Vec<_> = row.split('|').map(str::trim).collect();
        assert!(!cells[2].is_empty(), "batch choice reason for {name}");
        assert!(cells[3].starts_with(decision), "SIMD decision for {name}");
        assert!(cells[3].len() > decision.len(), "SIMD reason for {name}");
    }
    assert!(page.contains("no batch or SIMD speedup has been measured here"));
}
