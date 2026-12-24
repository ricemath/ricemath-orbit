//! Given the `_propagate` exports, when they run on reference inputs, then nominal values equal the
//! plain calls bit for bit and standard deviations equal sqrt(sum (g u)^2) for independent inputs.
//! Feature: `tests/features/orbit_uncertain_propagate.feature`, scenario Replay the propagation reference.
#[cfg(test)]
mod tests {
    use ricemath_orbit::{eccentric_from_mean, stumpff_c2, true_from_eccentric};
    use ricemath_orbit_capi::RmOrbitErrorDetail;
    use ricemath_orbit_capi::propagate_c::exports::*;

    type F = unsafe extern "C" fn(
        *const f64,
        *const f64,
        *const f64,
        *mut f64,
        *mut f64,
        *mut i32,
        *mut f64,
        *mut RmOrbitErrorDetail,
    ) -> i32;

    fn run1(f: F, x: &[f64], u: &[f64]) -> (f64, f64, Vec<f64>) {
        let (mut v, mut s, mut n) = ([0.0], [0.0], [0i32]);
        let mut g = vec![0.0; x.len()];
        // SAFETY: one output, x.len() gradient slots; NULL correlation and detail are allowed.
        let st = unsafe {
            f(
                x.as_ptr(),
                u.as_ptr(),
                core::ptr::null(),
                v.as_mut_ptr(),
                s.as_mut_ptr(),
                n.as_mut_ptr(),
                g.as_mut_ptr(),
                core::ptr::null_mut(),
            )
        };
        assert_eq!(st, 0);
        (v[0], s[0], g)
    }

    fn check(r: (f64, f64, Vec<f64>), u: &[f64], plain: f64) {
        let (v, s, g) = r;
        assert_eq!(v.to_bits(), plain.to_bits(), "nominal bits");
        let want = g
            .iter()
            .zip(u)
            .map(|(g, u)| (g * u) * (g * u))
            .sum::<f64>()
            .sqrt();
        assert!((s - want).abs() <= 1e-12 * want, "sd {s} vs {want}");
    }

    #[test]
    fn nominal_bits_and_deviation_match_plain() {
        for (x, u) in [([0.5, 0.3], [0.01, 0.02]), ([2.5, 0.8], [0.0, 0.03])] {
            let r = run1(rm_orbit_true_from_eccentric_propagate, &x, &u);
            check(r, &u, true_from_eccentric(x[0], x[1]).unwrap());
            let r = run1(rm_orbit_eccentric_from_mean_propagate, &x, &u);
            check(r, &u, eccentric_from_mean(x[0], x[1]).unwrap());
        }
        let r = run1(rm_orbit_stumpff_c2_propagate, &[1.3], &[0.05]);
        check(r, &[0.05], stumpff_c2(1.3).unwrap());
    }
}
