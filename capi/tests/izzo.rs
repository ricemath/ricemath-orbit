//! The C ABI of the Izzo Lambert exports agrees bit for bit with the Rust core.
use ricemath_orbit::{
    Direction,
    lambert_izzo::{lambert_izzo, lambert_izzo_multi},
};
use ricemath_orbit_capi::{RM_ORBIT_INVALID_INPUT, RM_ORBIT_OK, RmOrbitLambert};

const R1: [f64; 3] = [7000.0, 0.0, 0.0];
const R2: [f64; 3] = [0.0, 8000.0, 0.0];
const MU: f64 = 398_600.441_8;
const R1_F32: [f32; 3] = [7000.0, 0.0, 0.0];
const R2_F32: [f32; 3] = [0.0, 8000.0, 0.0];
const MU_F32: f32 = 398_600.44;

fn zero<T: Copy + Default>() -> RmOrbitLambert<T> {
    RmOrbitLambert {
        v1: [T::default(); 3],
        v2: [T::default(); 3],
    }
}

/// Given one transfer, when `rm_orbit_lambert_izzo` runs, then the f64 bits equal the core result.
#[test]
fn single_revolution_matches_core() {
    let (r1, r2) = (R1, R2);
    let mut out = zero::<f64>();
    // SAFETY: pointers refer to live, aligned locals; detail is null (allowed).
    let code = unsafe {
        ricemath_orbit_capi::rm_orbit_lambert_izzo(
            &raw const r1,
            &raw const r2,
            3000.0,
            MU,
            0,
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, RM_ORBIT_OK);
    let want = lambert_izzo(R1, R2, 3000.0, MU, Direction::Prograde).expect("core");
    assert_eq!(out.v1.map(f64::to_bits), want.v1.map(f64::to_bits));
    assert_eq!(out.v2.map(f64::to_bits), want.v2.map(f64::to_bits));
    let (n1, n2) = (R1_F32, R2_F32);
    let mut narrow = zero::<f32>();
    // SAFETY: as above.
    let code = unsafe {
        ricemath_orbit_capi::rm_orbit_lambert_izzo_f32(
            &raw const n1,
            &raw const n2,
            3000.0,
            MU_F32,
            0,
            &raw mut narrow,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, RM_ORBIT_OK);
    for k in 0..3 {
        assert!((f64::from(narrow.v1[k]) - want.v1[k]).abs() <= 1e-3 * (want.v1[k].abs() + 1e-3));
    }
}

/// Given a multi-revolution transfer, when both branches run, then f64 bits equal the core, f32
/// agrees to single precision, and a bad branch is invalid input at position 6.
#[test]
fn multi_revolution_matches_core() {
    let (r1, r2) = (R1, R2);
    for right in [0, 1] {
        let mut out = zero::<f64>();
        // SAFETY: pointers refer to live, aligned locals; detail is null.
        let code = unsafe {
            ricemath_orbit_capi::rm_orbit_lambert_izzo_multi(
                &raw const r1,
                &raw const r2,
                20_000.0,
                MU,
                0,
                1,
                right,
                &raw mut out,
                core::ptr::null_mut(),
            )
        };
        assert_eq!(code, RM_ORBIT_OK);
        let want = lambert_izzo_multi(R1, R2, 20_000.0, MU, Direction::Prograde, 1, right == 1)
            .expect("core");
        assert_eq!(out.v1.map(f64::to_bits), want.v1.map(f64::to_bits));
        assert_eq!(out.v2.map(f64::to_bits), want.v2.map(f64::to_bits));
        let (n1, n2) = (R1_F32, R2_F32);
        let mut narrow = zero::<f32>();
        // SAFETY: as above.
        let code = unsafe {
            ricemath_orbit_capi::rm_orbit_lambert_izzo_multi_f32(
                &raw const n1,
                &raw const n2,
                20_000.0,
                MU_F32,
                0,
                1,
                right,
                &raw mut narrow,
                core::ptr::null_mut(),
            )
        };
        assert_eq!(code, RM_ORBIT_OK);
        for k in 0..3 {
            assert!(
                (f64::from(narrow.v2[k]) - want.v2[k]).abs() <= 1e-2 * (want.v2[k].abs() + 1e-2)
            );
        }
    }
    let mut out = zero::<f64>();
    // SAFETY: as above.
    let code = unsafe {
        ricemath_orbit_capi::rm_orbit_lambert_izzo_multi(
            &raw const r1,
            &raw const r2,
            20_000.0,
            MU,
            0,
            1,
            2,
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, RM_ORBIT_INVALID_INPUT + 6 * 256 + 256);
}
