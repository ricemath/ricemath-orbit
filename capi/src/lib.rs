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

/// Validity bit for `expected`.
pub const RM_ORBIT_DETAIL_EXPECTED: u32 = 1;
/// Validity bit for `found`.
pub const RM_ORBIT_DETAIL_FOUND: u32 = 2;
/// Validity bit for `index`.
pub const RM_ORBIT_DETAIL_INDEX: u32 = 4;
/// Validity bit for `expected_value`.
pub const RM_ORBIT_DETAIL_EXPECTED_VALUE: u32 = 8;
/// Validity bit for `found_value`.
pub const RM_ORBIT_DETAIL_FOUND_VALUE: u32 = 16;

/// Caller-owned details, shared by f64 and f32 calls; absent numbers are zero.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmOrbitErrorDetail {
    /// Status code returned by the call.
    pub code: i32,
    /// Validity bits for numeric fields; current core errors always give zero.
    pub set: u32,
    /// Expected count, valid only with `RM_ORBIT_DETAIL_EXPECTED`.
    pub expected: u64,
    /// Observed count, valid only with `RM_ORBIT_DETAIL_FOUND`.
    pub found: u64,
    /// Input index, valid only with `RM_ORBIT_DETAIL_INDEX`.
    pub index: u64,
    /// Expected value, valid only with `RM_ORBIT_DETAIL_EXPECTED_VALUE`.
    pub expected_value: f64,
    /// Observed value, valid only with `RM_ORBIT_DETAIL_FOUND_VALUE`.
    pub found_value: f64,
    /// Core input name as NUL-terminated UTF-8, with zero-filled trailing bytes.
    pub field: [c_char; 32],
    /// Reason as NUL-terminated UTF-8, with zero-filled trailing bytes.
    pub reason: [c_char; 128],
}

/// Compact failure information used before the final C boundary write.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}

/// Preserve the core field and reason while encoding the C argument position.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } | Error::NoConvergence { reason } => ("", *reason),
        _ => ("", ""),
    };
    Fault {
        code: error_code(e, inputs),
        field,
        reason,
    }
}

impl Fault {
    /// Expand this fault to a fully initialized, caller-owned detail struct.
    #[must_use]
    pub fn detail(&self) -> RmOrbitErrorDetail {
        RmOrbitErrorDetail {
            code: self.code,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: copy_text(self.field),
            reason: copy_text(self.reason),
        }
    }
}

fn copy_text<const N: usize>(text: &str) -> [c_char; N] {
    let mut result = [0; N];
    let mut length = text.len().min(N.saturating_sub(1));
    while !text.is_char_boundary(length) {
        length -= 1;
    }
    for (dest, byte) in result.iter_mut().zip(text.bytes().take(length)) {
        *dest = c_char::from_ne_bytes([byte]);
    }
    result
}

// Called only at the C boundary, whose contract guarantees writable, disjoint detail storage.
fn finish(result: Result<(), Fault>, detail: *mut RmOrbitErrorDetail) -> i32 {
    let fault = result.err().unwrap_or(Fault {
        code: RM_ORBIT_OK,
        field: "",
        reason: "",
    });
    if !detail.is_null() {
        // SAFETY: the exporting caller guarantees aligned storage for one struct; null was checked.
        unsafe { detail.write(fault.detail()) };
    }
    fault.code
}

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
fn output<T>(
    out: *mut T,
    inputs: &[&str],
    call: impl FnOnce() -> Result<T, Error>,
    detail: *mut RmOrbitErrorDetail,
) -> i32 {
    let result = (|| {
        if out.is_null() {
            return Err(Fault {
                code: RM_ORBIT_NULL_POINTER + 256 * (i32::try_from(inputs.len()).unwrap_or(0) + 1),
                field: "out",
                reason: "the pointer is null",
            });
        }
        #[cfg(feature = "std")]
        let result =
            std::panic::catch_unwind(core::panic::AssertUnwindSafe(call)).map_err(|_| Fault {
                code: RM_ORBIT_PANIC,
                field: "",
                reason: "the library had an internal error",
            })?;
        #[cfg(not(feature = "std"))]
        let result = call();
        let value = result.map_err(|e| fault_of(&e, inputs))?;
        // SAFETY: the exporting caller guarantees a valid aligned output; null was checked above.
        unsafe { out.write(value) };
        Ok(())
    })();
    finish(result, detail)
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
        /// `detail` is null, or aligned and valid for a write of one struct,
        /// and it does not overlap another argument. The library does not check overlap.
        /// A thread or task uses its own struct for each call in progress.
        #[must_use]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $t,)+ out: *mut $t, detail: *mut RmOrbitErrorDetail) -> i32 {
            output(out, &[$(stringify!($arg)),+], || $core($($arg),+), detail)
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
                    assert_eq!(unsafe { $ecc(a, e, &raw mut out, core::ptr::null_mut()) }, expected);
                    assert_eq!(out.to_bits(), <$t>::from(123_u16).to_bits());
                    assert_eq!(rm_orbit_error_kind(expected), 1);
                }
                // SAFETY: out is a live, aligned scalar for one write.
                assert_eq!(unsafe { $hyper(3.0, 2.0, &raw mut out, core::ptr::null_mut()) }, 2);
                assert_eq!(out.to_bits(), <$t>::from(123_u16).to_bits());
                // SAFETY: null is explicitly accepted and checked before core evaluation.
                assert_eq!(unsafe { $c2(<$t>::NAN, core::ptr::null_mut(), core::ptr::null_mut()) }, 516);
                // SAFETY: null is explicitly accepted and checked before core evaluation.
                assert_eq!(unsafe { $mean(<$t>::NAN, 1.0, core::ptr::null_mut(), core::ptr::null_mut()) }, 772);
                assert_eq!(rm_orbit_error_kind(772), 4);
                // SAFETY: out is a live, aligned scalar for one write.
                assert_eq!(unsafe { $c2(0.0, &raw mut out, core::ptr::null_mut()) }, 0);
                assert_eq!(out.to_bits(), (<$t>::from(1_u16) / <$t>::from(2_u16)).to_bits());
                // SAFETY: out is a live, aligned scalar for one write.
                assert_eq!(unsafe { $true(0.0, 0.5, &raw mut out, core::ptr::null_mut()) }, 0);
                assert_eq!(out.to_bits(), <$t>::from(0_u16).to_bits());
                $(for a in [0.0, 0.5, 2.0, -3.0, 1.0, -40.0, 1000.0, <$t>::NAN, -6e5] {
                    let mut out: $t = 123.0;
                    // SAFETY: out is a live, aligned scalar for one write.
                    let code = unsafe { $one(a, &raw mut out, core::ptr::null_mut()) };
                    match $core_one(a) {
                        Ok(v) => { assert_eq!(code, 0); assert_eq!(out.to_bits(), v.to_bits()); }
                        Err(e) => { assert_eq!(code, error_code(&e, &[match e { Error::InvalidInput { name, .. } => name, _ => "psi" }])); assert_eq!(out.to_bits(), <$t>::from(123_u16).to_bits()); }
                    }
                })*
                $(for a in [0.0, 0.5, 2.0, -3.0, <$t>::NAN] {
                    for e in [0.0, 0.3, 0.9, 1.0, 1.5, 4.0] {
                        let mut out: $t = 123.0;
                        // SAFETY: out is a live, aligned scalar for one write.
                        let code = unsafe { $two(a, e, &raw mut out, core::ptr::null_mut()) };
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
            assert_eq!(unsafe { rm_orbit_eccentric_from_true(a, e, &raw mut out, core::ptr::null_mut()) }, expected);
            assert_eq!(out.to_bits(), 123.0_f64.to_bits());
        }
        // SAFETY: out is a live, aligned scalar for one write.
        assert_eq!(unsafe { rm_orbit_hyperbolic_from_true(3.0, 2.0, &raw mut out, core::ptr::null_mut()) }, 2);
        assert_eq!(out.to_bits(), 123.0_f64.to_bits());
        for (psi, expected) in [(f64::NAN, 257), (-6e5, 2)] {
            // SAFETY: out is a live, aligned scalar for one write.
            assert_eq!(unsafe { rm_orbit_stumpff_c2(psi, &raw mut out, core::ptr::null_mut()) }, expected);
            assert_eq!(out.to_bits(), 123.0_f64.to_bits());
        }
        // SAFETY: null is explicitly accepted and checked before core evaluation.
        assert_eq!(unsafe { rm_orbit_stumpff_c2(f64::NAN, core::ptr::null_mut(), core::ptr::null_mut()) }, 516);
        // SAFETY: null is explicitly accepted and checked before core evaluation.
        assert_eq!(unsafe { rm_orbit_true_from_mean(f64::NAN, 1.0, core::ptr::null_mut(), core::ptr::null_mut()) }, 772);
        // SAFETY: out is a live, aligned scalar for one write.
        assert_eq!(unsafe { rm_orbit_stumpff_c2(0.0, &raw mut out, core::ptr::null_mut()) }, 0);
        assert_eq!(out.to_bits(), 0.5_f64.to_bits());
        // SAFETY: out is a live, aligned scalar for one write.
        assert_eq!(unsafe { rm_orbit_true_from_eccentric(0.0, 0.5, &raw mut out, core::ptr::null_mut()) }, 0);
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
    fn dirty_detail() -> RmOrbitErrorDetail {
        RmOrbitErrorDetail { code: -1, set: u32::MAX, expected: 1, found: 2, index: 3,
            expected_value: 4.0, found_value: 5.0, field: [1; 32], reason: [1; 128] }
    }

    fn assert_text<const N: usize>(actual: [c_char; N], expected: &str) {
        let bytes = actual.map(|b| u8::from_ne_bytes(b.to_ne_bytes()));
        let text = CStr::from_bytes_until_nul(&bytes).expect("terminated text");
        assert_eq!(text.to_str().expect("UTF-8 text"), expected);
        assert!(bytes.iter().skip(expected.len()).all(|b| *b == 0));
    }

    fn assert_detail(d: RmOrbitErrorDetail, code: i32, field: &str, reason: &str) {
        assert_eq!(d.code, code);
        assert_eq!(d.set, 0);
        assert_eq!((d.expected, d.found, d.index), (0, 0, 0));
        assert_eq!(d.expected_value.to_bits(), 0.0_f64.to_bits());
        assert_eq!(d.found_value.to_bits(), 0.0_f64.to_bits());
        assert_text(d.field, field);
        assert_text(d.reason, reason);
    }

    #[test]
    fn detail_layout() {
        use core::mem::{offset_of, size_of};
        assert_eq!(size_of::<RmOrbitErrorDetail>(), 208);
        assert_eq!([offset_of!(RmOrbitErrorDetail, code), offset_of!(RmOrbitErrorDetail, set),
            offset_of!(RmOrbitErrorDetail, expected), offset_of!(RmOrbitErrorDetail, found),
            offset_of!(RmOrbitErrorDetail, index), offset_of!(RmOrbitErrorDetail, expected_value),
            offset_of!(RmOrbitErrorDetail, found_value), offset_of!(RmOrbitErrorDetail, field),
            offset_of!(RmOrbitErrorDetail, reason)], [0, 4, 8, 16, 24, 32, 40, 48, 80]);
        assert_eq!([RM_ORBIT_DETAIL_EXPECTED, RM_ORBIT_DETAIL_FOUND, RM_ORBIT_DETAIL_INDEX,
            RM_ORBIT_DETAIL_EXPECTED_VALUE, RM_ORBIT_DETAIL_FOUND_VALUE], [1, 2, 4, 8, 16]);
    }

    macro_rules! detail_tests {
        ($test:ident, $t:ty, $ecc:ident, $hyper:ident, $mean:ident) => {
            #[test]
            fn $test() {
                let mut out: $t = 123.0;
                let mut detail;
                for (a, e, code, field, reason) in [
                    (1.0, 1.0, 513, "e", "must be finite, at least 0 and less than 1"),
                    (<$t>::NAN, 0.5, 257, "true_anomaly", "must be finite")
                ] {
                    detail = dirty_detail();
                    // SAFETY: both writable objects are aligned, live and disjoint.
                    assert_eq!(unsafe { $ecc(a, e, &raw mut out, &raw mut detail) }, code);
                    assert_detail(detail, code, field, reason);
                    // SAFETY: out is writable and null detail is accepted.
                    assert_eq!(unsafe { $ecc(a, e, &raw mut out, core::ptr::null_mut()) }, code);
                    assert_eq!(out.to_bits(), <$t>::from(123_u16).to_bits());
                }
                detail = dirty_detail();
                // SAFETY: both writable objects are aligned, live and disjoint.
                assert_eq!(unsafe { $hyper(3.0, 2.0, &raw mut out, &raw mut detail) }, 2);
                assert_detail(detail, 2, "", "the true anomaly is at or beyond an asymptote");
                // SAFETY: out is writable and null detail is accepted.
                assert_eq!(unsafe { $hyper(3.0, 2.0, &raw mut out, core::ptr::null_mut()) }, 2);
                assert_eq!(out.to_bits(), <$t>::from(123_u16).to_bits());
                detail = dirty_detail();
                // SAFETY: null out is accepted; detail is aligned and writable.
                assert_eq!(unsafe { $mean(<$t>::NAN, 1.0, core::ptr::null_mut(), &raw mut detail) }, 772);
                assert_detail(detail, 772, "out", "the pointer is null");
                // SAFETY: both null pointers are accepted.
                assert_eq!(unsafe { $mean(<$t>::NAN, 1.0, core::ptr::null_mut(), core::ptr::null_mut()) }, 772);
                // SAFETY: both writable objects are aligned, live and disjoint.
                assert_eq!(unsafe { $ecc(0.0, 0.5, &raw mut out, &raw mut detail) }, 0);
                assert_detail(detail, 0, "", "");
                assert_eq!(out.to_bits(), <$t>::from(0_u16).to_bits());
            }
        };
    }
    detail_tests!(details_f64, f64, rm_orbit_eccentric_from_true, rm_orbit_hyperbolic_from_true, rm_orbit_true_from_mean);
    detail_tests!(details_f32, f32, rm_orbit_eccentric_from_true_f32, rm_orbit_hyperbolic_from_true_f32, rm_orbit_true_from_mean_f32);

    #[test]
    fn faults_and_utf8() {
        assert_detail(fault_of(&Error::NoConvergence { reason: "r" }, &[]).detail(), 3, "", "r");
        assert_detail(fault_of(&Error::InvalidInput { name: "e", reason: "r" }, &["mean_anomaly", "e"]).detail(), 513, "e", "r");
        for (text, expected) in [
            ("1234567890123456789012345678901", "1234567890123456789012345678901"),
            ("12345678901234567890123456789012", "1234567890123456789012345678901"),
            ("1234567890123456789012345678901234567890", "1234567890123456789012345678901"),
            ("123456789012345678901234567890é", "123456789012345678901234567890")
        ] {
            let detail = Fault { code: 1, field: text, reason: text }.detail();
            assert_detail(detail, 1, expected, text);
        }
        for (text, expected) in [
            (concat!("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"), 127),
            (concat!("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaé"), 126)
        ] {
            let detail = Fault { code: 1, field: "", reason: text }.detail();
            assert_eq!(detail.reason.iter().take_while(|b| **b != 0).count(), expected);
            let bytes = detail.reason.map(|b| u8::from_ne_bytes(b.to_ne_bytes()));
            assert!(CStr::from_bytes_until_nul(&bytes).expect("terminated").to_str().is_ok());
            assert!(bytes.iter().skip(expected).all(|b| *b == 0));
        }
    }

    #[cfg(feature = "std")]
    #[test]
    fn panic_detail() {
        let mut out = 123.0_f64;
        let mut detail = dirty_detail();
        assert_eq!(output(&raw mut out, &["x"], || panic!("test panic"), &raw mut detail), 5);
        assert_detail(detail, 5, "", "the library had an internal error");
        assert_eq!(out.to_bits(), 123.0_f64.to_bits());
    }

    #[cfg(feature = "std")]
    #[test]
    fn independent_thread_details() {
        let threads = [0, 1, 2, 3].map(|case| std::thread::spawn(move || {
            let mut out = 123.0_f64;
            let mut detail = dirty_detail();
            let code = match case {
                // SAFETY: both objects are thread-owned, live, aligned and disjoint.
                0 => unsafe { rm_orbit_eccentric_from_true(1.0, 1.0, &raw mut out, &raw mut detail) },
                // SAFETY: both objects are thread-owned, live, aligned and disjoint.
                1 => unsafe { rm_orbit_eccentric_from_true(f64::NAN, 0.5, &raw mut out, &raw mut detail) },
                // SAFETY: both objects are thread-owned, live, aligned and disjoint.
                2 => unsafe { rm_orbit_hyperbolic_from_true(3.0, 2.0, &raw mut out, &raw mut detail) },
                // SAFETY: null out is accepted and detail is aligned and writable.
                _ => unsafe { rm_orbit_true_from_mean(0.0, 0.5, core::ptr::null_mut(), &raw mut detail) },
            };
            (code, detail)
        }));
        for (thread, (code, field)) in threads.into_iter().zip([(513, "e"), (257, "true_anomaly"), (2, ""), (772, "out")]) {
            let (actual, detail) = thread.join().expect("thread completed");
            assert_eq!(actual, code);
            assert_eq!(detail.code, code);
            assert_text(detail.field, field);
        }
    }

}
