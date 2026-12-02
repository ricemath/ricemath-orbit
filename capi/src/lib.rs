#[cfg(test)]
mod tests {
    use super::*;
    use core::ffi::CStr;

    macro_rules! scalar_tests {
        ($test:ident, $t:ty, $($one:ident => $core_one:path),*; $($two:ident => $core_two:path),*) => {
            #[test]
            fn $test() {
                $(for a in [0.0, 0.5, 2.0, -3.0, 1.0, -40.0, 1000.0, <$t>::NAN, -6e5] {
                    let mut out: $t = 123.0;
                    // SAFETY: out is a live, aligned scalar for one write.
                    let code = unsafe { $one(a, &raw mut out) };
                    match $core_one(a) {
                        Ok(v) => { assert_eq!(code, 0); assert_eq!(out.to_bits(), v.to_bits()); }
                        Err(e) => { assert_eq!(code, error_code(&e, &[match e { Error::InvalidInput { name, .. } => name, _ => "psi" }])); assert_eq!(out.to_bits(), <$t>::from(123_u16).to_bits()); }
                    }
                })*
                $(for a in [0.0, 0.5, 2.0, -3.0, <$t>::NAN] {
                    for e in [0.0, 0.3, 0.9, 1.0, 1.5, 4.0] {
                        let mut out: $t = 123.0;
                        // SAFETY: out is a live, aligned scalar for one write.
                        let code = unsafe { $two(a, e, &raw mut out) };
                        match $core_two(a, e) {
                            Ok(v) => { assert_eq!(code, 0); assert_eq!(out.to_bits(), v.to_bits()); }
                            Err(err) => {
                                let inputs = match err { Error::InvalidInput { name, .. } if name != "e" => [name, "e"], _ => ["anomaly", "e"] };
                                assert_eq!(code, error_code(&err, &inputs));
                                assert_eq!(out.to_bits(), <$t>::from(123_u16).to_bits());
                            }
                        }
                    }
                })*
            }
        };
    }
    scalar_tests!(bits_f64, f64,
        rm_orbit_true_from_parabolic_mean => ricemath_orbit::kepler::true_from_parabolic_mean,
        rm_orbit_parabolic_mean_from_true => ricemath_orbit::kepler::parabolic_mean_from_true,
        rm_orbit_stumpff_c2 => ricemath_orbit::stumpff::stumpff_c2,
        rm_orbit_stumpff_c3 => ricemath_orbit::stumpff::stumpff_c3;
        rm_orbit_true_from_eccentric => ricemath_orbit::anomaly::true_from_eccentric,
        rm_orbit_eccentric_from_true => ricemath_orbit::anomaly::eccentric_from_true,
        rm_orbit_mean_from_eccentric => ricemath_orbit::anomaly::mean_from_eccentric,
        rm_orbit_true_from_hyperbolic => ricemath_orbit::anomaly::true_from_hyperbolic,
        rm_orbit_hyperbolic_from_true => ricemath_orbit::anomaly::hyperbolic_from_true,
        rm_orbit_mean_from_hyperbolic => ricemath_orbit::anomaly::mean_from_hyperbolic,
        rm_orbit_eccentric_from_mean => ricemath_orbit::kepler::eccentric_from_mean,
        rm_orbit_hyperbolic_from_mean => ricemath_orbit::kepler::hyperbolic_from_mean,
        rm_orbit_true_from_mean => ricemath_orbit::kepler::true_from_mean);
    scalar_tests!(bits_f32, f32,
        rm_orbit_true_from_parabolic_mean_f32 => ricemath_orbit::kepler::true_from_parabolic_mean,
        rm_orbit_parabolic_mean_from_true_f32 => ricemath_orbit::kepler::parabolic_mean_from_true,
        rm_orbit_stumpff_c2_f32 => ricemath_orbit::stumpff::stumpff_c2,
        rm_orbit_stumpff_c3_f32 => ricemath_orbit::stumpff::stumpff_c3;
        rm_orbit_true_from_eccentric_f32 => ricemath_orbit::anomaly::true_from_eccentric,
        rm_orbit_eccentric_from_true_f32 => ricemath_orbit::anomaly::eccentric_from_true,
        rm_orbit_mean_from_eccentric_f32 => ricemath_orbit::anomaly::mean_from_eccentric,
        rm_orbit_true_from_hyperbolic_f32 => ricemath_orbit::anomaly::true_from_hyperbolic,
        rm_orbit_hyperbolic_from_true_f32 => ricemath_orbit::anomaly::hyperbolic_from_true,
        rm_orbit_mean_from_hyperbolic_f32 => ricemath_orbit::anomaly::mean_from_hyperbolic,
        rm_orbit_eccentric_from_mean_f32 => ricemath_orbit::kepler::eccentric_from_mean,
        rm_orbit_hyperbolic_from_mean_f32 => ricemath_orbit::kepler::hyperbolic_from_mean,
        rm_orbit_true_from_mean_f32 => ricemath_orbit::kepler::true_from_mean);
    #[test]
    fn codes_and_output_rules() {
        let mut out = 123.0_f64;
        for (a, e, expected) in [(1.0, 1.0, 513), (f64::NAN, 0.5, 257)] {
            // SAFETY: out is a live, aligned scalar for one write.
            assert_eq!(unsafe { rm_orbit_eccentric_from_true(a, e, &raw mut out) }, expected);
            assert_eq!(out.to_bits(), 123.0_f64.to_bits());
        }
        // SAFETY: out is a live, aligned scalar for one write.
        assert_eq!(unsafe { rm_orbit_hyperbolic_from_true(3.0, 2.0, &raw mut out) }, 2);
        assert_eq!(out.to_bits(), 123.0_f64.to_bits());
        for (psi, expected) in [(f64::NAN, 257), (-6e5, 2)] {
            // SAFETY: out is a live, aligned scalar for one write.
            assert_eq!(unsafe { rm_orbit_stumpff_c2(psi, &raw mut out) }, expected);
            assert_eq!(out.to_bits(), 123.0_f64.to_bits());
        }
        // SAFETY: null is explicitly accepted and checked before core evaluation.
        assert_eq!(unsafe { rm_orbit_stumpff_c2(f64::NAN, core::ptr::null_mut()) }, 516);
        // SAFETY: null is explicitly accepted and checked before core evaluation.
        assert_eq!(unsafe { rm_orbit_true_from_mean(f64::NAN, 1.0, core::ptr::null_mut()) }, 772);
        // SAFETY: out is a live, aligned scalar for one write.
        assert_eq!(unsafe { rm_orbit_stumpff_c2(0.0, &raw mut out) }, 0);
        assert_eq!(out.to_bits(), 0.5_f64.to_bits());
        // SAFETY: out is a live, aligned scalar for one write.
        assert_eq!(unsafe { rm_orbit_true_from_eccentric(0.0, 0.5, &raw mut out) }, 0);
        assert_eq!(out.to_bits(), 0.0_f64.to_bits());
        assert_eq!(error_code(&Error::NoConvergence { reason: "r" }, &[]), 3);
        assert_eq!(direction(0), Ok(Direction::Prograde));
        assert_eq!(direction(1), Ok(Direction::Retrograde));
        assert!(matches!(direction(2), Err(Error::InvalidInput { name: "direction", .. })));
        assert_eq!(rm_orbit_error_kind(513), 1);
        for (code, name) in [(0, c"ok"), (1, c"invalid_input"), (2, c"no_value"), (3, c"no_convergence"), (4, c"null_pointer"), (5, c"panic"), (6, c"unknown_error"), (99, c"unknown")] {
            // SAFETY: the export returns a static NUL-terminated string.
            assert_eq!(unsafe { CStr::from_ptr(rm_orbit_error_kind_name(code)) }, name);
        }
        // SAFETY: the export returns a static NUL-terminated string.
        assert_eq!(unsafe { CStr::from_ptr(rm_orbit_version()) }.to_bytes(), ricemath_orbit::VERSION.as_bytes());
    }
}
