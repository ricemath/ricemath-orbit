//! Tests for the `right_branch` argument of the multi-revolution Lambert export.
use ricemath_orbit::{Direction, lambert::lambert_multi};
use ricemath_orbit_capi::{
    RM_ORBIT_INVALID_INPUT, RM_ORBIT_OK, RmOrbitErrorDetail, RmOrbitLambert,
};

const R1: [f64; 3] = [7000.0, 0.0, 0.0];
const R2: [f64; 3] = [0.0, 8000.0, 0.0];
const MU: f64 = 398_600.441_8;
const TOF: f64 = 20_000.0;

fn call(branch: i32) -> (i32, RmOrbitLambert<f64>, RmOrbitErrorDetail) {
    let (r1, r2) = (R1, R2);
    let mut out = RmOrbitLambert {
        v1: [123.0; 3],
        v2: [123.0; 3],
    };
    // SAFETY: all-zero bits are a valid detail struct (integers, floats, c_char arrays).
    let mut detail: RmOrbitErrorDetail = unsafe { core::mem::zeroed() };
    // SAFETY: inputs, output and detail point to live, aligned, disjoint locals.
    let code = unsafe {
        ricemath_orbit_capi::rm_orbit_lambert_multi(
            &raw const r1,
            &raw const r2,
            TOF,
            MU,
            0,
            1,
            branch,
            &raw mut out,
            &raw mut detail,
        )
    };
    (code, out, detail)
}

fn text(chars: &[core::ffi::c_char]) -> String {
    let bytes: Vec<u8> = chars
        .iter()
        .take_while(|c| **c != 0)
        .map(|c| c.to_ne_bytes()[0])
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

#[test]
fn branch_zero_and_one_match_core() {
    let mut results = Vec::new();
    for (code, right) in [(0, false), (1, true)] {
        let core = lambert_multi(R1, R2, TOF, MU, Direction::Prograde, 1, right).expect("core");
        let (status, out, _) = call(code);
        assert_eq!(status, RM_ORBIT_OK);
        assert_eq!(out.v1.map(f64::to_bits), core.v1.map(f64::to_bits));
        assert_eq!(out.v2.map(f64::to_bits), core.v2.map(f64::to_bits));
        results.push(out.v1.map(f64::to_bits));
    }
    assert_ne!(
        results[0], results[1],
        "branches must differ for this input"
    );
}

#[test]
fn branch_out_of_range_is_invalid_input() {
    for bad in [2, -1, i32::MAX, i32::MIN] {
        let (status, _, detail) = call(bad);
        assert_eq!(status & 255, RM_ORBIT_INVALID_INPUT);
        assert_eq!(status >> 8, 7, "position 6 packed as 7");
        assert_eq!(detail.code, status);
        assert_eq!(text(&detail.field), "right_branch");
    }
}
