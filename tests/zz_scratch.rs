//! scratch
use ricemath_orbit::*;
#[test]
fn scratch() {
    let s = State { r: [6e307_f64, 6e307, 6e307], v: [0.5, 0.5, 0.5] };
    let mut dt = 1e306_f64;
    for _ in 0..40 {
        println!("{dt:e} {:?}", propagate(s, dt, 1e-10));
        dt *= 1.5;
    }
}
