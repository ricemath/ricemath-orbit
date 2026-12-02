//! A thin, stateless C layer over `ricemath-orbit` with no allocation.
//!
//! Use one length unit and one time unit; `mu` has units length^3 / time^2.
//! Angles are in radians. Status codes are kind + 256 * (argument position + 1)
//! for a named invalid input or null pointer, and the kind alone otherwise.
//! Positions count all C arguments from zero. Success writes the output once;
//! errors leave it untouched. Null outputs are checked before evaluating inputs.
//! Strings have static lifetime and a trailing NUL. No error state is stored.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_orbit::{Direction, Error};

// The core functions return errors and do not panic. A static library is the last Rust artifact of a firmware image, so it must hold the handler. Firmware links one Rust static library only.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

/// Successful output.
pub const RM_ORBIT_OK: i32 = 0;
/// Invalid input.
pub const RM_ORBIT_INVALID_INPUT: i32 = 1;
/// No finite value exists.
pub const RM_ORBIT_NO_VALUE: i32 = 2;
/// Iteration did not converge.
pub const RM_ORBIT_NO_CONVERGENCE: i32 = 3;
/// A required pointer is null.
pub const RM_ORBIT_NULL_POINTER: i32 = 4;
/// A core call panicked.
pub const RM_ORBIT_PANIC: i32 = 5;
/// An unknown core error variant.
pub const RM_ORBIT_UNKNOWN_ERROR: i32 = 6;
/// Prograde direction.
pub const RM_ORBIT_DIRECTION_PROGRADE: i32 = 0;
/// Retrograde direction.
pub const RM_ORBIT_DIRECTION_RETROGRADE: i32 = 1;

/// Encode a core error, including the position of a named invalid input.
#[must_use]
pub fn error_code(e: &Error, inputs: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => {
            let position = inputs.iter().position(|input| input == name);
            let offset = position
                .and_then(|k| i32::try_from(k).ok())
                .and_then(|k| k.checked_add(1))
                .and_then(|k| k.checked_mul(256))
                .unwrap_or(0);
            RM_ORBIT_INVALID_INPUT + offset
        }
        Error::NoValue { .. } => RM_ORBIT_NO_VALUE,
        Error::NoConvergence { .. } => RM_ORBIT_NO_CONVERGENCE,
        _ => RM_ORBIT_UNKNOWN_ERROR,
    }
}

/// Convert a C direction code to the core direction.
///
/// # Errors
/// Returns an invalid input error named `direction` for codes other than 0 and 1.
pub fn direction(code: i32) -> Result<Direction, Error> {
    match code {
        RM_ORBIT_DIRECTION_PROGRADE => Ok(Direction::Prograde),
        RM_ORBIT_DIRECTION_RETROGRADE => Ok(Direction::Retrograde),
        _ => Err(Error::InvalidInput {
            name: "direction",
            reason: "must be 0 (prograde) or 1 (retrograde)",
        }),
    }
}

/// Extract the low-byte error kind from a status code.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_orbit_error_kind(code: i32) -> i32 {
    code & 255
}

/// Return a static NUL-terminated name of the error kind.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_orbit_error_kind_name(code: i32) -> *const c_char {
    match rm_orbit_error_kind(code) {
        0 => c"ok",
        1 => c"invalid_input",
        2 => c"no_value",
        3 => c"no_convergence",
        4 => c"null_pointer",
        5 => c"panic",
        6 => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}

/// Return the core version as a static NUL-terminated string.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_orbit_version() -> *const c_char {
    static VERSION: [u8; ricemath_orbit::VERSION.len() + 1] = {
        let mut result = [0; ricemath_orbit::VERSION.len() + 1];
        let mut source = ricemath_orbit::VERSION.as_bytes();
        let mut target: &mut [u8] = &mut result;
        while let (Some((byte, rest)), Some((dest, tail))) =
            (source.split_first(), target.split_first_mut())
        {
            *dest = *byte;
            source = rest;
            target = tail;
        }
        result
    };
    VERSION.as_ptr().cast()
}

// Called only by the unsafe C exports, whose contracts guarantee writable outputs.
fn output<T>(out: *mut T, inputs: &[&str], call: impl FnOnce() -> Result<T, Error>) -> i32 {
    if out.is_null() {
        return RM_ORBIT_NULL_POINTER + 256 * (i32::try_from(inputs.len()).unwrap_or(0) + 1);
    }
    #[cfg(feature = "std")]
    let Ok(result) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(call)) else {
        return RM_ORBIT_PANIC;
    };
    #[cfg(not(feature = "std"))]
    let result = call();
    match result {
        Ok(value) => {
            // SAFETY: the exporting caller guarantees a valid aligned output; null was checked above.
            unsafe { out.write(value) };
            RM_ORBIT_OK
        }
        Err(e) => error_code(&e, inputs),
    }
}

macro_rules! one {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, $a:ident) => {
        scalar!($doc, $f64, f64, $core, $a);
        scalar!($doc, $f32, f32, $core, $a);
    };
}
macro_rules! two {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, $a:ident, $b:ident) => {
        scalar!($doc, $f64, f64, $core, $a, $b);
        scalar!($doc, $f32, f32, $core, $a, $b);
    };
}
macro_rules! scalar {
    ($doc:literal, $name:ident, $t:ty, $core:path, $($arg:ident),+) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` must be null or valid and aligned for one write.
        #[must_use]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $t,)+ out: *mut $t) -> i32 {
            output(out, &[$(stringify!($arg)),+], || $core($($arg),+))
        }
    };
}

#[rustfmt::skip]
two!("Compute true from eccentric; the result is in radians.", rm_orbit_true_from_eccentric, rm_orbit_true_from_eccentric_f32, ricemath_orbit::anomaly::true_from_eccentric, eccentric_anomaly, e);
#[rustfmt::skip]
two!("Compute eccentric from true; the result is in radians.", rm_orbit_eccentric_from_true, rm_orbit_eccentric_from_true_f32, ricemath_orbit::anomaly::eccentric_from_true, true_anomaly, e);
#[rustfmt::skip]
two!("Compute mean from eccentric; the result is in radians.", rm_orbit_mean_from_eccentric, rm_orbit_mean_from_eccentric_f32, ricemath_orbit::anomaly::mean_from_eccentric, eccentric_anomaly, e);
#[rustfmt::skip]
two!("Compute true from hyperbolic; the result is in radians.", rm_orbit_true_from_hyperbolic, rm_orbit_true_from_hyperbolic_f32, ricemath_orbit::anomaly::true_from_hyperbolic, hyperbolic_anomaly, e);
#[rustfmt::skip]
two!("Compute hyperbolic from true; the result is in radians.", rm_orbit_hyperbolic_from_true, rm_orbit_hyperbolic_from_true_f32, ricemath_orbit::anomaly::hyperbolic_from_true, true_anomaly, e);
#[rustfmt::skip]
two!("Compute mean from hyperbolic; the result is in radians.", rm_orbit_mean_from_hyperbolic, rm_orbit_mean_from_hyperbolic_f32, ricemath_orbit::anomaly::mean_from_hyperbolic, hyperbolic_anomaly, e);
#[rustfmt::skip]
two!("Compute eccentric from mean; the result is in radians.", rm_orbit_eccentric_from_mean, rm_orbit_eccentric_from_mean_f32, ricemath_orbit::kepler::eccentric_from_mean, mean_anomaly, e);
#[rustfmt::skip]
two!("Compute hyperbolic from mean; the result is in radians.", rm_orbit_hyperbolic_from_mean, rm_orbit_hyperbolic_from_mean_f32, ricemath_orbit::kepler::hyperbolic_from_mean, mean_anomaly, e);
#[rustfmt::skip]
one!("Compute true from parabolic mean; the result is in radians.", rm_orbit_true_from_parabolic_mean, rm_orbit_true_from_parabolic_mean_f32, ricemath_orbit::kepler::true_from_parabolic_mean, mean_anomaly);
#[rustfmt::skip]
one!("Compute parabolic mean from true; the result is in radians.", rm_orbit_parabolic_mean_from_true, rm_orbit_parabolic_mean_from_true_f32, ricemath_orbit::kepler::parabolic_mean_from_true, true_anomaly);
#[rustfmt::skip]
two!("Compute true from mean; the result is in radians.", rm_orbit_true_from_mean, rm_orbit_true_from_mean_f32, ricemath_orbit::kepler::true_from_mean, mean_anomaly, e);
#[rustfmt::skip]
one!("Compute stumpff c2; the result is dimensionless.", rm_orbit_stumpff_c2, rm_orbit_stumpff_c2_f32, ricemath_orbit::stumpff::stumpff_c2, psi);
#[rustfmt::skip]
one!("Compute stumpff c3; the result is dimensionless.", rm_orbit_stumpff_c3, rm_orbit_stumpff_c3_f32, ricemath_orbit::stumpff::stumpff_c3, psi);

#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    use core::ffi::CStr;

    macro_rules! scalar_tests {
        ($test:ident, $t:ty, $c2:ident, $true:ident, $ecc:ident, $hyper:ident, $mean:ident; $($one:ident => $core_one:path),*; $($two:ident => $core_two:path),*) => {
            #[test]
            fn $test() {
                let mut out: $t = 123.0;
                for (a, e, expected) in [(1.0, 1.0, 513), (<$t>::NAN, 0.5, 257)] {
                    // SAFETY: out is a live, aligned scalar for one write.
                    assert_eq!(unsafe { $ecc(a, e, &raw mut out) }, expected);
                    assert_eq!(out.to_bits(), <$t>::from(123_u16).to_bits());
                    assert_eq!(rm_orbit_error_kind(expected), 1);
                }
                // SAFETY: out is a live, aligned scalar for one write.
                assert_eq!(unsafe { $hyper(3.0, 2.0, &raw mut out) }, 2);
                assert_eq!(out.to_bits(), <$t>::from(123_u16).to_bits());
                // SAFETY: null is explicitly accepted and checked before core evaluation.
                assert_eq!(unsafe { $c2(<$t>::NAN, core::ptr::null_mut()) }, 516);
                // SAFETY: null is explicitly accepted and checked before core evaluation.
                assert_eq!(unsafe { $mean(<$t>::NAN, 1.0, core::ptr::null_mut()) }, 772);
                assert_eq!(rm_orbit_error_kind(772), 4);
                // SAFETY: out is a live, aligned scalar for one write.
                assert_eq!(unsafe { $c2(0.0, &raw mut out) }, 0);
                assert_eq!(out.to_bits(), (<$t>::from(1_u16) / <$t>::from(2_u16)).to_bits());
                // SAFETY: out is a live, aligned scalar for one write.
                assert_eq!(unsafe { $true(0.0, 0.5, &raw mut out) }, 0);
                assert_eq!(out.to_bits(), <$t>::from(0_u16).to_bits());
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
    scalar_tests!(bits_f64, f64, rm_orbit_stumpff_c2, rm_orbit_true_from_eccentric, rm_orbit_eccentric_from_true, rm_orbit_hyperbolic_from_true, rm_orbit_true_from_mean;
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
    scalar_tests!(bits_f32, f32, rm_orbit_stumpff_c2_f32, rm_orbit_true_from_eccentric_f32, rm_orbit_eccentric_from_true_f32, rm_orbit_hyperbolic_from_true_f32, rm_orbit_true_from_mean_f32;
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
    }

    #[test]
    fn codes_and_static_strings() {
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
