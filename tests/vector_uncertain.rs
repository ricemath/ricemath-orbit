//! Analytic checks of independent component uncertainties in vector arithmetic.
use ricemath_orbit::uncertain::{Measured, UncertainError};
use ricemath_orbit::uncertain_vectors::{add_u, cross_u, dot_u, norm_u, sub_u};
use ricemath_orbit::vector;

fn m(value: f64, std_dev: f64) -> Measured<f64> {
    Measured::new(value, std_dev).unwrap()
}

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= 1e-6 * expected.abs(),
        "{actual} != {expected}"
    );
}

#[test]
fn sum_and_difference_have_unit_derivatives_and_plain_bits() {
    for (av, bv) in [
        ([3.0, -4.0, -0.0], [-1.0, 4.0, -0.0]),
        ([1e-200, 1e100, -1e100], [-1e-200, -1e100, 1e100]),
    ] {
        let a = [m(av[0], 0.03), m(av[1], 0.0), m(av[2], 0.05)];
        let b = [m(bv[0], 0.04), m(bv[1], 0.02), m(bv[2], 0.12)];
        for (out, plain) in [
            (add_u(a, b).unwrap(), vector::add(av, bv)),
            (sub_u(a, b).unwrap(), vector::sub(av, bv)),
        ] {
            for ((o, v), want) in out.iter().zip(plain).zip([0.05, 0.02, 0.13]) {
                assert_eq!(o.value.to_bits(), v.to_bits());
                close(o.std_dev, want);
                assert!(o.warning.is_none());
            }
        }
    }
}

#[test]
fn dot_has_the_analytic_six_input_variance_and_plain_bits() {
    let a = [m(1.0, 0.01), m(-2.0, 0.02), m(3.0, 0.03)];
    let b = [m(4.0, 0.04), m(5.0, 0.05), m(-6.0, 0.06)];
    let out = dot_u(a, b).unwrap();
    assert_eq!(
        out.value.to_bits(),
        vector::dot(a.map(|p| p.value()), b.map(|p| p.value())).to_bits()
    );
    // d/da_i = b_i, d/db_i = a_i: each pair contributes twice the same square.
    close(
        out.std_dev,
        (2.0_f64 * (0.04_f64.powi(2) + 0.1_f64.powi(2) + 0.18_f64.powi(2))).sqrt(),
    );
    let zeros = [m(0.0, 0.0); 3];
    assert_eq!(
        dot_u(zeros, zeros).unwrap().std_dev.to_bits(),
        0.0_f64.to_bits()
    );
}

#[test]
fn cross_has_the_analytic_component_variances_and_plain_bits() {
    let a = [m(1.0, 0.01), m(-2.0, 0.02), m(3.0, 0.03)];
    let b = [m(4.0, 0.04), m(5.0, 0.05), m(-6.0, 0.06)];
    let out = cross_u(a, b).unwrap();
    let plain = vector::cross(a.map(|p| p.value()), b.map(|p| p.value()));
    // For x: (6*.02)^2 + (5*.03)^2 + (3*.05)^2 + (2*.06)^2; cyclic for y and z.
    let variances = [
        2.0_f64 * (0.12_f64.powi(2) + 0.15_f64.powi(2)),
        2.0 * (0.12_f64.powi(2) + 0.06_f64.powi(2)),
        2.0 * (0.05_f64.powi(2) + 0.08_f64.powi(2)),
    ];
    for ((o, v), variance) in out.iter().zip(plain).zip(variances) {
        assert_eq!(o.value.to_bits(), v.to_bits());
        close(o.std_dev, variance.sqrt());
    }
    let zeros = [m(0.0, 0.0); 3];
    assert!(
        cross_u(a, zeros)
            .unwrap()
            .iter()
            .all(|o| o.std_dev.to_bits() == 0.0_f64.to_bits())
    );
}

#[test]
fn norm_has_the_analytic_gradient_and_plain_bits_at_all_scales() {
    for scale in [1.0, 1e-200, 1e200] {
        let a = [
            m(3.0 * scale, 0.03 * scale),
            m(-4.0 * scale, 0.04 * scale),
            m(0.0, 0.05 * scale),
        ];
        let out = norm_u(a).unwrap();
        assert_eq!(
            out.value.to_bits(),
            vector::norm(a.map(|p| p.value())).to_bits()
        );
        close(
            out.std_dev,
            (0.018_f64.powi(2) + 0.032_f64.powi(2)).sqrt() * scale,
        );
    }
}

#[test]
fn zero_norm_requires_exact_inputs_and_nonfinite_results_fail() {
    let exact = [m(0.0, 0.0); 3];
    assert_eq!(norm_u(exact).unwrap().std_dev.to_bits(), 0.0_f64.to_bits());
    for axis in 0..3 {
        let mut a = exact;
        a[axis] = m(0.0, 0.1);
        assert!(matches!(norm_u(a), Err(UncertainError::Unavailable(_))));
    }
    let large = [m(f64::MAX, 0.0); 3];
    let negative = [m(-f64::MAX, 0.0); 3];
    assert!(add_u(large, large).is_err());
    assert!(sub_u(large, negative).is_err());
    assert!(dot_u(large, large).is_err());
    assert!(cross_u(large, large).is_err());
    assert!(norm_u(large).is_err());
}
