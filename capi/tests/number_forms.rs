//! The C number forms follow the shared list and keep the boundary contract.
use std::process::Command;

#[test]
fn number_form_inventory_is_complete_and_current() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let status = Command::new("python3")
        .args(["-I", "tools/gen_capi_number_forms.py", "--check"])
        .current_dir(root)
        .status()
        .unwrap();
    assert!(status.success());
}

#[test]
fn exact_results_keep_large_integers_and_report_abi_overflow() {
    use ricemath_orbit_capi::*;
    let mut out = RmRatio { num: 17, den: 19 };
    let big = 9_007_199_254_740_993_i64;
    // SAFETY: output is aligned and writable, with null detail.
    assert_eq!(
        // SAFETY: all nonnull pointers refer to aligned, disjoint live storage.
        unsafe {
            rm_orbit_constant_acceleration_time_i64(big, 1, &raw mut out, core::ptr::null_mut())
        },
        0
    );
    assert_eq!(out, RmRatio { num: big, den: 1 });
    let saved = out;
    // SAFETY: output is aligned and writable, with null detail.
    assert_eq!(
        // SAFETY: all nonnull pointers refer to aligned, disjoint live storage.
        unsafe {
            rm_orbit_constant_acceleration_time_ratio(
                RmRatio {
                    num: i64::MAX,
                    den: 1,
                },
                RmRatio { num: 1, den: 2 },
                &raw mut out,
                core::ptr::null_mut(),
            )
        },
        RM_ORBIT_NO_VALUE
    );
    assert_eq!(out, saved);
    // SAFETY: output is aligned and writable, with null detail.
    assert_eq!(
        // SAFETY: all nonnull pointers refer to aligned, disjoint live storage.
        unsafe {
            rm_orbit_constant_acceleration_time_ratio(
                RmRatio {
                    num: 1,
                    den: i64::MAX,
                },
                RmRatio { num: 2, den: 1 },
                &raw mut out,
                core::ptr::null_mut(),
            )
        },
        RM_ORBIT_NO_VALUE
    );
    assert_eq!(out, saved);
}

#[test]
fn rounded_inputs_are_checked_after_reduction_and_output_is_untouched() {
    use ricemath_orbit_capi::*;
    let mut out = 123.0_f64;
    let mut detail = core::mem::MaybeUninit::<RmOrbitErrorDetail>::uninit();
    // SAFETY: output and detail are aligned, writable and disjoint.
    let code = unsafe {
        rm_orbit_stumpff_c2_ratio(
            RmRatio {
                num: 9_007_199_254_740_993,
                den: -1,
            },
            &raw mut out,
            detail.as_mut_ptr(),
        )
    };
    assert_eq!(code, 257);
    assert_eq!(out.to_bits(), 123.0_f64.to_bits());
    // SAFETY: the call always initializes a nonnull detail.
    let detail = unsafe { detail.assume_init() };
    assert_eq!(detail.code, code);
    assert_eq!(detail.set, 0);
    // SAFETY: output is aligned and writable, with null detail.
    assert_eq!(
        // SAFETY: all nonnull pointers refer to aligned, disjoint live storage.
        unsafe {
            rm_orbit_stumpff_c2_ratio(
                RmRatio { num: 0, den: -2 },
                &raw mut out,
                core::ptr::null_mut(),
            )
        },
        0
    );
    assert_eq!(out.to_bits(), 0.5_f64.to_bits());
    // SAFETY: null output is accepted and checked before invalid input.
    assert_eq!(
        // SAFETY: all nonnull pointers refer to aligned, disjoint live storage.
        unsafe {
            rm_orbit_stumpff_c2_ratio(
                RmRatio { num: 1, den: 0 },
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            )
        },
        516
    );
}

#[test]
fn float_overflow_is_an_error_and_double_keeps_the_value() {
    use ricemath_orbit_capi::*;
    let mut out = 17.0_f32;
    // SAFETY: output is aligned and writable, with null detail.
    let code = unsafe {
        rm_orbit_constant_acceleration_time_f32(f32::MAX, 0.5, &raw mut out, core::ptr::null_mut())
    };
    assert_ne!(code, 0);
    assert_eq!(out.to_bits(), 17.0_f32.to_bits());
    let mut wide = 0.0;
    // SAFETY: output is aligned and writable, with null detail.
    assert_eq!(
        // SAFETY: all nonnull pointers refer to aligned, disjoint live storage.
        unsafe {
            rm_orbit_constant_acceleration_time(
                f64::from(f32::MAX),
                0.5,
                &raw mut wide,
                core::ptr::null_mut(),
            )
        },
        0
    );
    assert!(wide > f64::from(f32::MAX));
}

#[test]
fn python_linker_keeps_every_c_number_form() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let status = Command::new("python3")
        .args(["-I", "tools/gen_keep.py", "--check"])
        .current_dir(root)
        .status()
        .unwrap();
    assert!(status.success());
}

#[test]
fn csharp_uncertainty_generator_keeps_formatted_source() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let status = Command::new("python3")
        .args(["-I", "tools/gen_csharp_uncertain.py", "--check"])
        .current_dir(root)
        .status()
        .unwrap();
    assert!(status.success());
}
