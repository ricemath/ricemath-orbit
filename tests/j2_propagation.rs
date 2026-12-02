//! Given elliptic mean elements, secular propagation meets oracle bounds and reversible limits.

use core::str::FromStr;
use ricemath_orbit::propagate::propagate_j2_secular;
use ricemath_orbit::{Classical, Error, Float, classical_to_state, propagate};

fn elements<T: Float>() -> Classical<T> {
    Classical {
        p: T::from(2), e: T::ONE / T::from(5), i: T::ONE,
        raan: T::ONE, argp: T::TWO, nu: T::ONE / T::TWO,
    }
}

#[test]
fn given_zero_time_when_propagated_then_elements_return() {
    let input = elements::<f64>();
    let out = propagate_j2_secular(input, 0.0, 1.0, 0.001, 1.0).unwrap();
    assert!((out.nu - input.nu).abs() <= 128.0 * f64::EPSILON);
}
