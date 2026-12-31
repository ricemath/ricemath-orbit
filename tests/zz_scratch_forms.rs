use ricemath_orbit::kepler::{eccentric_from_mean, eccentric_from_mean_f32, eccentric_from_mean_ratio};
#[test]
fn scratch() {
    println!("F64 {:?}", eccentric_from_mean(1.0_f64, 0.5));
    println!("F32 {:?}", eccentric_from_mean_f32(1.0_f32, 0.5_f32));
    println!("RATIO {:?}", eccentric_from_mean_ratio((1_i64, 1_i64), (1_i64, 2_i64)));
}
