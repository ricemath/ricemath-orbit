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

/// The text of the generated C header `include/ricemath_orbit.h`.
pub const HEADER: &str = include_str!("../include/ricemath_orbit.h");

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

/// Return a static NUL-terminated text of an uncertainty note: 0 none, kind 1 `near_limit`, kind 2 unavailable.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_orbit_note_text(note: i32) -> *const c_char {
    if note == 0 {
        return c"none".as_ptr();
    }
    if note < 0 {
        return c"unknown".as_ptr();
    }
    match note % 256 {
        1 => c"near_limit",
        2 => c"unavailable",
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
    finish(
        boundary(out, i32::try_from(inputs.len()).unwrap_or(0), || {
            call().map_err(|e| fault_of(&e, inputs))
        }),
        detail,
    )
}

fn nonnull<T>(pointer: *const T, position: i32, field: &'static str) -> Result<(), Fault> {
    if pointer.is_null() {
        Err(Fault {
            code: RM_ORBIT_NULL_POINTER + 256 * (position + 1),
            field,
            reason: "the pointer is null",
        })
    } else {
        Ok(())
    }
}

// Called only at the C boundary with aligned writable output storage or null.
fn boundary<T>(
    out: *mut T,
    position: i32,
    call: impl FnOnce() -> Result<T, Fault>,
) -> Result<(), Fault> {
    nonnull(out, position, "out")?;
    #[cfg(feature = "std")]
    let result =
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(call)).map_err(|_| Fault {
            code: RM_ORBIT_PANIC,
            field: "",
            reason: "the library had an internal error",
        })?;
    #[cfg(not(feature = "std"))]
    let result = call();
    let value = result?;
    // SAFETY: the exporting caller guarantees aligned writable output; null was checked.
    unsafe { out.write(value) };
    Ok(())
}

fn mapped_fault(e: &Error, inputs: &[(&str, i32)]) -> Fault {
    let code = if let Error::InvalidInput { name, .. } = e {
        RM_ORBIT_INVALID_INPUT
            + inputs
                .iter()
                .find_map(|(field, position)| (field == name).then_some(256 * (position + 1)))
                .unwrap_or(0)
    } else {
        error_code(e, &[])
    };
    Fault {
        code,
        ..fault_of(e, &[])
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
two!("Compute hyperbolic from true; the result is in radians.", rm_orbit_hyperbolic_from_true, rm_orbit_hyperbolic_from_true_f32, ricemath_orbit::anomaly::hyperbolic_from_true, true
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 59766 bytes)
