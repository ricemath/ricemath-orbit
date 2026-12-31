//! Batch calls preserve the scalar definition and isolate row failures.
use ricemath_orbit::{Error, batch::*};

type Binary = fn(&[f64], &[f64], &mut [f64]) -> Result<(), BatchError>;
type Scalar = fn(f64, f64) -> Result<f64, Error>;

fn binaries() -> [(Binary, Scalar); 3] {
    [
        (
            eccentric_from_mean_batch,
            ricemath_orbit::eccentric_from_mean,
        ),
        (true_from_mean_batch, ricemath_orbit::true_from_mean),
        (
            cr3bp_angular_rate_batch,
            ricemath_orbit::three_body::cr3bp_angular_rate,
        ),
    ]
}

#[test]
fn scalar_bits_all_lengths() -> Result<(), Box<dyn core::error::Error>> {
    for n in [0, 1, 63, 64, 65, 200] {
        let a: Vec<f64> = (0..n).map(|i| 0.25 + f64::from(i) / 256.0).collect();
        let b = vec![0.4; a.len()];
        let mut out = vec![0.0; a.len()];
        for (batch, scalar) in binaries() {
            batch(&a, &b, &mut out)?;
            for ((&x, &y), &actual) in a.iter().zip(&b).zip(&out) {
                assert_eq!(actual.to_bits(), scalar(x, y)?.to_bits());
            }
        }
        stumpff_c2_batch(&a, &mut out)?;
        for (&x, &actual) in a.iter().zip(&out) {
            assert_eq!(actual.to_bits(), ricemath_orbit::stumpff_c2(x)?.to_bits());
        }
    }
    Ok(())
}

#[test]
fn failures_are_local_and_first_error_is_returned() -> Result<(), Error> {
    for (batch, scalar) in binaries() {
        for bad in [f64::NAN, f64::INFINITY, -1.0] {
            let a = [0.25; 65];
            let mut b = [0.4; 65];
            b[32] = bad;
            let mut out = [0.0; 65];
            let expected = scalar(a[32], bad).err();
            let result = batch(&a, &b, &mut out);
            assert_eq!(
                result.err(),
                expected.map(|error| BatchError::Element { index: 32, error })
            );
            for (i, ((&x, &y), &actual)) in a.iter().zip(&b).zip(&out).enumerate() {
                if i == 32 {
                    assert!(actual.is_nan());
                } else {
                    assert_eq!(actual.to_bits(), scalar(x, y)?.to_bits());
                }
            }
        }
        let mut out = [0.0; 3];
        let first = scalar(0.25, f64::NAN).err();
        assert_eq!(
            batch(&[0.25; 3], &[f64::NAN, 0.4, f64::INFINITY], &mut out).err(),
            first.map(|error| BatchError::Element { index: 0, error })
        );
        assert!(out[0].is_nan() && out[2].is_nan());
        assert_eq!(out[1].to_bits(), scalar(0.25, 0.4)?.to_bits());
    }
    for bad in [f64::NAN, f64::INFINITY, -1e300] {
        let mut out = [0.0; 65];
        let mut a = [0.25; 65];
        a[32] = bad;
        assert_eq!(
            stumpff_c2_batch(&a, &mut out).err(),
            ricemath_orbit::stumpff_c2(bad)
                .err()
                .map(|error| BatchError::Element { index: 32, error })
        );
        for (&x, &actual) in a.iter().zip(&out) {
            match ricemath_orbit::stumpff_c2(x) {
                Ok(value) => assert_eq!(value.to_bits(), actual.to_bits()),
                Err(_) => assert!(actual.is_nan()),
            }
        }
    }
    Ok(())
}

#[test]
fn each_length_error_leaves_output_untouched() {
    for (batch, _) in binaries() {
        for (a, b, out_len) in [(1, 2, 2), (2, 1, 2), (2, 2, 1), (0, 0, 1), (1, 1, 0)] {
            let mut out = vec![42.0_f64; out_len];
            assert!(matches!(
                batch(&vec![0.25; a], &vec![0.4; b], &mut out),
                Err(BatchError::Length { .. })
            ));
            assert!(out.iter().all(|x| x.to_bits() == 42.0_f64.to_bits()));
        }
    }
    for (a, out_len) in [(1, 2), (2, 1), (0, 1), (1, 0)] {
        let mut out = vec![42.0_f64; out_len];
        assert!(matches!(
            stumpff_c2_batch(&vec![0.25; a], &mut out),
            Err(BatchError::Length { .. })
        ));
        assert!(out.iter().all(|x| x.to_bits() == 42.0_f64.to_bits()));
    }
}

/// Given the implemented batch inventory, when the benchmark page is read,
/// then every call has its selection reason and an explicit SIMD decision.
#[test]
fn benchmark_page_covers_each_batch_decision() {
    let page = include_str!("../docs/benchmarks.md");
    let source = include_str!("../src/batch.rs");
    let mut count = 0;
    for line in source.lines() {
        let Some(signature) = line.strip_prefix("pub fn ") else {
            continue;
        };
        let name = signature.split('(').next().unwrap();
        let scalar = name.strip_suffix("_batch").unwrap();
        let prefix = format!("| `{scalar}` / `{name}` |");
        let row = page
            .lines()
            .find(|row| row.starts_with(&prefix))
            .unwrap_or_else(|| panic!("missing benchmark decision: {name}"));
        let cells: Vec<_> = row.split('|').map(str::trim).collect();
        assert_eq!(cells.len(), 5, "selection reason and SIMD decision: {row}");
        assert!(!cells[2].is_empty(), "missing selection reason: {name}");
        let decision = if scalar == "cr3bp_angular_rate" {
            "Yes: "
        } else {
            "No: "
        };
        let reason = cells[3]
            .strip_prefix(decision)
            .unwrap_or_else(|| panic!("incorrect SIMD decision: {name}"));
        assert!(!reason.is_empty(), "missing SIMD reason: {name}");
        count += 1;
    }
    assert_eq!(count, 4);
}
