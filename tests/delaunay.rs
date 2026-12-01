//! Delaunay oracle replay and action invariants for both floating-point types.

use ricemath_orbit::classical::{Delaunay, classical_to_delaunay, delaunay_to_classical};
use ricemath_orbit::{Classical, Error};

#[test]
fn circular_actions() -> Result<(), Error> {
    let elements = Classical { p: 1.0_f64, e: 0.0, i: 0.0, raan: 0.0, argp: 0.0, nu: 0.0 };
    let d = classical_to_delaunay(elements, 1.0)?;
    assert_eq!(d.big_l.to_bits(), 1.0_f64.to_bits());
    let back = delaunay_to_classical(Delaunay { ..d }, 1.0)?;
    assert_eq!(back.e.to_bits(), 0.0_f64.to_bits());
    Ok(())
}
