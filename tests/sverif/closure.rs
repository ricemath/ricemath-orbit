//! Regression evidence for the independent-check repair ledger.

use ricemath_orbit::covariance::{
    propagate_covariance, propagate_covariance_with_noise, state_transition_matrix,
};
use ricemath_orbit::relative::{
    cw_state_transition, cw_two_impulse, hill_drift_per_orbit, hill_drift_rate,
};
use ricemath_orbit::three_body::{cr3bp_acceleration, jacobi_constant};
use ricemath_orbit::{Error, Float, State};

/// Given an unchecked statement, when follow-ups are read, then its disposition names evidence and a limit.
#[test]
fn every_unchecked_statement_has_a_repair_disposition() {
    let report = include_str!("../../docs/sverif/report.md");
    let followups = include_str!("../../docs/sverif/followups.md");
    for line in report.lines().filter(|line| line.starts_with("| D")) {
        let fields: Vec<_> = line.split('|').map(str::trim).collect();
        if matches!(fields.get(2), Some(&"SKIPPED" | &"no")) {
            let id = fields[1];
            let prefix = format!("| {id} | repaired");
            let row = followups
                .lines()
                .find(|row| row.starts_with(&prefix))
                .unwrap_or_else(|| panic!("no disposition for {id}"));
            assert!(row.contains('`'), "no evidence for {id}");
            assert!(row.contains("Limit:"), "no limit for {id}");
        }
    }
    for finding in ["F1", "F2"] {
        assert!(followups.contains(&format!("{finding}: repaired")));
    }
}

fn determinant(mut matrix: [[f64; 6]; 6]) -> f64 {
    let mut result = 1.0;
    for col in 0..6 {
        let pivot = (col..6)
            .max_by(|&a, &b| matrix[a][col].abs().total_cmp(&matrix[b][col].abs()))
            .unwrap();
        if pivot != col {
            matrix.swap(col, pivot);
            result = -result;
        }
        let diagonal = matrix[col][col];
        assert!(diagonal.abs() > f64::MIN_POSITIVE);
        result *= diagonal;
        for row in col + 1..6 {
            let factor = matrix[row][col] / diagonal;
            for k in col + 1..6 {
                matrix[row][k] -= factor * matrix[col][k];
            }
        }
    }
    result
}

/// Given nonsingular flow matrices, when volume is computed by elimination, then it is preserved.
#[test]
fn cw_and_two_body_preserve_phase_volume() {
    let state = State {
        r: [1.0, 0.1, 0.2],
        v: [0.1, 0.9, 0.05],
    };
    for time in [-2.0, -0.1, 0.0, 0.3, 2.0] {
        for matrix in [
            cw_state_transition(0.7, time).unwrap(),
            state_transition_matrix(state, time, 1.0).unwrap(),
        ] {
            // Six elimination steps plus the evaluated transition matrix: allow 4096 rounding units.
            assert!((determinant(matrix) - 1.0).abs() <= 4096.0 * f64::EPSILON);
        }
    }
}

/// Given a correlated positive covariance, when propagated, then an independent double sum gives M P M^T + Q.
#[test]
fn covariance_matches_independent_double_sum_and_noise() {
    let state = State {
        r: [1.0, 0.1, 0.2],
        v: [0.1, 0.9, 0.05],
    };
    let cov: [[f64; 6]; 6] =
        core::array::from_fn(|i| core::array::from_fn(|j| if i == j { 0.02 } else { 0.001 }));
    let noise: [[f64; 6]; 6] =
        core::array::from_fn(|i| core::array::from_fn(|j| if i == j { 0.0001 } else { 0.0 }));
    for time in [-0.8, 0.0, 0.8] {
        let matrix = state_transition_matrix(state, time, 1.0).unwrap();
        let plain = propagate_covariance(state, cov, time, 1.0).unwrap();
        let with = propagate_covariance_with_noise(state, cov, noise, time, 1.0).unwrap();
        for i in 0..6 {
            for j in 0..6 {
                let mut expected = 0.0;
                let mut scale = 0.0;
                for a in 0..6 {
                    for b in 0..6 {
                        let term = matrix[i][a] * cov[a][b] * matrix[j][b];
                        expected += term;
                        scale += term.abs();
                    }
                }
                // 36 products and sums, with a second accumulation order in the implementation.
                let bound = 128.0 * f64::EPSILON * scale;
                assert!((plain[i][j] - expected).abs() <= bound);
                assert!(
                    (with[i][j] - expected - noise[i][j]).abs()
                        <= bound + f64::EPSILON * noise[i][j]
                );
            }
        }
    }
}

fn singular_and_body_edges<T: Float>() {
    let half = T::ONE / T::TWO;
    for multiple in 1..=4_u16 {
        let time = T::from(multiple) * T::PI;
        assert!(matches!(
            cw_two_impulse([T::ONE; 3], [T::ZERO; 3], T::ONE, time),
            Err(Error::NoValue { .. })
        ));
    }
    for body in [[-half, T::ZERO, T::ZERO], [half, T::ZERO, T::ZERO]] {
        assert!(matches!(
            cr3bp_acceleration(body, [T::ZERO; 3], half),
            Err(Error::InvalidInput { name: "r", .. })
        ));
        assert!(matches!(
            jacobi_constant(body, [T::ZERO; 3], half),
            Err(Error::InvalidInput { name: "r", .. })
        ));
    }
    let tiny = T::MIN_POSITIVE * T::EPSILON;
    for da in [tiny, -tiny, T::MIN_POSITIVE, -T::MIN_POSITIVE] {
        let drift = hill_drift_per_orbit(da).unwrap();
        assert!(drift.is_finite());
        assert_eq!(drift < T::ZERO, da > T::ZERO);
        assert!(drift.abs() >= da.abs());
        assert!(hill_drift_rate(T::ONE, da).unwrap().is_finite());
    }
    for da in [T::MAX, -T::MAX] {
        assert!(matches!(
            hill_drift_per_orbit(da),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            hill_drift_rate(T::ONE, da),
            Err(Error::NoValue { .. })
        ));
    }
}

/// Given singular flight times, body positions and finite extremes, when evaluated in either precision, then errors are explicit.
#[test]
fn singular_times_body_positions_and_drift_extremes() {
    singular_and_body_edges::<f32>();
    singular_and_body_edges::<f64>();
}

/// Given binding guides, when their shared numerical contract is read, then precision and provenance are explicit.
#[test]
fn binding_guides_state_precision_and_provenance() {
    for guide in [
        include_str!("../../docs/c-api.md"),
        include_str!("../../docs/wasm.md"),
        include_str!("../../docs/python.md"),
        include_str!("../../docs/go.md"),
    ] {
        assert!(guide.contains("## Numerical precision and provenance"));
        assert!(guide.contains("read: none"));
        assert!(guide.contains("locator: missing"));
        assert!(guide.contains("docs/methods/"));
    }
}

/// Given a circular orbit, when all four Lagrange coefficients are reconstructed, then analytic rotation and unit determinant agree.
#[test]
fn circular_lagrange_coefficients_match_analytic_rotation() {
    use ricemath_orbit::{propagate, universal_anomaly};
    let state = State {
        r: [1.0, 0.0, 0.0],
        v: [0.0, 1.0, 0.0],
    };
    for time in [-2.0_f64, -0.1, 0.0, 0.1, 2.0] {
        let chi = universal_anomaly(1.0, 0.0, 1.0, time, 1.0).unwrap();
        let psi = chi * chi;
        let c2 = ricemath_orbit::stumpff_c2(psi).unwrap();
        let c3 = ricemath_orbit::stumpff_c3(psi).unwrap();
        let f = 1.0 - psi * c2;
        let g = time - chi * psi * c3;
        let fdot = chi * (psi * c3 - 1.0);
        let gdot = 1.0 - psi * c2;
        let expected = [time.cos(), time.sin(), -time.sin(), time.cos()];
        let actual = [f, g, fdot, gdot];
        let end = propagate(state, time, 1.0).unwrap();
        for ((got, want), component) in actual
            .into_iter()
            .zip(expected)
            .zip([end.r[0], end.r[1], end.v[0], end.v[1]])
        {
            // Unit radius and rate give unit scales; 64 rounding units cover series evaluation.
            assert!((got - want).abs() <= 64.0 * f64::EPSILON);
            assert!((component - want).abs() <= 64.0 * f64::EPSILON);
        }
        assert!((f * gdot - fdot * g - 1.0).abs() <= 64.0 * f64::EPSILON);
    }
}

fn uncertainty_check<const N: usize>(
    values: [f64; N],
    plain: impl Fn([f64; N]) -> f64,
    form: impl Fn(
        [f64; N],
        [f64; N],
    ) -> Result<
        ricemath_orbit::uncertain::Propagated<f64, N>,
        ricemath_orbit::uncertain::UncertainError,
    >,
) {
    let deviations = [0.001; N];
    let result = form(values, deviations).unwrap();
    assert_eq!(result.output.value.to_bits(), plain(values).to_bits());
    let mut variance = 0.0;
    for i in 0..N {
        // Central differences balance O(h^2) truncation against O(eps/h) rounding.
        let step = f64::EPSILON.cbrt() * values[i].abs().max(1.0);
        let mut up = values;
        let mut down = values;
        up[i] += step;
        down[i] -= step;
        let slope = (plain(up) - plain(down)) / (2.0 * step);
        let bound = 128.0 * f64::EPSILON.cbrt().powi(2) * (1.0 + slope.abs());
        assert!((result.gradient[i] - slope).abs() <= bound);
        variance += (slope * deviations[i]).powi(2);
    }
    let expected = variance.sqrt();
    assert!(
        (result.output.std_dev - expected).abs()
            <= 128.0 * f64::EPSILON.cbrt().powi(2) * (1.0 + expected)
    );
    assert_eq!(form(values, [0.0; N]).unwrap().output.std_dev.to_bits(), 0);
    for bad in [-1.0, f64::NAN, f64::INFINITY] {
        let mut sd = deviations;
        sd[0] = bad;
        assert!(matches!(
            form(values, sd),
            Err(ricemath_orbit::uncertain::UncertainError::BadStdDev { .. })
        ));
    }
}

/// Given one smooth member per original module, when first-order propagation runs, then values, slopes and deviations match the plain map.
#[test]
fn uncertainty_modules_match_differences_and_reject_bad_deviations() {
    use ricemath_orbit::{
        anomaly, classical, equinoctial, j2, kepler, maneuver, propagate, stumpff,
    };
    uncertainty_check(
        [0.7, 0.2],
        |a| anomaly::mean_from_eccentric(a[0], a[1]).unwrap(),
        |a, s| anomaly::mean_from_eccentric_propagate(a, s, None),
    );
    uncertainty_check(
        [0.7, 0.2],
        |a| kepler::eccentric_from_mean(a[0], a[1]).unwrap(),
        |a, s| kepler::eccentric_from_mean_propagate(a, s, None),
    );
    uncertainty_check(
        [0.7, 0.2],
        |a| classical::flight_path_angle(a[0], a[1]).unwrap(),
        |a, s| classical::flight_path_angle_propagate(a, s, None),
    );
    uncertainty_check(
        [0.7, 0.2, 0.1],
        |a| equinoctial::mean_longitude_from_true(a[0], a[1], a[2]).unwrap(),
        |a, s| equinoctial::mean_longitude_from_true_propagate(a, s, None),
    );
    uncertainty_check(
        [0.7],
        |a| stumpff::stumpff_c2(a[0]).unwrap(),
        |a, s| stumpff::stumpff_c2_propagate(a, s, None),
    );
    uncertainty_check(
        [1.0, 0.1, 0.7, 0.2, 1.0],
        |a| propagate::universal_anomaly(a[0], a[1], a[2], a[3], a[4]).unwrap(),
        |a, s| propagate::universal_anomaly_propagate(a, s, None),
    );
    uncertainty_check(
        [1.2, 0.3],
        |a| maneuver::plane_change(a[0], a[1]).unwrap(),
        |a, s| maneuver::plane_change_propagate(a, s, None),
    );
    uncertainty_check(
        [1.2, 0.1, 0.3, 1.0, 0.001, 0.2],
        |a| j2::nodal_period(a[0], a[1], a[2], a[3], a[4], a[5]).unwrap(),
        |a, s| j2::nodal_period_propagate(a, s, None),
    );
}

fn hyperbolic_oddness<T: Float>(angle: T, check: impl Fn(T, T)) {
    use ricemath_orbit::{anomaly, kepler};
    for e in [T::ONE + T::EPSILON, T::TWO, T::from(4)] {
        for (positive, negative) in [
            (
                anomaly::true_from_hyperbolic(angle, e),
                anomaly::true_from_hyperbolic(-angle, e),
            ),
            (
                anomaly::hyperbolic_from_true(angle, e),
                anomaly::hyperbolic_from_true(-angle, e),
            ),
            (
                anomaly::mean_from_hyperbolic(angle, e),
                anomaly::mean_from_hyperbolic(-angle, e),
            ),
            (
                kepler::hyperbolic_from_mean(angle, e),
                kepler::hyperbolic_from_mean(-angle, e),
            ),
        ] {
            check(positive.unwrap(), negative.unwrap());
        }
    }
}

fn oddness_and_turns<T: Float>() {
    use ricemath_orbit::{anomaly, kepler};
    let check = |positive: T, negative: T| {
        let scale = T::ONE + positive.abs() + negative.abs();
        assert!((positive + negative).abs() <= T::from(64) * T::EPSILON * scale);
    };
    for numerator in 1..=8_u16 {
        let angle = T::from(numerator) / T::from(8);
        for e in [T::ZERO, T::HALF, T::ONE - T::EPSILON] {
            for (positive, negative) in [
                (
                    anomaly::true_from_eccentric(angle, e),
                    anomaly::true_from_eccentric(-angle, e),
                ),
                (
                    anomaly::eccentric_from_true(angle, e),
                    anomaly::eccentric_from_true(-angle, e),
                ),
                (
                    anomaly::mean_from_eccentric(angle, e),
                    anomaly::mean_from_eccentric(-angle, e),
                ),
                (
                    kepler::eccentric_from_mean(angle, e),
                    kepler::eccentric_from_mean(-angle, e),
                ),
            ] {
                check(positive.unwrap(), negative.unwrap());
            }
            for turns in [-T::TWO, -T::ONE, T::ONE, T::TWO] {
                let shift = turns * T::TAU;
                for (base, shifted) in [
                    (
                        anomaly::true_from_eccentric(angle, e),
                        anomaly::true_from_eccentric(angle + shift, e),
                    ),
                    (
                        anomaly::eccentric_from_true(angle, e),
                        anomaly::eccentric_from_true(angle + shift, e),
                    ),
                    (
                        anomaly::mean_from_eccentric(angle, e),
                        anomaly::mean_from_eccentric(angle + shift, e),
                    ),
                    (
                        kepler::eccentric_from_mean(angle, e),
                        kepler::eccentric_from_mean(angle + shift, e),
                    ),
                ] {
                    let expected = base.unwrap() + shift;
                    let got = shifted.unwrap();
                    // Scale includes turn magnitude: range reduction rounds the shifted input.
                    assert!(
                        (got - expected).abs()
                            <= T::from(128) * T::EPSILON * (T::ONE + expected.abs())
                    );
                }
            }
        }
        hyperbolic_oddness(angle, check);
        check(
            kepler::true_from_parabolic_mean(angle).unwrap(),
            kepler::true_from_parabolic_mean(-angle).unwrap(),
        );
        check(
            kepler::parabolic_mean_from_true(angle).unwrap(),
            kepler::parabolic_mean_from_true(-angle).unwrap(),
        );
    }
}

/// Given both precisions and near-parabolic eccentricities, when signs and whole turns change, then oddness and signed-turn identities hold.
#[test]
fn all_anomaly_solver_oddness_and_signed_turns() {
    oddness_and_turns::<f32>();
    oddness_and_turns::<f64>();
}

/// Given a mass ratio whose collinear separation is below coordinate resolution,
/// when Lagrange points are requested, then the API reports `NoValue` instead of a body position.
#[test]
fn lagrange_points_reject_unrepresentable_collinear_separation() {
    fn check<T: Float>() {
        for mass in [T::MIN_POSITIVE, T::MIN_POSITIVE * T::EPSILON] {
            assert!(
                matches!(
                    ricemath_orbit::three_body::lagrange_points(mass),
                    Err(Error::NoValue { .. })
                ),
                "unrepresentable separation for m={mass:?}"
            );
        }
        for mass in [T::EPSILON, T::from(3_u16) * T::EPSILON, T::HALF] {
            let points = ricemath_orbit::three_body::lagrange_points(mass).unwrap();
            let secondary = T::ONE - mass;
            assert!(points.l1[0] < secondary);
            assert!(points.l2[0] > secondary);
            assert!(points.l3[0] < -mass);
        }
    }
    check::<f32>();
    check::<f64>();
}

/// Given independent conic states, when all four Lagrange coefficients are
/// reconstructed from propagation, then each meets its oracle condition bound.
#[test]
fn conic_lagrange_coefficients_match_independent_projection() {
    fn check<T: Float + core::str::FromStr>(fields: &[&str]) {
        let args: Vec<T> = fields[1..9]
            .iter()
            .map(|s| s.parse().ok().unwrap())
            .collect();
        let initial = State {
            r: [args[0], args[1], args[2]],
            v: [args[3], args[4], args[5]],
        };
        let end = ricemath_orbit::propagate(initial, args[6], args[7]).unwrap();
        let dot = |a: [T; 3], b: [T; 3]| a.into_iter().zip(b).fold(T::ZERO, |s, (x, y)| s + x * y);
        let rr = dot(initial.r, initial.r);
        let vv = dot(initial.v, initial.v);
        let rv = dot(initial.r, initial.v);
        let determinant = rr * vv - rv * rv;
        let mut actual = Vec::new();
        for vector in [end.r, end.v] {
            let rp = dot(initial.r, vector);
            let vp = dot(initial.v, vector);
            actual.extend([
                (vv * rp - rv * vp) / determinant,
                (rr * vp - rv * rp) / determinant,
            ]);
        }
        for (i, got) in actual.into_iter().enumerate() {
            let want: f64 = fields[9 + i].parse().unwrap();
            let scale: f64 = fields[13 + i].parse().unwrap();
            let k: f64 = fields[17].parse().unwrap();
            // Projection can cancel at zero time: include its input dot-product scale.
            let bound = k * T::EPSILON.to_f64() * (scale + 1.0);
            assert!(
                (got.to_f64() - want).abs() <= bound,
                "f{} coefficient {i}: {got:?} vs {want}",
                T::MANTISSA_DIGITS
            );
        }
    }
    let mut counts = [0; 2];
    for row in include_str!("generated/lagrange_coefficients.tsv")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .skip(1)
    {
        let fields: Vec<_> = row.split('\t').collect();
        assert_eq!(fields.len(), 18);
        match fields[0] {
            "32" => {
                check::<f32>(&fields);
                counts[0] += 1;
            }
            "64" => {
                check::<f64>(&fields);
                counts[1] += 1;
            }
            _ => panic!("unknown precision"),
        }
    }
    assert_eq!(counts, [20, 20]);
}

/// Given smooth Stumpff and conic regime crossings, when measured inputs cross
/// zero or e=1, then first-order deviations approach the same analytic limit.
#[test]
fn forward_uncertainty_is_continuous_at_smooth_regime_crossings() {
    fn check<T: Float>() {
        use ricemath_orbit::uncertain::Measured;
        let step = T::EPSILON.sqrt();
        let sigma = T::EPSILON;
        for side in [-T::ONE, T::ZERO, T::ONE] {
            let psi = side * step;
            let result =
                ricemath_orbit::stumpff::stumpff_c2_u(Measured::new(psi, sigma).unwrap()).unwrap();
            // c2'(0)=-1/24; the next derivative term changes it by O(step/360).
            let expected = sigma / T::from(24_u16);
            assert!((result.std_dev - expected).abs() <= sigma * step);
            let e = T::ONE + side * step;
            let radius = ricemath_orbit::classical::radius_at_true_u(
                Measured::exact(T::ONE),
                Measured::new(e, sigma).unwrap(),
                Measured::exact(T::ZERO),
            )
            .unwrap();
            // At periapsis r=1/(1+e), so sigma_r=sigma_e/(1+e)^2 across e=1.
            let denominator = T::ONE + e;
            let expected = sigma / (denominator * denominator);
            assert!((radius.std_dev - expected).abs() <= T::from(16_u16) * T::EPSILON * expected);
        }
    }
    check::<f32>();
    check::<f64>();
}

/// Given the current crossing tests, when the repair ledger is read, then it
/// names executable evidence instead of calling those tests unwritten.
#[test]
fn current_crossing_dispositions_name_executable_evidence() {
    let ledger = include_str!("../../docs/sverif/followups.md");
    for id in [
        "D3.4", "D3.5", "D3.6", "D3.7", "D3.8", "D3.9", "D3.13", "D3.14", "D3.15", "D3.16",
        "D3.17", "D3.18", "D3.19", "D3.20", "D3.21", "D3.29", "D3.35", "D4.6",
    ] {
        let prefix = format!("| {id} | repaired evidence:");
        assert!(
            ledger.lines().any(|line| line.starts_with(&prefix)),
            "missing tested repair for {id}"
        );
    }
}
