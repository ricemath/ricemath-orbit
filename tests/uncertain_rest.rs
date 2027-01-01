// Written by tools/gen_uncertain_rest.py from tools/uncertain_rest.tsv. Do not edit.
//! Monte Carlo test with a fixed seed for each generated form.
use ricemath_orbit::uncertain::Measured;

struct Random(u64);
impl Random {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        f64::from(u32::try_from((z ^ (z >> 31)) >> 32).unwrap()) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (1.0 - self.unit(), self.unit());
        libm::sqrt(-2.0 * libm::log(a)) * libm::cos(core::f64::consts::TAU * b)
    }
}

/// Compares each standard deviation with the spread of 4000 samples; 5 % is more than
/// four times the error of the sample.
fn check<const N: usize, const M: usize>(
    name: &str,
    x: [f64; N],
    u: [f64; N],
    f: impl Fn(&[f64; N]) -> [f64; M],
    got: [(f64, f64); M],
) {
    let mut random = Random(20_261_226);
    let centre = f(&x);
    let (mut sum, mut square) = ([0.0; M], [0.0; M]);
    let n = 4000.0;
    for _ in 0..4000 {
        let mut y = x;
        for (a, s) in y.iter_mut().zip(&u) {
            *a += s * random.normal();
        }
        for (j, v) in f(&y).iter().enumerate() {
            let d = v - centre[j];
            sum[j] += d;
            square[j] += d * d;
        }
    }
    for j in 0..M {
        let spread = libm::sqrt((square[j] - sum[j] * sum[j] / n) / (n - 1.0));
        assert_eq!(got[j].0.to_bits(), centre[j].to_bits(), "{name}: value {j}");
        let off = (got[j].1 - spread).abs();
        assert!(
            off <= 0.05 * spread + 1e-300,
            "{name}: result {j}: {} and {spread}",
            got[j].1
        );
    }
}

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

#[test]
fn edelbaum_delta_v_u_agrees_with_monte_carlo() {
    let r = ricemath_orbit::uncertain_rest::edelbaum_delta_v_u(
        m(7.0, 0.01),
        m(7.0, 0.01),
        m(0.1, 0.0005),
    )
    .unwrap();
    let f = |[a0, a1, a2]: &[f64; 3]| {
        [ricemath_orbit::low_thrust::edelbaum_delta_v::<f64>(*a0, *a1, *a2).unwrap()]
    };
    check(
        "edelbaum_delta_v",
        [7.0, 7.0, 0.1],
        [0.01, 0.01, 0.0005],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn edelbaum_start_yaw_u_agrees_with_monte_carlo() {
    let r = ricemath_orbit::uncertain_rest::edelbaum_start_yaw_u(
        m(7.0, 0.01),
        m(7.0, 0.01),
        m(0.1, 0.0005),
    )
    .unwrap();
    let f = |[a0, a1, a2]: &[f64; 3]| {
        [ricemath_orbit::low_thrust::edelbaum_start_yaw::<f64>(*a0, *a1, *a2).unwrap()]
    };
    check(
        "edelbaum_start_yaw",
        [7.0, 7.0, 0.1],
        [0.01, 0.01, 0.0005],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn constant_acceleration_time_u_agrees_with_monte_carlo() {
    let r = ricemath_orbit::uncertain_rest::constant_acceleration_time_u(
        m(3.0, 0.01),
        m(1.0e-3, 0.000_003),
    )
    .unwrap();
    let f = |[a0, a1]: &[f64; 2]| {
        [ricemath_orbit::low_thrust::constant_acceleration_time::<f64>(*a0, *a1).unwrap()]
    };
    check(
        "constant_acceleration_time",
        [3.0, 1.0e-3],
        [0.01, 0.000_003],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn oberth_excess_speed_u_agrees_with_monte_carlo() {
    let r = ricemath_orbit::uncertain_rest::oberth_excess_speed_u(
        m(1.0, 0.002),
        m(1.0, 0.002),
        m(7000.0, 7.0),
        m(398_600.441_8, 0.4),
    )
    .unwrap();
    let f = |[a0, a1, a2, a3]: &[f64; 4]| {
        [ricemath_orbit::low_thrust::oberth_excess_speed::<f64>(*a0, *a1, *a2, *a3).unwrap()]
    };
    check(
        "oberth_excess_speed",
        [1.0, 1.0, 7000.0, 398_600.441_8],
        [0.002, 0.002, 7.0, 0.4],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn ground_track_shift_u_agrees_with_monte_carlo() {
    let r = ricemath_orbit::uncertain_rest::ground_track_shift_u(
        m(5400.0, 10.0),
        m(7.292_115_9e-5, 1.0e-7),
    )
    .unwrap();
    let f = |[a0, a1]: &[f64; 2]| {
        [ricemath_orbit::low_thrust::ground_track_shift::<f64>(*a0, *a1).unwrap()]
    };
    check(
        "ground_track_shift",
        [5400.0, 7.292_115_9e-5],
        [10.0, 1.0e-7],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn repeat_ground_track_semi_major_axis_u_agrees_with_monte_carlo() {
    let r = ricemath_orbit::uncertain_rest::repeat_ground_track_semi_major_axis_u(
        15,
        1,
        m(7.292_115_9e-5, 1.0e-8),
        m(398_600.441_8, 0.4),
    )
    .unwrap();
    let f = |[a2, a3]: &[f64; 2]| {
        [
            ricemath_orbit::low_thrust::repeat_ground_track_semi_major_axis::<f64>(15, 1, *a2, *a3)
                .unwrap(),
        ]
    };
    check(
        "repeat_ground_track_semi_major_axis",
        [7.292_115_9e-5, 398_600.441_8],
        [1.0e-8, 0.4],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn hill_drift_per_orbit_u_agrees_with_monte_carlo() {
    let r = ricemath_orbit::uncertain_rest::hill_drift_per_orbit_u(m(1.0, 0.003)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_orbit::relative::hill_drift_per_orbit::<f64>(*a0).unwrap()];
    check(
        "hill_drift_per_orbit",
        [1.0],
        [0.003],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn hill_drift_rate_u_agrees_with_monte_carlo() {
    let r = ricemath_orbit::uncertain_rest::hill_drift_rate_u(m(0.001, 0.000_003), m(10.0, 0.03))
        .unwrap();
    let f =
        |[a0, a1]: &[f64; 2]| [ricemath_orbit::relative::hill_drift_rate::<f64>(*a0, *a1).unwrap()];
    check(
        "hill_drift_rate",
        [0.001, 10.0],
        [0.000_003, 0.03],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn cr3bp_mass_ratio_u_agrees_with_monte_carlo() {
    let r =
        ricemath_orbit::uncertain_rest::cr3bp_mass_ratio_u(m(81.0, 0.2), m(1.0, 0.003)).unwrap();
    let f = |[a0, a1]: &[f64; 2]| {
        [ricemath_orbit::three_body::cr3bp_mass_ratio::<f64>(*a0, *a1).unwrap()]
    };
    check(
        "cr3bp_mass_ratio",
        [81.0, 1.0],
        [0.2, 0.003],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn cr3bp_angular_rate_u_agrees_with_monte_carlo() {
    let r =
        ricemath_orbit::uncertain_rest::cr3bp_angular_rate_u(m(4.0e14, 1.0e12), m(3.84e8, 1.0e6))
            .unwrap();
    let f = |[a0, a1]: &[f64; 2]| {
        [ricemath_orbit::three_body::cr3bp_angular_rate::<f64>(*a0, *a1).unwrap()]
    };
    check(
        "cr3bp_angular_rate",
        [4.0e14, 3.84e8],
        [1.0e12, 1.0e6],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn cr3bp_time_to_si_u_agrees_with_monte_carlo() {
    let r =
        ricemath_orbit::uncertain_rest::cr3bp_time_to_si_u(m(2.0, 0.005), m(0.5, 0.001)).unwrap();
    let f = |[a0, a1]: &[f64; 2]| {
        [ricemath_orbit::three_body::cr3bp_time_to_si::<f64>(*a0, *a1).unwrap()]
    };
    check(
        "cr3bp_time_to_si",
        [2.0, 0.5],
        [0.005, 0.001],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn cr3bp_time_from_si_u_agrees_with_monte_carlo() {
    let r =
        ricemath_orbit::uncertain_rest::cr3bp_time_from_si_u(m(4.0, 0.01), m(0.5, 0.001)).unwrap();
    let f = |[a0, a1]: &[f64; 2]| {
        [ricemath_orbit::three_body::cr3bp_time_from_si::<f64>(*a0, *a1).unwrap()]
    };
    check(
        "cr3bp_time_from_si",
        [4.0, 0.5],
        [0.01, 0.001],
        f,
        [(r.value, r.std_dev)],
    );
}
