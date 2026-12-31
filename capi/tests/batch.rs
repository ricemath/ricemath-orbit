//! Given C column buffers, batch calls preserve scalar bits and report row details.
use ricemath_orbit::Error;
use ricemath_orbit_capi::*;

type Binary = unsafe extern "C" fn(
    *const f64,
    u64,
    *const f64,
    u64,
    *mut f64,
    u64,
    *mut RmOrbitErrorDetail,
) -> i32;
type Scalar = fn(f64, f64) -> Result<f64, Error>;

fn detail() -> RmOrbitErrorDetail {
    RmOrbitErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}

fn calls() -> [(Binary, Scalar); 3] {
    [
        (
            rm_orbit_eccentric_from_mean_batch,
            ricemath_orbit::eccentric_from_mean,
        ),
        (
            rm_orbit_true_from_mean_batch,
            ricemath_orbit::true_from_mean,
        ),
        (
            rm_orbit_cr3bp_angular_rate_batch,
            ricemath_orbit::three_body::cr3bp_angular_rate,
        ),
    ]
}

#[test]
fn binary_buffers_bits_errors_lengths_and_nulls() -> Result<(), Box<dyn core::error::Error>> {
    for (call, scalar) in calls() {
        for n in [0_u16, 1, 63, 64, 65, 200] {
            let a: Vec<_> = (0..n).map(|i| 0.25 + f64::from(i) / 256.0).collect();
            let b = vec![0.4; usize::from(n)];
            let mut out = vec![0.0_f64; usize::from(n)];
            let mut d = detail();
            // SAFETY: live disjoint buffers with matching lengths and aligned detail storage.
            assert_eq!(
                // SAFETY: buffers are live and disjoint; stated lengths fit; null is validated before access.
                unsafe {
                    call(
                        a.as_ptr(),
                        u64::from(n),
                        b.as_ptr(),
                        u64::from(n),
                        out.as_mut_ptr(),
                        u64::from(n),
                        &raw mut d,
                    )
                },
                0
            );
            assert_eq!(d.set, 0);
            for ((&a, &b), actual) in a.iter().zip(&b).zip(&out) {
                assert_eq!(actual.to_bits(), scalar(a, b)?.to_bits());
            }
        }
        for bad in [f64::NAN, f64::INFINITY, -1.0] {
            let a = [0.25; 3];
            let b = [0.4, bad, 0.4];
            let mut out = [0.0_f64; 3];
            let mut d = detail();
            // SAFETY: live disjoint three-element buffers and aligned detail.
            let code = unsafe {
                call(
                    a.as_ptr(),
                    3,
                    b.as_ptr(),
                    3,
                    out.as_mut_ptr(),
                    3,
                    &raw mut d,
                )
            };
            assert_eq!(code, 1 + 256 * 3);
            assert_eq!(d.index, 1);
            assert_eq!(d.set, RM_ORBIT_DETAIL_INDEX);
            assert!(out[1].is_nan());
            assert_eq!(out[0].to_bits(), scalar(a[0], b[0])?.to_bits());
            assert_eq!(out[2].to_bits(), scalar(a[2], b[2])?.to_bits());
        }
    }
    Ok(())
}

#[test]
fn binary_lengths_and_nulls() {
    for (call, _) in calls() {
        for (na, nb, no, position) in [(1, 2, 2, 0), (2, 1, 2, 2), (2, 2, 1, 0)] {
            let a = [0.25; 2];
            let b = [0.4; 2];
            let mut out = [42.0_f64; 2];
            let mut d = detail();
            // SAFETY: all lengths fit the respective live buffers; all storage is disjoint.
            assert_eq!(
                // SAFETY: buffers are live and disjoint; stated lengths fit; null is validated before access.
                unsafe {
                    call(
                        a.as_ptr(),
                        na,
                        b.as_ptr(),
                        nb,
                        out.as_mut_ptr(),
                        no,
                        &raw mut d,
                    )
                },
                1 + 256 * (position + 1)
            );
            assert_eq!(d.set, RM_ORBIT_DETAIL_EXPECTED | RM_ORBIT_DETAIL_FOUND);
            assert!(out.iter().all(|x| x.to_bits() == 42.0_f64.to_bits()));
        }
        // SAFETY: empty buffers accept null, and null detail is allowed.
        assert_eq!(
            // SAFETY: buffers are live and disjoint; stated lengths fit; null is validated before access.
            unsafe {
                call(
                    core::ptr::null(),
                    0,
                    core::ptr::null(),
                    0,
                    core::ptr::null_mut(),
                    0,
                    core::ptr::null_mut(),
                )
            },
            0
        );
        let a = [0.25];
        let b = [0.4];
        let mut out = [42.0_f64];
        for (pa, pb, po, position) in [
            (core::ptr::null(), b.as_ptr(), out.as_mut_ptr(), 0),
            (a.as_ptr(), core::ptr::null(), out.as_mut_ptr(), 2),
            (a.as_ptr(), b.as_ptr(), core::ptr::null_mut(), 4),
        ] {
            // SAFETY: nonnull buffers are valid; null buffers are rejected before access.
            assert_eq!(
                // SAFETY: buffers are live and disjoint; stated lengths fit; null is validated before access.
                unsafe { call(pa, 1, pb, 1, po, 1, core::ptr::null_mut()) },
                4 + 256 * (position + 1)
            );
        }
    }
}

#[test]
fn unary_buffers_bits_errors_and_lengths() -> Result<(), Error> {
    for n in [0_u16, 1, 63, 64, 65, 200] {
        let a: Vec<_> = (0..n).map(|i| 0.25 + f64::from(i) / 256.0).collect();
        let mut out = vec![0.0_f64; usize::from(n)];
        // SAFETY: disjoint live buffers of the stated lengths; null detail is allowed.
        assert_eq!(
            // SAFETY: buffers are live and disjoint; stated lengths fit; null is validated before access.
            unsafe {
                rm_orbit_stumpff_c2_batch(
                    a.as_ptr(),
                    u64::from(n),
                    out.as_mut_ptr(),
                    u64::from(n),
                    core::ptr::null_mut(),
                )
            },
            0
        );
        for (&a, out) in a.iter().zip(&out) {
            assert_eq!(out.to_bits(), ricemath_orbit::stumpff_c2(a)?.to_bits());
        }
    }
    for bad in [f64::NAN, f64::INFINITY, -1e300] {
        let a = [0.25, bad, 0.5];
        let mut out = [0.0_f64; 3];
        let mut d = detail();
        // SAFETY: live disjoint buffers and aligned detail.
        let code =
            // SAFETY: buffers are live and disjoint; stated lengths fit; null is validated before access.
            unsafe { rm_orbit_stumpff_c2_batch(a.as_ptr(), 3, out.as_mut_ptr(), 3, &raw mut d) };
        assert_ne!(code, 0);
        assert_eq!(d.index, 1);
        assert!(out[1].is_nan());
        assert_eq!(
            out[2].to_bits(),
            ricemath_orbit::stumpff_c2(a[2])?.to_bits()
        );
    }
    for (na, no) in [(1, 2), (2, 1)] {
        let a = [0.25; 2];
        let mut out = [42.0_f64; 2];
        let mut d = detail();
        // SAFETY: each stated length fits its live buffer.
        assert_ne!(
            // SAFETY: buffers are live and disjoint; stated lengths fit; null is validated before access.
            unsafe { rm_orbit_stumpff_c2_batch(a.as_ptr(), na, out.as_mut_ptr(), no, &raw mut d) },
            0
        );
        assert!(out.iter().all(|x| x.to_bits() == 42.0_f64.to_bits()));
    }
    Ok(())
}
