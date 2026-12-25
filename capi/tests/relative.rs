//! Given the relative-motion and low-thrust exports, when they run on the reference inputs of the Rust
//! tests, then they equal the Rust functions bit for bit, and one invalid input gives a named status.
use ricemath_orbit::{low_thrust as lt, relative as rel};
use ricemath_orbit_capi::*;

const INCL: f64 = 0.497_418_836_818_383_9;
const OMEGA: f64 = 7.292_115e-5;
const MU: f64 = 398_600.441_8;

#[test]
fn exports_equal_rust_functions() {
    let d = core::ptr::null_mut();
    let (mut s, mut m, mut x) = (
        RmOrbitState {
            r: [0.0; 3],
            v: [0.0; 3],
        },
        [0.0f64; 36],
        0.0f64,
    );
    let input = RmOrbitState {
        r: [100.0, -250.0, 40.0],
        v: [0.2, -0.1, 0.05],
    };
    // SAFETY: valid aligned pointers; detail is null, which is allowed.
    let a = unsafe { rm_orbit_cw_propagate(&raw const input, 0.00113, 1700.0, &raw mut s, d) };
    // SAFETY: valid aligned pointers; detail is null, which is allowed.
    let b = unsafe { rm_orbit_cw_state_transition(0.00113, 1700.0, &raw mut m, d) };
    // SAFETY: valid aligned pointers; detail is null, which is allowed.
    let c = unsafe { rm_orbit_edelbaum_delta_v(7.726, 3.0747, INCL, &raw mut x, d) };
    assert_eq!((a, b, c), (0, 0, 0));
    let (r, v) = rel::cw_propagate(input.r, input.v, 0.00113, 1700.0).unwrap();
    assert_eq!((s.r, s.v), (r, v));
    let mm = rel::cw_state_transition(0.00113, 1700.0).unwrap();
    assert_eq!(m[7], mm[1][1]);
    assert_eq!(m[3], mm[0][3]);
    assert_eq!(x, lt::edelbaum_delta_v(7.726, 3.0747, INCL).unwrap());
    let mut t = RmOrbitLambert {
        v1: [0.0; 3],
        v2: [0.0; 3],
    };
    let (mut y, mut z) = (0.0f64, 0.0f64);
    // SAFETY: valid aligned pointers; detail is null, which is allowed.
    let e = unsafe { rm_orbit_cw_two_impulse(&raw const input, 0.00113, 2000.0, &raw mut t, d) };
    // SAFETY: valid aligned pointers; detail is null, which is allowed.
    let f =
        unsafe { rm_orbit_repeat_ground_track_semi_major_axis(15, 1, OMEGA, MU, &raw mut y, d) };
    // SAFETY: valid aligned pointers; detail is null, which is allowed.
    let g = unsafe { rm_orbit_hill_drift_rate(0.00113, 1.0, &raw mut z, d) };
    assert_eq!((e, f, g), (0, 0, 0));
    let (b1, b2) = rel::cw_two_impulse(input.r, input.v, 0.00113, 2000.0).unwrap();
    assert_eq!((t.v1, t.v2), (b1, b2));
    assert_eq!(
        y,
        lt::repeat_ground_track_semi_major_axis(15, 1, OMEGA, MU).unwrap()
    );
    assert_eq!(z, rel::hill_drift_rate(0.00113, 1.0).unwrap());
}

#[test]
fn invalid_input_names_the_argument() {
    let mut detail = core::mem::MaybeUninit::<RmOrbitErrorDetail>::zeroed();
    let mut x = 0.0f64;
    // SAFETY: valid aligned pointers.
    let status =
        unsafe { rm_orbit_constant_acceleration_time(1.0, -1.0, &raw mut x, detail.as_mut_ptr()) };
    assert_eq!(status, 1 + 256 * 2);
    // SAFETY: null pointers are checked by the export and give an error status.
    let status = unsafe {
        rm_orbit_cw_propagate(
            core::ptr::null(),
            0.001,
            1.0,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        )
    };
    assert_ne!(status, 0);
}
