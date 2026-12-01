//! Proof that the replay helper rejects wrong results: a small relative error, a value for an
//! error row, a wrong input name, and the textbook Stumpff forms that cancel at a small argument.

mod common;

use ricemath_orbit::anomaly::mean_from_eccentric;
use ricemath_orbit::stumpff::{stumpff_c2, stumpff_c3};
use ricemath_orbit::{Error, Float};

#[test]
fn a_relative_error_of_1e_12_fails() {
    let r = common::replay::<f64, _>("mean_from_eccentric", |_, _, a| {
        mean_from_eccentric(a[0], a[1]).map(|m| m * (1.0 + 1e-12))
    });
    assert!(r.is_err_and(|e| e.contains("failed rows")));
}

#[test]
fn a_value_for_an_error_row_fails() {
    let r = common::replay::<f64, _>("stumpff_c3", |_, _, a| Ok(stumpff_c3(a[0]).unwrap_or(1.0)));
    assert!(r.is_err_and(|e| e.contains("expected")));
}

#[test]
fn a_wrong_input_name_fails() {
    let r = common::replay::<f32, _>("mean_from_eccentric", |_, _, a| {
        mean_from_eccentric(a[0], a[1]).map_err(|_| Error::InvalidInput {
            name: "x",
            reason: "test",
        })
    });
    assert!(r.is_err_and(|e| e.contains("InvalidInput")));
}

/// The textbook form `(1 - cos s) / psi` of `c2` cancels at a small `psi`: it fails, in f64 and
/// in f32.
#[test]
fn the_textbook_stumpff_c2_form_fails() {
    for_type::<f64>();
    for_type::<f32>();
}

fn for_type<T: Float + core::str::FromStr>() {
    let r = common::replay::<T, _>("stumpff_c2", |_, _, a| {
        let &[psi] = a else {
            return Err(Error::NoValue {
                reason: "one argument",
            });
        };
        let c2 = stumpff_c2(psi)?;
        if psi > T::ZERO {
            Ok((T::ONE - psi.sqrt().cos()) / psi)
        } else {
            Ok(c2)
        }
    });
    assert!(r.is_err_and(|e| e.contains("route O")));
}

/// The textbook form `(s - sin s) / (psi s)` of `c3` cancels at a small `psi`: it fails.
#[test]
fn the_textbook_stumpff_form_fails() {
    let r = common::replay::<f64, _>("stumpff_c3", |_, _, a| {
        let psi = a[0];
        let c3 = stumpff_c3(psi)?;
        if psi > 0.0 {
            let s = Float::sqrt(psi);
            Ok((s - Float::sin(s)) / (psi * s))
        } else {
            Ok(c3)
        }
    });
    assert!(r.is_err_and(|e| e.contains("route O")));
}
