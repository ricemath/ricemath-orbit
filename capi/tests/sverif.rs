//! Binding regression for unresolved collinear Lagrange points.

use core::{ffi::CStr, ptr};
use ricemath_orbit_capi::{
    RM_ORBIT_NO_VALUE, RmOrbitErrorDetail, RmOrbitLagrange, rm_orbit_lagrange_points,
    rm_orbit_lagrange_points_f32,
};

macro_rules! check {
    ($case:ident, $scalar:ty, $call:ident) => {
        fn $case() {
            let sentinel = RmOrbitLagrange {
                l1: [123.0; 3],
                l2: [123.0; 3],
                l3: [123.0; 3],
                l4: [123.0; 3],
                l5: [123.0; 3],
            };
            let mut output: RmOrbitLagrange<$scalar> = sentinel;
            let mut detail = RmOrbitErrorDetail {
                code: 0,
                set: 0,
                expected: 0,
                found: 0,
                index: 0,
                expected_value: 0.0,
                found_value: 0.0,
                field: [0; 32],
                reason: [0; 128],
            };
            for mass in [<$scalar>::MIN_POSITIVE, <$scalar>::from_bits(1)] {
                // SAFETY: both pointers refer to live, aligned writable structs.
                let status = unsafe { $call(mass, &raw mut output, &raw mut detail) };
                assert_eq!(status, RM_ORBIT_NO_VALUE);
                assert_eq!(detail.code, status);
                assert_eq!(detail.set, 0);
                // SAFETY: the boundary zero-terminates its fixed-size reason field.
                let reason = unsafe { CStr::from_ptr(detail.reason.as_ptr()) };
                assert!(reason.to_str().unwrap().contains("coordinate resolution"));
                for point in [output.l1, output.l2, output.l3, output.l4, output.l5] {
                    assert!(
                        point
                            .into_iter()
                            .all(|x| x.to_bits() == <$scalar>::from(123_u16).to_bits())
                    );
                }
                // SAFETY: output is valid writable storage and null detail is permitted.
                let without_detail = unsafe { $call(mass, &raw mut output, ptr::null_mut()) };
                assert_eq!(without_detail, status);
            }
            // SAFETY: both pointers refer to live, aligned writable structs.
            assert_eq!(unsafe { $call(0.5, &raw mut output, &raw mut detail) }, 0);
            assert_eq!(detail.code, 0);
            assert!(output.l2[0] > 0.5);
        }
    };
}

check!(check_f32, f32, rm_orbit_lagrange_points_f32);
check!(check_f64, f64, rm_orbit_lagrange_points);

/// Given an unresolved mass ratio, when the C boundary is called, then output is
/// untouched, details report `NoValue`, and a later valid call succeeds.
#[test]
fn unresolved_lagrange_points_preserve_output_and_recover() {
    check_f32();
    check_f64();
}
