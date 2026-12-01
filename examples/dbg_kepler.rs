//! Debug.
fn main() {
    println!("{:?}", ricemath_orbit::kepler::eccentric_from_mean(1e-12_f64, 1e-6));
    println!("{:?}", ricemath_orbit::anomaly::mean_from_eccentric(1.000001e-12_f64, 1e-6));
    println!("{:?}", ricemath_orbit::anomaly::mean_from_eccentric(1e-6_f64, 1e-6));
}
