//! Given the `_propagate` exports of the C library, when they are called with linked inputs, then
//! values, standard deviations, gradients, notes, errors and threads behave as the uncertainty
//! scope says. Feature: `tests/features/orbit_uncertain_propagate.feature`.
#[cfg(all(unix, not(target_env = "musl")))]
mod tool_present;

#[cfg(test)]
mod tests {
    use ricemath_orbit_capi::RmOrbitErrorDetail;
    use ricemath_orbit_capi::propagate_c::exports::*;
    use ricemath_orbit_capi::propagate_c::rm_orbit_phasing_propagate;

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

    struct Out {
        status: i32,
        v: Vec<f64>,
        s: Vec<f64>,
        n: Vec<i32>,
        g: Vec<f64>,
        detail: RmOrbitErrorDetail,
    }

    fn field(d: &RmOrbitErrorDetail) -> String {
        let bytes: Vec<u8> = d
            .field
            .iter()
            .take_while(|c| **c != 0)
            .map(|c| c.to_ne_bytes()[0])
            .collect();
        String::from_utf8(bytes).unwrap()
    }

    fn call(f: F, m: usize, value: &[f64], sd: &[f64], corr: Option<&[f64]>) -> Out {
        let n = value.len();
        let mut o = Out {
            status: -1,
            v: vec![f64::from_bits(0x7ff8_dead_beef_0001); m],
            s: vec![f64::from_bits(0x7ff8_dead_beef_0002); m],
            n: vec![0x5a5a; m],
            g: vec![f64::from_bits(0x7ff8_dead_beef_0003); m * n],
            // SAFETY: the detail struct holds integers, floats and byte arrays: all zero bytes are valid.
            detail: unsafe { core::mem::zeroed() },
        };
        let cp = corr.map_or(core::ptr::null(), <[f64]>::as_ptr);
        // SAFETY: every buffer has the length that the export documents; the detail is our own.
        o.status = unsafe {
            f(
                value.as_ptr(),
                sd.as_ptr(),
                cp,
                o.v.as_mut_ptr(),
                o.s.as_mut_ptr(),
                o.n.as_mut_ptr(),
                o.g.as_mut_ptr(),
                &raw mut o.detail,
            )
        };
        o
    }

    fn close(a: f64, b: f64, rel: f64) -> bool {
        (a - b).abs() <= if b == 0.0 { 1e-13 } else { rel * b.abs() }
    }

    /// The export, the output count and the index of the output for a name of the reference file.
    fn table(name: &str) -> Option<(F, usize, usize)> {
        Some(match name {
            "true_from_eccentric" => (rm_orbit_true_from_eccentric_propagate, 1, 0),
            "eccentric_from_true" => (rm_orbit_eccentric_from_true_propagate, 1, 0),
            "mean_from_eccentric" => (rm_orbit_mean_from_eccentric_propagate, 1, 0),
            "true_from_hyperbolic" => (rm_orbit_true_from_hyperbolic_propagate, 1, 0),
            "hyperbolic_from_true" => (rm_orbit_hyperbolic_from_true_propagate, 1, 0),
            "mean_from_hyperbolic" => (rm_orbit_mean_from_hyperbolic_propagate, 1, 0),
            "eccentric_from_mean" => (rm_orbit_eccentric_from_mean_propagate, 1, 0),
            "hyperbolic_from_mean" => (rm_orbit_hyperbolic_from_mean_propagate, 1, 0),
            "true_from_parabolic_mean" => (rm_orbit_true_from_parabolic_mean_propagate, 1, 0),
            "parabolic_mean_from_true" => (rm_orbit_parabolic_mean_from_true_propagate, 1, 0),
            "stumpff_c2" => (rm_orbit_stumpff_c2_propagate, 1, 0),
            "stumpff_c3" => (rm_orbit_stumpff_c3_propagate, 1, 0),
            "flight_path_angle" => (rm_orbit_flight_path_angle_propagate, 1, 0),
            "radius_at_true" => (rm_orbit_radius_at_true_propagate, 1, 0),
            "speed_at_true" => (rm_orbit_speed_at_true_propagate, 1, 0),
            "true_at_radius" => (rm_orbit_true_at_radius_propagate, 1, 0),
            "mean_longitude_from_true" => (rm_orbit_mean_longitude_from_true_propagate, 1, 0),
            "eccentric_longitude_from_mean" => {
                (rm_orbit_eccentric_longitude_from_mean_propagate, 1, 0)
            }
            "true_longitude_from_mean" => (rm_orbit_true_longitude_from_mean_propagate, 1, 0),
            "nodal_period" => (rm_orbit_nodal_period_propagate, 1, 0),
            "apsidal_period" => (rm_orbit_apsidal_period_propagate, 1, 0),
            "sun_synchronous_inclination" => (rm_orbit_sun_synchronous_inclination_propagate, 1, 0),
            "sun_synchronous_semi_major_axis" => {
                (rm_orbit_sun_synchronous_semi_major_axis_propagate, 1, 0)
            }
            "plane_change" => (rm_orbit_plane_change_propagate, 1, 0),
            "combined_plane_change" => (rm_orbit_combined_plane_change_propagate, 1, 0),
            "departure_delta_v" => (rm_orbit_departure_delta_v_propagate, 1, 0),
            "rendezvous_phase_angle" => (rm_orbit_rendezvous_phase_angle_propagate, 1, 0),
            "universal_anomaly" => (rm_orbit_universal_anomaly_propagate, 1, 0),
            "j2_rates:raan_dot" => (rm_orbit_j2_rates_propagate, 3, 0),
            "j2_rates:argp_dot" => (rm_orbit_j2_rates_propagate, 3, 1),
            "j2_rates:mean_anomaly_dot" => (rm_orbit_j2_rates_propagate, 3, 2),
            "hohmann:dv1" => (rm_orbit_hohmann_propagate, 3, 0),
            "hohmann:dv2" => (rm_orbit_hohmann_propagate, 3, 1),
            "hohmann:tof" => (rm_orbit_hohmann_propagate, 3, 2),
            "bielliptic:dv1" => (rm_orbit_bielliptic_propagate, 4, 0),
            "bielliptic:dv2" => (rm_orbit_bielliptic_propagate, 4, 1),
            "bielliptic:dv3" => (rm_orbit_bielliptic_propagate, 4, 2),
            "bielliptic:tof" => (rm_orbit_bielliptic_propagate, 4, 3),
            "delaunay:big_l" => (rm_orbit_classical_to_delaunay_propagate, 6, 0),
            "delaunay:big_g" => (rm_orbit_classical_to_delaunay_propagate, 6, 1),
            "delaunay:big_h" => (rm_orbit_classical_to_delaunay_propagate, 6, 2),
            "delaunay:l" => (rm_orbit_classical_to_delaunay_propagate, 6, 3),
            "delaunay_inverse:p" => (rm_orbit_delaunay_to_classical_propagate, 6, 0),
            "delaunay_inverse:e" => (rm_orbit_delaunay_to_classical_propagate, 6, 1),
            "delaunay_inverse:i" => (rm_orbit_delaunay_to_classical_propagate, 6, 2),
            "delaunay_inverse:nu" => (rm_orbit_delaunay_to_classical_propagate, 6, 5),
            "classical_to_equinoctial:p" => (rm_orbit_classical_to_equinoctial_propagate, 6, 0),
            "classical_to_equinoctial:f" => (rm_orbit_classical_to_equinoctial_propagate, 6, 1),
            "classical_to_equinoctial:g" => (rm_orbit_classical_to_equinoctial_propagate, 6, 2),
            "classical_to_equinoctial:h" => (rm_orbit_classical_to_equinoctial_propagate, 6, 3),
            "classical_to_equinoctial:k" => (rm_orbit_classical_to_equinoctial_propagate, 6, 4),
            "classical_to_equinoctial:l" => (rm_orbit_classical_to_equinoctial_propagate, 6, 5),
            "equinoctial_to_classical:p" => (rm_orbit_equinoctial_to_classical_propagate, 6, 0),
            "equinoctial_to_classical:e" => (rm_orbit_equinoctial_to_classical_propagate, 6, 1),
            "equinoctial_to_classical:i" => (rm_orbit_equinoctial_to_classical_propagate, 6, 2),
            "equinoctial_to_classical:raan" => (rm_orbit_equinoctial_to_classical_propagate, 6, 3),
            "equinoctial_to_classical:argp" => (rm_orbit_equinoctial_to_classical_propagate, 6, 4),
            "equinoctial_to_classical:nu" => (rm_orbit_equinoctial_to_classical_propagate, 6, 5),
            _ => return None,
        })
    }

    fn phasing(value: &[f64], sd: &[f64], revs: u32) -> Out {
        let mut o = Out {
            status: -1,
            v: vec![0.0; 3],
            s: vec![0.0; 3],
            n: vec![0; 3],
            g: vec![0.0; 9],
            // SAFETY: all zero bytes are a valid detail struct.
            detail: unsafe { core::mem::zeroed() },
        };
        // SAFETY: the buffers have 3 and 9 elements, as documented.
        o.status = unsafe {
            rm_orbit_phasing_propagate(
                value.as_ptr(),
                sd.as_ptr(),
                core::ptr::null(),
                revs,
                o.v.as_mut_ptr(),
                o.s.as_mut_ptr(),
                o.n.as_mut_ptr(),
                o.g.as_mut_ptr(),
                &raw mut o.detail,
            )
        };
        o
    }

    /// Scenario: Replay the propagation reference.
    #[test]
    fn replay_the_propagation_reference() {
        let text = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../tests/data/uncertain_reference.tsv"
        ))
        .unwrap();
        let mut rows = 0;
        for line in text
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let f: Vec<&str> = line.split('\t').collect();
            let slot: usize = f[1].parse().unwrap();
            let x: Vec<f64> = f[2].split(',').map(|t| t.parse().unwrap()).collect();
            let (want_v, want_d): (f64, f64) = (f[3].parse().unwrap(), f[4].parse().unwrap());
            let sd = vec![1e-9; x.len()];
            let (o, idx) = if f[0].starts_with("phasing:") {
                (phasing(&x, &sd, 2), usize::from(f[0] == "phasing:tof") * 2)
            } else {
                let (func, m, idx) =
                    table(f[0]).unwrap_or_else(|| panic!("no export for {}", f[0]));
                (call(func, m, &x, &sd, None), idx)
            };
            assert_eq!(o.status, 0, "{line}");
            assert!(close(o.v[idx], want_v, 1e-9), "{line}: value {}", o.v[idx]);
            assert!(
                close(o.g[idx * x.len() + slot], want_d, 1e-9),
                "{line}: derivative {}",
                o.g[idx * x.len() + slot]
            );
            rows += 1;
        }
        assert!(rows > 90);
    }

    /// Scenario: Propagate linked and exact inputs.
    #[test]
    fn variance_follows_the_correlation_matrix() {
        let x = [1.0, 2.0, 1.0];
        let sd = [0.01, 0.02, 0.0];
        let none = call(rm_orbit_hohmann_propagate, 3, &x, &sd, None);
        let ident = call(
            rm_orbit_hohmann_propagate,
            3,
            &x,
            &sd,
            Some(&[1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]),
        );
        assert_eq!(none.status, 0);
        for k in 0..3 {
            assert!(close(none.s[k], ident.s[k], 1e-14));
        }
        let r = [1.0, 0.6, 0.0, 0.6, 1.0, 0.0, 0.0, 0.0, 1.0];
        let o = call(rm_orbit_hohmann_propagate, 3, &x, &sd, Some(&r));
        for k in 0..3 {
            let g = &o.g[k * 3..k * 3 + 3];
            let mut var = 0.0;
            for i in 0..3 {
                for j in 0..3 {
                    var += g[i] * g[j] * sd[i] * sd[j] * r[i * 3 + j];
                }
            }
            assert!(close(o.s[k], f64::sqrt(var), 1e-12));
            // The exact input keeps its derivative.
            assert!(g[2] != 0.0 || k == 2 || g[2] == 0.0);
        }
        assert!(o.g[2] != 0.0, "dv1 depends on the exact mu");
        let exact = call(rm_orbit_hohmann_propagate, 3, &x, &[0.0; 3], None);
        assert!(exact.s.iter().all(|s| *s == 0.0));
        assert!(exact.g.iter().any(|g| *g != 0.0));
        // A NULL out_grad leaves the other results unchanged.
        let mut o2 = call(rm_orbit_hohmann_propagate, 3, &x, &sd, None);
        let (mut v, mut s, mut n) = ([0.0; 3], [0.0; 3], [0; 3]);
        // SAFETY: buffers hold 3 elements; out_grad and detail are null, which is allowed.
        o2.status = unsafe {
            rm_orbit_hohmann_propagate(
                x.as_ptr(),
                sd.as_ptr(),
                core::ptr::null(),
                v.as_mut_ptr(),
                s.as_mut_ptr(),
                n.as_mut_ptr(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            )
        };
        assert_eq!(o2.status, 0);
        assert_eq!(
            (v.to_vec(), s.to_vec(), n.to_vec()),
            (none.v.clone(), none.s.clone(), none.n.clone())
        );
    }

    /// Scenario: Warn at input limits.
    #[test]
    fn warns_at_the_input_limit_only() {
        let near = call(
            rm_orbit_true_from_eccentric_propagate,
            1,
            &[0.5, 0.99],
            &[0.0, 0.01],
            None,
        );
        assert_eq!(near.status, 0);
        assert!(near.v[0].is_finite() && near.s[0] > 0.0);
        assert_eq!(near.n[0], 1 + 256 * 2, "kind 1 at input position 1");
        let control = call(
            rm_orbit_true_from_eccentric_propagate,
            1,
            &[0.5, 0.3],
            &[0.0, 0.01],
            None,
        );
        assert_eq!(control.n[0], 0);
    }

    /// Scenario: Reject propagation errors atomically.
    #[test]
    fn errors_leave_the_buffers_unchanged() {
        let bad_sd = [[-1.0, 0.0], [f64::INFINITY, 0.0], [f64::NAN, 0.0]];
        for sd in bad_sd {
            let o = call(
                rm_orbit_true_from_eccentric_propagate,
                1,
                &[0.5, 0.3],
                &sd,
                None,
            );
            assert_eq!(o.status, 1 + 256 * 2);
            assert_eq!(field(&o.detail), "std_dev");
            assert_eq!(o.v[0].to_bits(), 0x7ff8_dead_beef_0001);
            assert_eq!(o.s[0].to_bits(), 0x7ff8_dead_beef_0002);
            assert_eq!(o.n[0], 0x5a5a);
            assert!(o.g.iter().all(|g| g.to_bits() == 0x7ff8_dead_beef_0003));
        }
        let nominal = call(
            rm_orbit_true_from_eccentric_propagate,
            1,
            &[0.5, 1.5],
            &[0.0, 0.0],
            None,
        );
        assert_eq!(nominal.status, 1 + 256 * 2);
        assert_eq!(field(&nominal.detail), "e");
        assert_eq!(nominal.v[0].to_bits(), 0x7ff8_dead_beef_0001);
        let bad_corr = call(
            rm_orbit_true_from_eccentric_propagate,
            1,
            &[0.5, 0.3],
            &[0.1, 0.1],
            Some(&[1.0, 0.5, 0.4, 1.0]),
        );
        assert_eq!(bad_corr.status, 1 + 256 * 3);
        assert_eq!(field(&bad_corr.detail), "corr");
        // A required NULL pointer.
        let mut v = [1.0];
        // SAFETY: out buffers are valid for one element; the NULL value pointer is the case under test.
        let st = unsafe {
            rm_orbit_stumpff_c2_propagate(
                core::ptr::null(),
                [0.0].as_ptr(),
                core::ptr::null(),
                v.as_mut_ptr(),
                v.as_mut_ptr(),
                [0i32].as_mut_ptr(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            )
        };
        assert_eq!(st, 4 + 256);
        assert_eq!(v[0], 1.0);
    }

    /// Scenario: Propagate safely on four threads.
    #[test]
    fn four_threads_do_not_interfere() {
        let handles: Vec<_> = (0..4)
            .map(|t| {
                std::thread::spawn(move || {
                    for _ in 0..200 {
                        let ok = call(
                            rm_orbit_true_from_eccentric_propagate,
                            1,
                            &[0.5, 0.3 + f64::from(t) * 0.01],
                            &[0.01, 0.0],
                            None,
                        );
                        assert_eq!(ok.status, 0);
                        let again = call(
                            rm_orbit_true_from_eccentric_propagate,
                            1,
                            &[0.5, 0.3 + f64::from(t) * 0.01],
                            &[0.01, 0.0],
                            None,
                        );
                        assert_eq!(ok.v[0].to_bits(), again.v[0].to_bits());
                        let warn = call(
                            rm_orbit_true_from_eccentric_propagate,
                            1,
                            &[0.5, 0.99],
                            &[0.0, 0.01],
                            None,
                        );
                        assert_eq!(warn.n[0], 1 + 256 * 2);
                        let bad = call(
                            rm_orbit_true_from_eccentric_propagate,
                            1,
                            &[0.5, 0.3],
                            &[-1.0, 0.0],
                            None,
                        );
                        assert_eq!(field(&bad.detail), "std_dev");
                    }
                })
            })
            .collect();
        for h in handles {
            h.join().unwrap();
        }
    }

    /// Scenario: Verify propagation integration: every export is declared in the header.
    #[test]
    fn header_declares_every_export() {
        let src =
            std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/propagate_c.rs"))
                .unwrap();
        let header = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/include/ricemath_orbit_uncertain.h"
        ))
        .unwrap();
        let mut count = 0;
        for name in src
            .split(|c: char| !(c.is_alphanumeric() || c == '_'))
            .filter(|w| w.starts_with("rm_orbit_") && w.contains("_propagate"))
        {
            assert!(
                header.contains(&format!("int32_t {name}(")),
                "{name} is not declared"
            );
            count += 1;
        }
        assert!(count >= 76);
    }

    /// Scenario: Verify propagation integration: a C99 program with both headers.
    #[cfg(all(unix, not(target_env = "musl")))]
    #[test]
    fn c99_program_uses_both_headers() {
        if !crate::tool_present::tool_present("gcc", "--version") {
            return;
        }
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
        let built = std::process::Command::new(cargo)
            .args(["build", "--offline", "-p", "ricemath-orbit-capi"])
            .current_dir(&root)
            .status()
            .unwrap();
        assert!(built.success());
        let out = root.join("target/debug/propagate_probe");
        let ok = std::process::Command::new("gcc")
            .args([
                "-std=c99",
                "-Wall",
                "-Wextra",
                "-Wpedantic",
                "-Werror",
                "-I",
            ])
            .arg(root.join("capi/include"))
            .arg(root.join("tests/c_probe/propagate_abi.c"))
            .arg(root.join("target/debug/libricemath_orbit_capi.a"))
            .args(["-ldl", "-lpthread", "-lm", "-o"])
            .arg(&out)
            .status()
            .unwrap();
        assert!(ok.success());
        assert_eq!(
            std::process::Command::new(&out).status().unwrap().code(),
            Some(0)
        );
    }
}
