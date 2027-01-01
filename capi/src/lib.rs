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

macro_rules! c_struct {
    ($doc:literal, $name:ident, $($core:ident)::+, $t:ident; $($field:ident: $ty:ty => $unit:literal),+) => {
        #[doc = $doc]
        #[repr(C)]
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct $name<$t> { $(#[doc = $unit] pub $field: $ty,)+ }
        impl<T> From<ricemath_orbit::$($core)::+<T>> for $name<T> {
            fn from(value: ricemath_orbit::$($core)::+<T>) -> Self { Self { $($field: value.$field,)+ } }
        }
    };
}
macro_rules! c_matrix {
    ($doc:literal, $name:ident) => {
        #[doc = $doc]
        #[repr(C)]
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct $name<T> {
            /// Row-major entries.
            pub m: [T; 36],
        }
        impl<T: Copy> From<[[T; 6]; 6]> for $name<T> {
            fn from(value: [[T; 6]; 6]) -> Self {
                let mut m = [value
                    .first()
                    .and_then(|row| row.first())
                    .copied()
                    .unwrap_or_else(|| unreachable!()); 36];
                for (slot, v) in m.iter_mut().zip(value.iter().flatten()) {
                    *slot = *v;
                }
                Self { m }
            }
        }
        impl<T: Copy> From<$name<T>> for [[T; 6]; 6] {
            fn from(value: $name<T>) -> Self {
                let first = value.m.first().copied().unwrap_or_else(|| unreachable!());
                let mut out = [[first; 6]; 6];
                for (slot, v) in out.iter_mut().flatten().zip(value.m.iter()) {
                    *slot = *v;
                }
                out
            }
        }
    };
}
macro_rules! core_input {
    ($name:ident, $core:ident; $($field:ident),+) => {
        impl<T> From<$name<T>> for ricemath_orbit::$core<T> {
            fn from(value: $name<T>) -> Self { Self { $($field: value.$field,)+ } }
        }
    };
}
#[rustfmt::skip]
c_struct!("A Cartesian state.", RmOrbitState, State, T; r: [T; 3] => "Position in L.", v: [T; 3] => "Velocity in L/t.");
core_input!(RmOrbitState, State; r, v);
#[rustfmt::skip]
c_struct!("Classical orbital elements.", RmOrbitClassical, Classical, T; p: T => "Semi-latus rectum in L.", e: T => "Dimensionless eccentricity.", i: T => "Inclination in radians.", raan: T => "Ascending node longitude in radians.", argp: T => "Periapsis argument in radians.", nu: T => "True anomaly in radians.");
core_input!(RmOrbitClassical, Classical; p, e, i, raan, argp, nu);
#[rustfmt::skip]
c_struct!("Modified equinoctial elements.", RmOrbitEquinoctial, Equinoctial, T; p: T => "Semi-latus rectum in L.", f: T => "Dimensionless eccentricity x component.", g: T => "Dimensionless eccentricity y component.", h: T => "Dimensionless node x component.", k: T => "Dimensionless node y component.", l: T => "True longitude in radians.");
core_input!(RmOrbitEquinoctial, Equinoctial; p, f, g, h, k, l);
#[rustfmt::skip]
c_struct!("Lambert endpoint velocities.", RmOrbitLambert, Lambert, T; v1: [T; 3] => "Departure velocity in L/t.", v2: [T; 3] => "Arrival velocity in L/t.");
#[rustfmt::skip]
c_struct!("Two-burn circular transfer.", RmOrbitHohmann, Hohmann, T; dv1: T => "Departure burn in L/t.", dv2: T => "Arrival burn in L/t.", tof: T => "Flight time in t.");
#[rustfmt::skip]
c_struct!("Three-burn circular transfer.", RmOrbitBiElliptic, BiElliptic, T; dv1: T => "Departure burn in L/t.", dv2: T => "Intermediate burn in L/t.", dv3: T => "Arrival burn in L/t.", tof: T => "Flight time in t.");
#[rustfmt::skip]
c_struct!("First-order secular rates.", RmOrbitJ2Rates, J2Rates, T; raan_dot: T => "Node rate in radians/t.", argp_dot: T => "Periapsis rate in radians/t.", mean_anomaly_dot: T => "Mean anomaly rate in radians/t.");
#[rustfmt::skip]
c_struct!("The five Lagrange points in CR3BP units.", RmOrbitLagrange, three_body::LagrangePoints, T; l1: [T; 3] => "Between the bodies.", l2: [T; 3] => "Beyond body 2.", l3: [T; 3] => "Beyond body 1.", l4: [T; 3] => "Leads body 2 by 60 degrees.", l5: [T; 3] => "Trails body 2 by 60 degrees.");
#[rustfmt::skip]
c_matrix!("A 6 by 6 matrix, row-major; order x y z vx vy vz.", RmOrbitMatrix6);

const CLASSICAL_INPUTS: &[(&str, i32)] = &[
    ("p", 0),
    ("e", 0),
    ("i", 0),
    ("raan", 0),
    ("argp", 0),
    ("nu", 0),
    ("mu", 1),
];
const EQUINOCTIAL_INPUTS: &[(&str, i32)] = &[
    ("p", 0),
    ("f", 0),
    ("g", 0),
    ("h", 0),
    ("k", 0),
    ("l", 0),
    ("mu", 1),
];

macro_rules! structured {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, $result:ident, ($($pointer:ident: $input:ident),*), ($($arg:ident),*), $position:expr, $table:expr) => {
        structured_export!($doc, $f64, f64, $core, $result, ($($pointer: $input),*), ($($arg),*), $position, $table);
        structured_export!($doc, $f32, f32, $core, $result, ($($pointer: $input),*), ($($arg),*), $position, $table);
    };
}
macro_rules! structured_export {
    ($doc:literal, $name:ident, $t:ty, $core:path, $result:ident, ($($pointer:ident: $input:ident),*), ($($arg:ident),*), $position:expr, $table:expr) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Each non-null input points to one aligned, readable struct; `out` is null
        /// or aligned and writable for one result. Inputs are read once before the call,
        /// so `out` may equal an input struct pointer, including in-place propagation.
        /// `detail` is null or aligned and writable for one detail struct and must not
        /// overlap any other argument. Each call in progress uses its own detail.
        #[must_use]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($pointer: *const $input<$t>,)* $($arg: $t,)* out: *mut $result<$t>, detail: *mut RmOrbitErrorDetail) -> i32 {
            finish(boundary(out, $position, || {
                let place = ::core::cell::Cell::new(-1_i32);
                $(place.set(place.get() + 1); nonnull($pointer, place.get(), stringify!($pointer))?;)*
                let _ = &place;
                $(// SAFETY: caller guarantees a readable aligned input; null was checked.
                let $pointer = unsafe { $pointer.read() };)*
                $core($($pointer.into(),)* $($arg),*).map(Into::into).map_err(|e| mapped_fault(&e, $table))
            }), detail)
        }
    };
}
macro_rules! many {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, $($arg:ident),+) => {
        scalar!($doc, $f64, f64, $core, $($arg),+);
        scalar!($doc, $f32, f32, $core, $($arg),+);
    };
}
#[rustfmt::skip]
structured!("Compute `classical_to_state`; lengths in L, times in t, mu in L^3/t^2, angles in radians.", rm_orbit_classical_to_state, rm_orbit_classical_to_state_f32, ricemath_orbit::classical_to_state, RmOrbitState, (elements: RmOrbitClassical), (mu), 2, CLASSICAL_INPUTS);
#[rustfmt::skip]
structured!("Compute `state_to_classical`; lengths in L, times in t, mu in L^3/t^2, angles in radians.", rm_orbit_state_to_classical, rm_orbit_state_to_classical_f32, ricemath_orbit::state_to_classical, RmOrbitClassical, (state: RmOrbitState), (mu), 2, &[("r", 0), ("v", 0), ("mu", 1)]);
#[rustfmt::skip]
structured!("Compute `equinoctial_to_state`; lengths in L, times in t, mu in L^3/t^2, angles in radians.", rm_orbit_equinoctial_to_state, rm_orbit_equinoctial_to_state_f32, ricemath_orbit::equinoctial_to_state, RmOrbitState, (elements: RmOrbitEquinoctial), (mu), 2, EQUINOCTIAL_INPUTS);
#[rustfmt::skip]
structured!("Compute `state_to_equinoctial`; lengths in L, times in t, mu in L^3/t^2, angles in radians.", rm_orbit_state_to_equinoctial, rm_orbit_state_to_equinoctial_f32, ricemath_orbit::state_to_equinoctial, RmOrbitEquinoctial, (state: RmOrbitState), (mu), 2, &[("r", 0), ("v", 0), ("mu", 1)]);
#[rustfmt::skip]
structured!("Compute `classical_to_equinoctial`; lengths in L, times in t, mu in L^3/t^2, angles in radians.", rm_orbit_classical_to_equinoctial, rm_orbit_classical_to_equinoctial_f32, ricemath_orbit::classical_to_equinoctial, RmOrbitEquinoctial, (elements: RmOrbitClassical), (), 1, CLASSICAL_INPUTS);
#[rustfmt::skip]
structured!("Compute `equinoctial_to_classical`; lengths in L, times in t, mu in L^3/t^2, angles in radians.", rm_orbit_equinoctial_to_classical, rm_orbit_equinoctial_to_classical_f32, ricemath_orbit::equinoctial_to_classical, RmOrbitClassical, (elements: RmOrbitEquinoctial), (), 1, EQUINOCTIAL_INPUTS);
#[rustfmt::skip]
structured!("Compute `propagate`; lengths in L, times in t, mu in L^3/t^2, angles in radians.", rm_orbit_propagate, rm_orbit_propagate_f32, ricemath_orbit::propagate, RmOrbitState, (state: RmOrbitState), (dt, mu), 3, &[("r", 0), ("v", 0), ("dt", 1), ("mu", 2)]);
#[rustfmt::skip]
structured!("Compute `j2_rates`; lengths in L, times in t, mu in L^3/t^2, angles in radians.", rm_orbit_j2_rates, rm_orbit_j2_rates_f32, ricemath_orbit::j2_rates, RmOrbitJ2Rates, (), (a, e, i, mu, j2, r_eq), 6, &[("a", 0), ("e", 1), ("i", 2), ("mu", 3), ("j2", 4), ("r_eq", 5)]);
#[rustfmt::skip]
structured!("Compute `hohmann`; lengths in L, times in t, mu in L^3/t^2, angles in radians.", rm_orbit_hohmann, rm_orbit_hohmann_f32, ricemath_orbit::hohmann, RmOrbitHohmann, (), (r1, r2, mu), 3, &[("r1", 0), ("r2", 1), ("mu", 2)]);
#[rustfmt::skip]
structured!("Compute `bielliptic`; lengths in L, times in t, mu in L^3/t^2, angles in radians.", rm_orbit_bielliptic, rm_orbit_bielliptic_f32, ricemath_orbit::bielliptic, RmOrbitBiElliptic, (), (r1, rb, r2, mu), 4, &[("r1", 0), ("rb", 1), ("r2", 2), ("mu", 3)]);
#[rustfmt::skip]
many!("Speed in L/t, angle in radians; burn in L/t.", rm_orbit_plane_change, rm_orbit_plane_change_f32, ricemath_orbit::plane_change, v, angle);
#[rustfmt::skip]
many!("Speeds in L/t, angle in radians; burn in L/t.", rm_orbit_combined_plane_change, rm_orbit_combined_plane_change_f32, ricemath_orbit::combined_plane_change, v1, v2, angle);
#[rustfmt::skip]
many!("Inputs in L, L^2/t, 1/L, t, L^3/t^2; anomaly in sqrt(L).", rm_orbit_universal_anomaly, rm_orbit_universal_anomaly_f32, ricemath_orbit::universal_anomaly, r0, rv0, alpha, dt, mu);
#[rustfmt::skip]
many!("Lengths in L, dimensionless e and j2, rate in radians/t, mu in L^3/t^2; inclination in radians.", rm_orbit_sun_synchronous_inclination, rm_orbit_sun_synchronous_inclination_f32, ricemath_orbit::sun_synchronous_inclination, a, e, raan_dot, mu, j2, r_eq);

#[rustfmt::skip]
two!("Mass ratio m2 / (m1 + m2); masses in one unit; dimensionless.", rm_orbit_cr3bp_mass_ratio, rm_orbit_cr3bp_mass_ratio_f32, ricemath_orbit::three_body::cr3bp_mass_ratio, m1, m2);
#[rustfmt::skip]
two!("Angular rate `sqrt(mu_total / a^3)` in radians/t; `mu_total` in L^3/t^2, a in L.", rm_orbit_cr3bp_angular_rate, rm_orbit_cr3bp_angular_rate_f32, ricemath_orbit::three_body::cr3bp_angular_rate, mu_total, a);
#[rustfmt::skip]
two!("Convert a CR3BP time to t; n is the angular rate in radians/t.", rm_orbit_cr3bp_time_to_si, rm_orbit_cr3bp_time_to_si_f32, ricemath_orbit::three_body::cr3bp_time_to_si, t, n);
#[rustfmt::skip]
two!("Convert a time in t to CR3BP time; n is the angular rate in radians/t.", rm_orbit_cr3bp_time_from_si, rm_orbit_cr3bp_time_from_si_f32, ricemath_orbit::three_body::cr3bp_time_from_si, t, n);
#[rustfmt::skip]
structured!("Compute `lagrange_points`; CR3BP units, mass ratio m dimensionless.", rm_orbit_lagrange_points, rm_orbit_lagrange_points_f32, ricemath_orbit::three_body::lagrange_points, RmOrbitLagrange, (), (m), 1, &[("m", 0)]);
#[rustfmt::skip]
structured!("Convert a CR3BP state to L and L/t; a in L, n in radians/t.", rm_orbit_cr3bp_to_si, rm_orbit_cr3bp_to_si_f32, ricemath_orbit::three_body::cr3bp_to_si, RmOrbitState, (state: RmOrbitState), (a, n), 3, &[("r", 0), ("v", 0), ("a", 1), ("n", 2)]);
#[rustfmt::skip]
structured!("Convert a state in L and L/t to CR3BP units; a in L, n in radians/t.", rm_orbit_cr3bp_from_si, rm_orbit_cr3bp_from_si_f32, ricemath_orbit::three_body::cr3bp_from_si, RmOrbitState, (state: RmOrbitState), (a, n), 3, &[("r", 0), ("v", 0), ("a", 1), ("n", 2)]);
#[rustfmt::skip]
structured!("State transition matrix after dt; dt in t, mu in L^3/t^2; row-major 6 by 6.", rm_orbit_state_transition_matrix, rm_orbit_state_transition_matrix_f32, ricemath_orbit::covariance::state_transition_matrix, RmOrbitMatrix6, (state: RmOrbitState), (dt, mu), 3, &[("r", 0), ("v", 0), ("dt", 1), ("mu", 2)]);
#[rustfmt::skip]
structured!("Propagate a 6 by 6 covariance (row-major) by first order; dt in t, mu in L^3/t^2.", rm_orbit_propagate_covariance, rm_orbit_propagate_covariance_f32, ricemath_orbit::covariance::propagate_covariance, RmOrbitMatrix6, (state: RmOrbitState, cov: RmOrbitMatrix6), (dt, mu), 4, &[("r", 0), ("v", 0), ("cov", 1), ("dt", 2), ("mu", 3)]);
#[rustfmt::skip]
structured!("Propagate a covariance and add a process noise matrix; dt in t, mu in L^3/t^2.", rm_orbit_propagate_covariance_with_noise, rm_orbit_propagate_covariance_with_noise_f32, ricemath_orbit::covariance::propagate_covariance_with_noise, RmOrbitMatrix6, (state: RmOrbitState, cov: RmOrbitMatrix6, noise: RmOrbitMatrix6), (dt, mu), 5, &[("r", 0), ("v", 0), ("cov", 1), ("noise", 2), ("dt", 3), ("mu", 4)]);

/// Acceleration in the rotating frame, CR3BP units; r, v arrays of 3, m dimensionless.
///
/// # Safety
/// Inputs are null or readable; `out` and `detail` are null or writable and disjoint.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_cr3bp_acceleration(r: *const [f64; 3], v: *const [f64; 3], m: f64, out: *mut RmOrbitVector, detail: *mut RmOrbitErrorDetail) -> i32 { finish(boundary(out, 3, || { let (r, v) = (read3(r, 0, "r")?, read3(v, 1, "v")?); ricemath_orbit::three_body::cr3bp_acceleration(r, v, m).map(|a| RmOrbitVector { v: a }).map_err(|e| fault_of(&e, &["r", "v", "m"])) }), detail) }
/// Jacobi constant, CR3BP units; r, v arrays of 3, m dimensionless.
///
/// # Safety
/// Inputs are null or readable; `out` and `detail` are null or writable and disjoint.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_jacobi_constant(r: *const [f64; 3], v: *const [f64; 3], m: f64, out: *mut f64, detail: *mut RmOrbitErrorDetail) -> i32 { finish(boundary(out, 3, || { let (r, v) = (read3(r, 0, "r")?, read3(v, 1, "v")?); ricemath_orbit::three_body::jacobi_constant(r, v, m).map_err(|e| fault_of(&e, &["r", "v", "m"])) }), detail) }

/// Acceleration in the rotating frame, CR3BP units; r, v arrays of 3, m dimensionless.
///
/// # Safety
/// Inputs are null or readable; `out` and `detail` are null or writable and disjoint.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_cr3bp_acceleration_f32(r: *const [f32; 3], v: *const [f32; 3], m: f32, out: *mut RmOrbitVectorF32, detail: *mut RmOrbitErrorDetail) -> i32 { finish(boundary(out, 3, || { let (r, v) = (read3(r, 0, "r")?, read3(v, 1, "v")?); ricemath_orbit::three_body::cr3bp_acceleration(r, v, m).map(|a| RmOrbitVectorF32 { v: a }).map_err(|e| fault_of(&e, &["r", "v", "m"])) }), detail) }
/// Jacobi constant, CR3BP units; r, v arrays of 3, m dimensionless.
///
/// # Safety
/// Inputs are null or readable; `out` and `detail` are null or writable and disjoint.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_jacobi_constant_f32(r: *const [f32; 3], v: *const [f32; 3], m: f32, out: *mut f32, detail: *mut RmOrbitErrorDetail) -> i32 { finish(boundary(out, 3, || { let (r, v) = (read3(r, 0, "r")?, read3(v, 1, "v")?); ricemath_orbit::three_body::jacobi_constant(r, v, m).map_err(|e| fault_of(&e, &["r", "v", "m"])) }), detail) }

macro_rules! lambert_export {
    ($name:ident, $t:ty) => {
        /// Lambert velocities in L/t; positions in L, tof in t, mu in L^3/t^2.
        /// Direction is 0 for prograde and 1 for retrograde.
        ///
        /// # Safety
        /// Non-null r1 and r2 must be aligned and readable for one three-element array.
        /// `out` must be null or aligned and writable for one result. Each input is
        /// read once before the call; output may overlap input storage.
        /// `detail` is null or aligned and writable for one detail struct; it must not
        /// overlap any other argument. Each call in progress uses its own detail.
        #[must_use]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            r1: *const [$t; 3],
            r2: *const [$t; 3],
            tof: $t,
            mu: $t,
            direction: i32,
            out: *mut RmOrbitLambert<$t>,
            detail: *mut RmOrbitErrorDetail,
        ) -> i32 {
            let inputs = &[
                ("r1", 0),
                ("r2", 1),
                ("tof", 2),
                ("mu", 3),
                ("direction", 4),
            ];
            finish(
                boundary(out, 5, || {
                    nonnull(r1, 0, "r1")?;
                    nonnull(r2, 1, "r2")?;
                    // SAFETY: caller guarantees aligned readable input; null was checked.
                    let r1 = unsafe { r1.read() };
                    // SAFETY: caller guarantees aligned readable input; null was checked.
                    let r2 = unsafe { r2.read() };
                    let dir = crate::direction(direction).map_err(|e| mapped_fault(&e, inputs))?;
                    ricemath_orbit::lambert(r1, r2, tof, mu, dir)
                        .map(Into::into)
                        .map_err(|e| mapped_fault(&e, inputs))
                }),
                detail,
            )
        }
    };
}
lambert_export!(rm_orbit_lambert, f64);
lambert_export!(rm_orbit_lambert_f32, f32);

#[rustfmt::skip]
many!("Compute `nodal_period`; lengths in L, times in t, angles in radians.", rm_orbit_nodal_period, rm_orbit_nodal_period_f32, ricemath_orbit::j2::nodal_period, a, e, i, mu, j2, r_eq);
#[rustfmt::skip]
many!("Compute `apsidal_period`; lengths in L, times in t, angles in radians.", rm_orbit_apsidal_period, rm_orbit_apsidal_period_f32, ricemath_orbit::j2::apsidal_period, a, e, i, mu, j2, r_eq);
#[rustfmt::skip]
many!("Compute `sun_synchronous_semi_major_axis`; lengths in L, times in t, angles in radians.", rm_orbit_sun_synchronous_semi_major_axis, rm_orbit_sun_synchronous_semi_major_axis_f32, ricemath_orbit::j2::sun_synchronous_semi_major_axis, e, i, raan_dot, mu, j2, r_eq);
#[rustfmt::skip]
many!("Compute `time_of_flight`; lengths in L, times in t, angles in radians.", rm_orbit_time_of_flight, rm_orbit_time_of_flight_f32, ricemath_orbit::kepler::time_of_flight, p, e, nu1, nu2, mu);
#[rustfmt::skip]
many!("Compute `true_at_time`; lengths in L, times in t, angles in radians.", rm_orbit_true_at_time, rm_orbit_true_at_time_f32, ricemath_orbit::kepler::true_at_time, p, e, nu0, dt, mu);
#[rustfmt::skip]
many!("Compute `departure_delta_v`; lengths in L, times in t, angles in radians.", rm_orbit_departure_delta_v, rm_orbit_departure_delta_v_f32, ricemath_orbit::maneuver::departure_delta_v, r, v_inf, mu);
#[rustfmt::skip]
many!("Compute `rendezvous_phase_angle`; lengths in L, times in t, angles in radians.", rm_orbit_rendezvous_phase_angle, rm_orbit_rendezvous_phase_angle_f32, ricemath_orbit::maneuver::rendezvous_phase_angle, r1, r2, mu);
/// Compute phasing burns and time; lengths in L, times in t, phase in radians.
///
/// # Safety
/// Non-null output and detail must be aligned, writable, and disjoint.
/// Each active call uses its own detail struct.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_phasing(r: f64, phase: f64, revs: u32, mu: f64, out: *mut RmOrbitHohmann<f64>, detail: *mut RmOrbitErrorDetail) -> i32 {
    finish(boundary(out, 4, || ricemath_orbit::maneuver::phasing(r, phase, revs, mu).map(Into::into).map_err(|e| fault_of(&e, &["r", "phase", "revs", "mu"]))), detail)
}
/// Compute phasing burns and time; lengths in L, times in t, phase in radians.
///
/// # Safety
/// Non-null output and detail must be aligned, writable, and disjoint.
/// Each active call uses its own detail struct.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_phasing_f32(r: f32, phase: f32, revs: u32, mu: f32, out: *mut RmOrbitHohmann<f32>, detail: *mut RmOrbitErrorDetail) -> i32 {
    finish(boundary(out, 4, || ricemath_orbit::maneuver::phasing(r, phase, revs, mu).map(Into::into).map_err(|e| fault_of(&e, &["r", "phase", "revs", "mu"]))), detail)
}

#[rustfmt::skip]
many!("Hill drift per orbit `hill_drift_per_orbit`; lengths in L, result in L.", rm_orbit_hill_drift_per_orbit, rm_orbit_hill_drift_per_orbit_f32, ricemath_orbit::relative::hill_drift_per_orbit, da);
#[rustfmt::skip]
many!("Hill drift rate `hill_drift_rate`; n in rad/t, lengths in L, result in L/t.", rm_orbit_hill_drift_rate, rm_orbit_hill_drift_rate_f32, ricemath_orbit::relative::hill_drift_rate, n, da);
#[rustfmt::skip]
many!("Compute `edelbaum_delta_v`; speeds in L/t, inclination change in radians.", rm_orbit_edelbaum_delta_v, rm_orbit_edelbaum_delta_v_f32, ricemath_orbit::low_thrust::edelbaum_delta_v, v0, vf, di);
#[rustfmt::skip]
many!("Compute `edelbaum_start_yaw`; speeds in L/t, angles in radians.", rm_orbit_edelbaum_start_yaw, rm_orbit_edelbaum_start_yaw_f32, ricemath_orbit::low_thrust::edelbaum_start_yaw, v0, vf, di);
#[rustfmt::skip]
many!("Compute `constant_acceleration_time`; dv in L/t, a in L/t^2, result in t.", rm_orbit_constant_acceleration_time, rm_orbit_constant_acceleration_time_f32, ricemath_orbit::low_thrust::constant_acceleration_time, dv, a);
#[rustfmt::skip]
many!("Compute `oberth_excess_speed`; speeds in L/t, rp in L, mu in L^3/t^2.", rm_orbit_oberth_excess_speed, rm_orbit_oberth_excess_speed_f32, ricemath_orbit::low_thrust::oberth_excess_speed, v_inf, dv, rp, mu);
#[rustfmt::skip]
many!("Compute `ground_track_shift`; period in t, omega in rad/t, result in radians.", rm_orbit_ground_track_shift, rm_orbit_ground_track_shift_f32, ricemath_orbit::low_thrust::ground_track_shift, period, omega);
/// Compute the Clohessy-Wiltshire state transition matrix; `out` has 36 numbers, row by row; n in rad/t, t in t.
///
/// # Safety
/// Non-null input, output and detail must be aligned, readable or writable, and disjoint.
/// Each active call uses its own detail struct.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_cw_state_transition(n: f64, t: f64, out: *mut [f64; 36], detail: *mut RmOrbitErrorDetail) -> i32 {
    finish(boundary(out, 2, || { ricemath_orbit::relative::cw_state_transition(n, t).map(|m| { let mut f = [0.0; 36]; for (c, x) in f.iter_mut().zip(m.iter().flatten()) { *c = *x; } f }).map_err(|e| fault_of(&e, &["n", "t"])) }), detail)
}
/// Propagate a relative state (position in L, velocity in L/t) with the Clohessy-Wiltshire equations.
///
/// # Safety
/// Non-null input, output and detail must be aligned, readable or writable, and disjoint.
/// Each active call uses its own detail struct.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_cw_propagate(state: *const RmOrbitState<f64>, n: f64, t: f64, out: *mut RmOrbitState<f64>, detail: *mut RmOrbitErrorDetail) -> i32 {
    // SAFETY: the exporting caller guarantees a readable aligned state; null was checked.
    finish(boundary(out, 3, || { nonnull(state, 0, "state")?; let s = unsafe { state.read() }; ricemath_orbit::relative::cw_propagate(s.r, s.v, n, t).map(|(r, v)| RmOrbitState { r, v }).map_err(|e| mapped_fault(&e, &[("r0", 0), ("v0", 0), ("n", 1), ("t", 2)])) }), detail)
}
/// Compute the two burns of a Clohessy-Wiltshire rendezvous: v1 is the first burn, v2 the second, in L/t.
///
/// # Safety
/// Non-null input, output and detail must be aligned, readable or writable, and disjoint.
/// Each active call uses its own detail struct.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_cw_two_impulse(state: *const RmOrbitState<f64>, n: f64, tof: f64, out: *mut RmOrbitLambert<f64>, detail: *mut RmOrbitErrorDetail) -> i32 {
    // SAFETY: the exporting caller guarantees a readable aligned state; null was checked.
    finish(boundary(out, 3, || { nonnull(state, 0, "state")?; let s = unsafe { state.read() }; ricemath_orbit::relative::cw_two_impulse(s.r, s.v, n, tof).map(|(v1, v2)| RmOrbitLambert { v1, v2 }).map_err(|e| mapped_fault(&e, &[("r0", 0), ("v0", 0), ("n", 1), ("tof", 2)])) }), detail)
}
/// Compute the repeat ground track semi-major axis; omega in rad/t, mu in L^3/t^2, result in L.
///
/// # Safety
/// Non-null input, output and detail must be aligned, readable or writable, and disjoint.
/// Each active call uses its own detail struct.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_repeat_ground_track_semi_major_axis(revs: u32, days: u32, omega: f64, mu: f64, out: *mut f64, detail: *mut RmOrbitErrorDetail) -> i32 {
    finish(boundary(out, 4, || { ricemath_orbit::low_thrust::repeat_ground_track_semi_major_axis(revs, days, omega, mu).map_err(|e| fault_of(&e, &["revs", "days", "omega", "mu"])) }), detail)
}
/// Compute the Clohessy-Wiltshire state transition matrix; `out` has 36 numbers, row by row; n in rad/t, t in t.
///
/// # Safety
/// Non-null input, output and detail must be aligned, readable or writable, and disjoint.
/// Each active call uses its own detail struct.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_cw_state_transition_f32(n: f32, t: f32, out: *mut [f32; 36], detail: *mut RmOrbitErrorDetail) -> i32 {
    finish(boundary(out, 2, || { ricemath_orbit::relative::cw_state_transition(n, t).map(|m| { let mut f = [0.0; 36]; for (c, x) in f.iter_mut().zip(m.iter().flatten()) { *c = *x; } f }).map_err(|e| fault_of(&e, &["n", "t"])) }), detail)
}
/// Propagate a relative state (position in L, velocity in L/t) with the Clohessy-Wiltshire equations.
///
/// # Safety
/// Non-null input, output and detail must be aligned, readable or writable, and disjoint.
/// Each active call uses its own detail struct.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_cw_propagate_f32(state: *const RmOrbitState<f32>, n: f32, t: f32, out: *mut RmOrbitState<f32>, detail: *mut RmOrbitErrorDetail) -> i32 {
    // SAFETY: the exporting caller guarantees a readable aligned state; null was checked.
    finish(boundary(out, 3, || { nonnull(state, 0, "state")?; let s = unsafe { state.read() }; ricemath_orbit::relative::cw_propagate(s.r, s.v, n, t).map(|(r, v)| RmOrbitState { r, v }).map_err(|e| mapped_fault(&e, &[("r0", 0), ("v0", 0), ("n", 1), ("t", 2)])) }), detail)
}
/// Compute the two burns of a Clohessy-Wiltshire rendezvous: v1 is the first burn, v2 the second, in L/t.
///
/// # Safety
/// Non-null input, output and detail must be aligned, readable or writable, and disjoint.
/// Each active call uses its own detail struct.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_cw_two_impulse_f32(state: *const RmOrbitState<f32>, n: f32, tof: f32, out: *mut RmOrbitLambert<f32>, detail: *mut RmOrbitErrorDetail) -> i32 {
    // SAFETY: the exporting caller guarantees a readable aligned state; null was checked.
    finish(boundary(out, 3, || { nonnull(state, 0, "state")?; let s = unsafe { state.read() }; ricemath_orbit::relative::cw_two_impulse(s.r, s.v, n, tof).map(|(v1, v2)| RmOrbitLambert { v1, v2 }).map_err(|e| mapped_fault(&e, &[("r0", 0), ("v0", 0), ("n", 1), ("tof", 2)])) }), detail)
}
/// Compute the repeat ground track semi-major axis; omega in rad/t, mu in L^3/t^2, result in L.
///
/// # Safety
/// Non-null input, output and detail must be aligned, readable or writable, and disjoint.
/// Each active call uses its own detail struct.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_repeat_ground_track_semi_major_axis_f32(revs: u32, days: u32, omega: f32, mu: f32, out: *mut f32, detail: *mut RmOrbitErrorDetail) -> i32 {
    finish(boundary(out, 4, || { ricemath_orbit::low_thrust::repeat_ground_track_semi_major_axis(revs, days, omega, mu).map_err(|e| fault_of(&e, &["revs", "days", "omega", "mu"])) }), detail)
}

// Part 2 exports are appended after the first 35, in the order of the Python binding.
#[rustfmt::skip]
many!("Compute `flight_path_angle`; angle in radians.", rm_orbit_flight_path_angle, rm_orbit_flight_path_angle_f32, ricemath_orbit::classical::flight_path_angle, e, nu);
#[rustfmt::skip]
many!("Compute `radius_at_true`; lengths in L, angle in radians.", rm_orbit_radius_at_true, rm_orbit_radius_at_true_f32, ricemath_orbit::classical::radius_at_true, p, e, nu);
#[rustfmt::skip]
many!("Compute `speed_at_true`; lengths in L, times in t, angle in radians.", rm_orbit_speed_at_true, rm_orbit_speed_at_true_f32, ricemath_orbit::classical::speed_at_true, p, e, nu, mu);
#[rustfmt::skip]
many!("Compute `true_at_radius`; lengths in L, result in radians.", rm_orbit_true_at_radius, rm_orbit_true_at_radius_f32, ricemath_orbit::classical::true_at_radius, p, e, r);
#[rustfmt::skip]
many!("Compute `mean_longitude_from_true`; angles in radians.", rm_orbit_mean_longitude_from_true, rm_orbit_mean_longitude_from_true_f32, ricemath_orbit::equinoctial::mean_longitude_from_true, f, g, true_longitude);
#[rustfmt::skip]
many!("Compute `eccentric_longitude_from_mean`; angles in radians.", rm_orbit_eccentric_longitude_from_mean, rm_orbit_eccentric_longitude_from_mean_f32, ricemath_orbit::equinoctial::eccentric_longitude_from_mean, f, g, mean_longitude);
#[rustfmt::skip]
many!("Compute `true_longitude_from_mean`; angles in radians.", rm_orbit_true_longitude_from_mean, rm_orbit_true_longitude_from_mean_f32, ricemath_orbit::equinoctial::true_longitude_from_mean, f, g, mean_longitude);
#[rustfmt::skip]
structured!("Compute `propagate_j2_secular`; lengths in L, times in t, mu in L^3/t^2, angles in radians.", rm_orbit_propagate_j2_secular, rm_orbit_propagate_j2_secular_f32, ricemath_orbit::propagate::propagate_j2_secular, RmOrbitClassical, (elements: RmOrbitClassical), (dt, mu, j2, r_eq), 5, &[("p", 0), ("e", 0), ("i", 0), ("raan", 0), ("argp", 0), ("nu", 0), ("dt", 1), ("mu", 2), ("j2", 3), ("r_eq", 4)]);

/// A three-element vector.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmOrbitVector {
    /// Components in the unit of the inputs.
    pub v: [f64; 3],
}
/// A three-element vector.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmOrbitVectorF32 {
    /// Components in the unit of the inputs.
    pub v: [f32; 3],
}
/// Minimum-energy semi-major axis and time.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmOrbitPair {
    /// Semi-major axis in L.
    pub axis: f64,
    /// Flight time in t.
    pub time: f64,
}
/// Minimum-energy semi-major axis and time.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmOrbitPairF32 {
    /// Semi-major axis in L.
    pub axis: f32,
    /// Flight time in t.
    pub time: f32,
}
/// Delaunay variables.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmOrbitDelaunay {
    /// Action `sqrt(mu a)`.
    pub big_l: f64,
    /// Action `sqrt(mu p)`.
    pub big_g: f64,
    /// Signed action `G cos(i)`.
    pub big_h: f64,
    /// Mean anomaly in radians.
    pub l: f64,
    /// Periapsis argument in radians.
    pub g: f64,
    /// Node longitude in radians.
    pub h: f64,
}
/// Delaunay variables.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmOrbitDelaunayF32 {
    /// Action `sqrt(mu a)`.
    pub big_l: f32,
    /// Action `sqrt(mu p)`.
    pub big_g: f32,
    /// Signed action `G cos(i)`.
    pub big_h: f32,
    /// Mean anomaly in radians.
    pub l: f32,
    /// Periapsis argument in radians.
    pub g: f32,
    /// Node longitude in radians.
    pub h: f32,
}
macro_rules! delaunay_convert {
    ($plain:ident, $t:ty) => {
        impl From<ricemath_orbit::classical::Delaunay<$t>> for $plain {
            fn from(d: ricemath_orbit::classical::Delaunay<$t>) -> Self {
                Self {
                    big_l: d.big_l,
                    big_g: d.big_g,
                    big_h: d.big_h,
                    l: d.l,
                    g: d.g,
                    h: d.h,
                }
            }
        }
        impl From<$plain> for ricemath_orbit::classical::Delaunay<$t> {
            fn from(d: $plain) -> Self {
                Self {
                    big_l: d.big_l,
                    big_g: d.big_g,
                    big_h: d.big_h,
                    l: d.l,
                    g: d.g,
                    h: d.h,
                }
            }
        }
    };
}
delaunay_convert!(RmOrbitDelaunay, f64);
delaunay_convert!(RmOrbitDelaunayF32, f32);

const DELAUNAY_INPUTS: &[(&str, i32)] = &[
    ("big_l", 0),
    ("big_g", 0),
    ("big_h", 0),
    ("l", 0),
    ("g", 0),
    ("h", 0),
    ("mu", 1),
];

fn read3<T: Copy>(
    pointer: *const [T; 3],
    position: i32,
    field: &'static str,
) -> Result<[T; 3], Fault> {
    nonnull(pointer, position, field)?;
    // SAFETY: the caller guarantees an aligned readable array; null was checked.
    Ok(unsafe { pointer.read() })
}
fn read_one<T: Copy>(pointer: *const T, position: i32, field: &'static str) -> Result<T, Fault> {
    nonnull(pointer, position, field)?;
    // SAFETY: the caller guarantees an aligned readable struct; null was checked.
    Ok(unsafe { pointer.read() })
}
fn branch(code: i32) -> Result<bool, Error> {
    match code {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(Error::InvalidInput {
            name: "right_branch",
            reason: "must be 0 (left) or 1 (right)",
        }),
    }
}
const LAMBERT_MULTI_INPUTS: &[(&str, i32)] = &[
    ("r1", 0),
    ("r2", 1),
    ("tof", 2),
    ("mu", 3),
    ("direction", 4),
    ("revs", 5),
    ("right_branch", 6),
];
const LAMBERT_INPUTS: &[(&str, i32)] = &[
    ("r1", 0),
    ("r2", 1),
    ("tof", 2),
    ("mu", 3),
    ("direction", 4),
];
const LAMBERT_BOUND_INPUTS: &[(&str, i32)] = &[("r1", 0), ("r2", 1), ("mu", 2), ("direction", 3)];

// Each export below: inputs are aligned and readable; `out` and `detail` are null or writable and disjoint.
/// Add two vectors of three values; units follow the inputs.
///
/// # Safety
/// Inputs are null or readable; `out` and `detail` are null or writable and disjoint.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_add(a: *const [f64; 3], b: *const [f64; 3], out: *mut RmOrbitVector, detail: *mut RmOrbitErrorDetail) -> i32 { finish(boundary(out, 2, || Ok(RmOrbitVector { v: ricemath_orbit::vector::add(read3(a, 0, "a")?, read3(b, 1, "b")?) })), detail) }
/// Add two vectors of three values; units follow the inputs.
///
/// # Safety
/// Inputs are null or readable; `out` and `detail` are null or writable and disjoint.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_add_f32(a: *const [f32; 3], b: *const [f32; 3], out: *mut RmOrbitVectorF32, detail: *mut RmOrbitErrorDetail) -> i32 { finish(boundary(out, 2, || Ok(RmOrbitVectorF32 { v: ricemath_orbit::vector::add(read3(a, 0, "a")?, read3(b, 1, "b")?) })), detail) }
/// Subtract two vectors of three values; units follow the inputs.
///
/// # Safety
/// Inputs are null or readable; `out` and `detail` are null or writable and disjoint.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_sub(a: *const [f64; 3], b: *const [f64; 3], out: *mut RmOrbitVector, detail: *mut RmOrbitErrorDetail) -> i32 { finish(boundary(out, 2, || Ok(RmOrbitVector { v: ricemath_orbit::vector::sub(read3(a, 0, "a")?, read3(b, 1, "b")?) })), detail) }
/// Subtract two vectors of three values; units follow the inputs.
///
/// # Safety
/// Inputs are null or readable; `out` and `detail` are null or writable and disjoint.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_sub_f32(a: *const [f32; 3], b: *const [f32; 3], out: *mut RmOrbitVectorF32, detail: *mut RmOrbitErrorDetail) -> i32 { finish(boundary(out, 2, || Ok(RmOrbitVectorF32 { v: ricemath_orbit::vector::sub(read3(a, 0, "a")?, read3(b, 1, "b")?) })), detail) }
/// Scale a vector of three values by `s`.
///
/// # Safety
/// The input is null or readable; `out` and `detail` are null or writable and disjoint.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_scale(s: f64, a: *const [f64; 3], out: *mut RmOrbitVector, detail: *mut RmOrbitErrorDetail) -> i32 { finish(boundary(out, 2, || Ok(RmOrbitVector { v: ricemath_orbit::vector::scale(s, read3(a, 1, "a")?) })), detail) }
/// Scale a vector of three values by `s`.
///
/// # Safety
/// The input is null or readable; `out` and `detail` are null or writable and disjoint.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_scale_f32(s: f32, a: *const [f32; 3], out: *mut RmOrbitVectorF32, detail: *mut RmOrbitErrorDetail) -> i32 { finish(boundary(out, 2, || Ok(RmOrbitVectorF32 { v: ricemath_orbit::vector::scale(s, read3(a, 1, "a")?) })), detail) }
/// Dot product of two vectors of three values.
///
/// # Safety
/// Inputs are null or readable; `out` and `detail` are null or writable and disjoint.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_dot(a: *const [f64; 3], b: *const [f64; 3], out: *mut f64, detail: *mut RmOrbitErrorDetail) -> i32 { finish(boundary(out, 2, || Ok(ricemath_orbit::vector::dot(read3(a, 0, "a")?, read3(b, 1, "b")?))), detail) }
/// Dot product of two vectors of three values.
///
/// # Safety
/// Inputs are null or readable; `out` and `detail` are null or writable and disjoint.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_dot_f32(a: *const [f32; 3], b: *const [f32; 3], out: *mut f32, detail: *mut RmOrbitErrorDetail) -> i32 { finish(boundary(out, 2, || Ok(ricemath_orbit::vector::dot(read3(a, 0, "a")?, read3(b, 1, "b")?))), detail) }
/// Cross product of two vectors of three values.
///
/// # Safety
/// Inputs are null or readable; `out` and `detail` are null or writable and disjoint.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_cross(a: *const [f64; 3], b: *const [f64; 3], out: *mut RmOrbitVector, detail: *mut RmOrbitErrorDetail) -> i32 { finish(boundary(out, 2, || Ok(RmOrbitVector { v: ricemath_orbit::vector::cross(read3(a, 0, "a")?, read3(b, 1, "b")?) })), detail) }
/// Cross product of two vectors of three values.
///
/// # Safety
/// Inputs are null or readable; `out` and `detail` are null or writable and disjoint.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_cross_f32(a: *const [f32; 3], b: *const [f32; 3], out: *mut RmOrbitVectorF32, detail: *mut RmOrbitErrorDetail) -> i32 { finish(boundary(out, 2, || Ok(RmOrbitVectorF32 { v: ricemath_orbit::vector::cross(read3(a, 0, "a")?, read3(b, 1, "b")?) })), detail) }
/// Euclidean norm of a vector of three values.
///
/// # Safety
/// The input is null or readable; `out` and `detail` are null or writable and disjoint.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_norm(a: *const [f64; 3], out: *mut f64, detail: *mut RmOrbitErrorDetail) -> i32 { finish(boundary(out, 1, || Ok(ricemath_orbit::vector::norm(read3(a, 0, "a")?))), detail) }
/// Euclidean norm of a vector of three values.
///
/// # Safety
/// The input is null or readable; `out` and `detail` are null or writable and disjoint.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_norm_f32(a: *const [f32; 3], out: *mut f32, detail: *mut RmOrbitErrorDetail) -> i32 { finish(boundary(out, 1, || Ok(ricemath_orbit::vector::norm(read3(a, 0, "a")?))), detail) }
/// Convert classical elements to Delaunay variables; mu in L^3/t^2.
///
/// # Safety
/// The input is null or readable; `out` and `detail` are null or writable and disjoint.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_classical_to_delaunay(elements: *const RmOrbitClassical<f64>, mu: f64, out: *mut RmOrbitDelaunay, detail: *mut RmOrbitErrorDetail) -> i32 { finish(boundary(out, 2, || { let e = read_one(elements, 0, "elements")?; ricemath_orbit::classical::classical_to_delaunay(e.into(), mu).map(Into::into).map_err(|x| mapped_fault(&x, CLASSICAL_INPUTS)) }), detail) }
/// Convert classical elements to Delaunay variables; mu in L^3/t^2.
///
/// # Safety
/// The input is null or readable; `out` and `detail` are null or writable and disjoint.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_classical_to_delaunay_f32(elements: *const RmOrbitClassical<f32>, mu: f32, out: *mut RmOrbitDelaunayF32, detail: *mut RmOrbitErrorDetail) -> i32 { finish(boundary(out, 2, || { let e = read_one(elements, 0, "elements")?; ricemath_orbit::classical::classical_to_delaunay(e.into(), mu).map(Into::into).map_err(|x| mapped_fault(&x, CLASSICAL_INPUTS)) }), detail) }
/// Convert Delaunay variables to classical elements; mu in L^3/t^2.
///
/// # Safety
/// The input is null or readable; `out` and `detail` are null or writable and disjoint.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_delaunay_to_classical(d: *const RmOrbitDelaunay, mu: f64, out: *mut RmOrbitClassical<f64>, detail: *mut RmOrbitErrorDetail) -> i32 { finish(boundary(out, 2, || { let d = read_one(d, 0, "d")?; ricemath_orbit::classical::delaunay_to_classical(d.into(), mu).map(Into::into).map_err(|x| mapped_fault(&x, DELAUNAY_INPUTS)) }), detail) }
/// Convert Delaunay variables to classical elements; mu in L^3/t^2.
///
/// # Safety
/// The input is null or readable; `out` and `detail` are null or writable and disjoint.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_delaunay_to_classical_f32(d: *const RmOrbitDelaunayF32, mu: f32, out: *mut RmOrbitClassical<f32>, detail: *mut RmOrbitErrorDetail) -> i32 { finish(boundary(out, 2, || { let d = read_one(d, 0, "d")?; ricemath_orbit::classical::delaunay_to_classical(d.into(), mu).map(Into::into).map_err(|x| mapped_fault(&x, DELAUNAY_INPUTS)) }), detail) }
/// Lambert velocities with revolutions; direction 0 or 1, `right_branch` 0 or 1.
///
/// # Safety
/// Inputs are null or readable; `out` and `detail` are null or writable and disjoint.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_lambert_multi(r1: *const [f64; 3], r2: *const [f64; 3], tof: f64, mu: f64, direction: i32, revs: u32, right_branch: i32, out: *mut RmOrbitLambert<f64>, detail: *mut RmOrbitErrorDetail) -> i32 { finish(boundary(out, 7, || { let (a, b) = (read3(r1, 0, "r1")?, read3(r2, 1, "r2")?); let f = |x: Error| mapped_fault(&x, LAMBERT_MULTI_INPUTS); let dir = crate::direction(direction).map_err(f)?; let right = branch(right_branch).map_err(f)?; ricemath_orbit::lambert::lambert_multi(a, b, tof, mu, dir, revs, right).map(Into::into).map_err(f) }), detail) }
/// Lambert velocities with revolutions; direction 0 or 1, `right_branch` 0 or 1.
///
/// # Safety
/// Inputs are null or readable; `out` and `detail` are null or writable and disjoint.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_lambert_multi_f32(r1: *const [f32; 3], r2: *const [f32; 3], tof: f32, mu: f32, direction: i32, revs: u32, right_branch: i32, out: *mut RmOrbitLambert<f32>, detail: *mut RmOrbitErrorDetail) -> i32 { finish(boundary(out, 7, || { let (a, b) = (read3(r1, 0, "r1")?, read3(r2, 1, "r2")?); let f = |x: Error| mapped_fault(&x, LAMBERT_MULTI_INPUTS); let dir = crate::direction(direction).map_err(f)?; let right = branch(right_branch).map_err(f)?; ricemath_orbit::lambert::lambert_multi(a, b, tof, mu, dir, revs, right).map(Into::into).map_err(f) }), detail) }
/// Izzo Lambert velocities; direction 0 or 1.
///
/// # Safety
/// Inputs are null or readable; `out` and `detail` are null or writable and disjoint.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_lambert_izzo(r1: *const [f64; 3], r2: *const [f64; 3], tof: f64, mu: f64, direction: i32, out: *mut RmOrbitLambert<f64>, detail: *mut RmOrbitErrorDetail) -> i32 { finish(boundary(out, 5, || { let (a, b) = (read3(r1, 0, "r1")?, read3(r2, 1, "r2")?); let f = |x: Error| mapped_fault(&x, LAMBERT_INPUTS); let dir = crate::direction(direction).map_err(f)?; ricemath_orbit::lambert_izzo::lambert_izzo(a, b, tof, mu, dir).map(Into::into).map_err(f) }), detail) }
/// Izzo Lambert velocities; direction 0 or 1.
///
/// # Safety
/// Inputs are null or readable; `out` and `detail` are null or writable and disjoint.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_lambert_izzo_f32(r1: *const [f32; 3], r2: *const [f32; 3], tof: f32, mu: f32, direction: i32, out: *mut RmOrbitLambert<f32>, detail: *mut RmOrbitErrorDetail) -> i32 { finish(boundary(out, 5, || { let (a, b) = (read3(r1, 0, "r1")?, read3(r2, 1, "r2")?); let f = |x: Error| mapped_fault(&x, LAMBERT_INPUTS); let dir = crate::direction(direction).map_err(f)?; ricemath_orbit::lambert_izzo::lambert_izzo(a, b, tof, mu, dir).map(Into::into).map_err(f) }), detail) }
/// Izzo Lambert velocities with revolutions; direction 0 or 1, `right_branch` 0 or 1 (the larger `x`).
///
/// # Safety
/// Inputs are null or readable; `out` and `detail` are null or writable and disjoint.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_lambert_izzo_multi(r1: *const [f64; 3], r2: *const [f64; 3], tof: f64, mu: f64, direction: i32, revs: u32, right_branch: i32, out: *mut RmOrbitLambert<f64>, detail: *mut RmOrbitErrorDetail) -> i32 { finish(boundary(out, 7, || { let (a, b) = (read3(r1, 0, "r1")?, read3(r2, 1, "r2")?); let f = |x: Error| mapped_fault(&x, LAMBERT_MULTI_INPUTS); let dir = crate::direction(direction).map_err(f)?; let right = branch(right_branch).map_err(f)?; ricemath_orbit::lambert_izzo::lambert_izzo_multi(a, b, tof, mu, dir, revs, right).map(Into::into).map_err(f) }), detail) }
/// Izzo Lambert velocities with revolutions; direction 0 or 1, `right_branch` 0 or 1 (the larger `x`).
///
/// # Safety
/// Inputs are null or readable; `out` and `detail` are null or writable and disjoint.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_lambert_izzo_multi_f32(r1: *const [f32; 3], r2: *const [f32; 3], tof: f32, mu: f32, direction: i32, revs: u32, right_branch: i32, out: *mut RmOrbitLambert<f32>, detail: *mut RmOrbitErrorDetail) -> i32 { finish(boundary(out, 7, || { let (a, b) = (read3(r1, 0, "r1")?, read3(r2, 1, "r2")?); let f = |x: Error| mapped_fault(&x, LAMBERT_MULTI_INPUTS); let dir = crate::direction(direction).map_err(f)?; let right = branch(right_branch).map_err(f)?; ricemath_orbit::lambert_izzo::lambert_izzo_multi(a, b, tof, mu, dir, revs, right).map(Into::into).map_err(f) }), detail) }
/// Minimum-energy semi-major axis and time; direction 0 or 1.
///
/// # Safety
/// Inputs are null or readable; `out` and `detail` are null or writable and disjoint.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_lambert_min_energy(r1: *const [f64; 3], r2: *const [f64; 3], mu: f64, direction: i32, out: *mut RmOrbitPair, detail: *mut RmOrbitErrorDetail) -> i32 { finish(boundary(out, 4, || { let (a, b) = (read3(r1, 0, "r1")?, read3(r2, 1, "r2")?); let f = |x: Error| mapped_fault(&x, LAMBERT_BOUND_INPUTS); let dir = crate::direction(direction).map_err(f)?; ricemath_orbit::lambert::lambert_min_energy(a, b, mu, dir).map(|(axis, time)| RmOrbitPair { axis, time }).map_err(f) }), detail) }
/// Minimum-energy semi-major axis and time; direction 0 or 1.
///
/// # Safety
/// Inputs are null or readable; `out` and `detail` are null or writable and disjoint.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_lambert_min_energy_f32(r1: *const [f32; 3], r2: *const [f32; 3], mu: f32, direction: i32, out: *mut RmOrbitPairF32, detail: *mut RmOrbitErrorDetail) -> i32 { finish(boundary(out, 4, || { let (a, b) = (read3(r1, 0, "r1")?, read3(r2, 1, "r2")?); let f = |x: Error| mapped_fault(&x, LAMBERT_BOUND_INPUTS); let dir = crate::direction(direction).map_err(f)?; ricemath_orbit::lambert::lambert_min_energy(a, b, mu, dir).map(|(axis, time)| RmOrbitPairF32 { axis, time }).map_err(f) }), detail) }
/// Parabolic flight time bound; direction 0 or 1.
///
/// # Safety
/// Inputs are null or readable; `out` and `detail` are null or writable and disjoint.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_lambert_parabolic_time(r1: *const [f64; 3], r2: *const [f64; 3], mu: f64, direction: i32, out: *mut f64, detail: *mut RmOrbitErrorDetail) -> i32 { finish(boundary(out, 4, || { let (a, b) = (read3(r1, 0, "r1")?, read3(r2, 1, "r2")?); let f = |x: Error| mapped_fault(&x, LAMBERT_BOUND_INPUTS); let dir = crate::direction(direction).map_err(f)?; ricemath_orbit::lambert::lambert_parabolic_time(a, b, mu, dir).map_err(f) }), detail) }
/// Parabolic flight time bound; direction 0 or 1.
///
/// # Safety
/// Inputs are null or readable; `out` and `detail` are null or writable and disjoint.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_lambert_parabolic_time_f32(r1: *const [f32; 3], r2: *const [f32; 3], mu: f32, direction: i32, out: *mut f32, detail: *mut RmOrbitErrorDetail) -> i32 { finish(boundary(out, 4, || { let (a, b) = (read3(r1, 0, "r1")?, read3(r2, 1, "r2")?); let f = |x: Error| mapped_fault(&x, LAMBERT_BOUND_INPUTS); let dir = crate::direction(direction).map_err(f)?; ricemath_orbit::lambert::lambert_parabolic_time(a, b, mu, dir).map_err(f) }), detail) }

/// WGS-72 gravity constants (the default of the published test cases).
pub const RM_ORBIT_GRAVITY_WGS72: i32 = 0;
/// WGS-84 gravity constants.
pub const RM_ORBIT_GRAVITY_WGS84: i32 = 1;

/// The fields of a two-line element set, in the units of the file (angles in degrees).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmOrbitTle {
    /// Catalog number.
    pub satnum: u32,
    /// Classification character.
    pub classification: u8,
    /// Launch designator, 8 ASCII characters.
    pub designator: [u8; 8],
    /// Epoch year, 4 digits.
    pub epoch_year: u32,
    /// Epoch day of the year with fraction.
    pub epoch_day: f64,
    /// Mean motion first derivative over 2, rev/day^2.
    pub ndot: f64,
    /// Mean motion second derivative over 6, rev/day^3.
    pub nddot: f64,
    /// Drag term, 1/earth radii.
    pub bstar: f64,
    /// Ephemeris type digit.
    pub ephemeris_type: u8,
    /// Element set number.
    pub element_number: u32,
    /// Inclination, degrees.
    pub inclination: f64,
    /// Right ascension of the ascending node, degrees.
    pub raan: f64,
    /// Eccentricity.
    pub eccentricity: f64,
    /// Argument of perigee, degrees.
    pub arg_perigee: f64,
    /// Mean anomaly, degrees.
    pub mean_anomaly: f64,
    /// Mean motion, revolutions per day.
    pub mean_motion: f64,
    /// Revolution number at epoch.
    pub rev_number: u32,
}

/// An initialized SGP4 model. The words are opaque: fill them only with `rm_orbit_sgp4_init`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmOrbitSgp4 {
    /// Opaque storage.
    pub words: [u64; 64],
}

const _: () = {
    assert!(size_of::<ricemath_orbit::Sgp4>() <= size_of::<RmOrbitSgp4>());
    assert!(align_of::<ricemath_orbit::Sgp4>() <= align_of::<RmOrbitSgp4>());
};

impl From<ricemath_orbit::tle::Tle> for RmOrbitTle {
    fn from(t: ricemath_orbit::tle::Tle) -> Self {
        Self {
            satnum: t.satnum,
            classification: t.classification,
            designator: t.designator,
            epoch_year: t.epoch_year,
            epoch_day: t.epoch_day,
            ndot: t.ndot,
            nddot: t.nddot,
            bstar: t.bstar,
            ephemeris_type: t.ephemeris_type,
            element_number: t.element_number,
            inclination: t.inclination,
            raan: t.raan,
            eccentricity: t.eccentricity,
            arg_perigee: t.arg_perigee,
            mean_anomaly: t.mean_anomaly,
            mean_motion: t.mean_motion,
            rev_number: t.rev_number,
        }
    }
}

impl From<RmOrbitTle> for ricemath_orbit::tle::Tle {
    fn from(t: RmOrbitTle) -> Self {
        Self {
            satnum: t.satnum,
            classification: t.classification,
            designator: t.designator,
            epoch_year: t.epoch_year,
            epoch_day: t.epoch_day,
            ndot: t.ndot,
            nddot: t.nddot,
            bstar: t.bstar,
            ephemeris_type: t.ephemeris_type,
            element_number: t.element_number,
            inclination: t.inclination,
            raan: t.raan,
            eccentricity: t.eccentricity,
            arg_perigee: t.arg_perigee,
            mean_anomaly: t.mean_anomaly,
            mean_motion: t.mean_motion,
            rev_number: t.rev_number,
        }
    }
}

// Read `len` bytes at `pointer` as UTF-8 text; the caller guarantees readable memory.
fn text<'a>(
    pointer: *const c_char,
    len: u64,
    position: i32,
    field: &'static str,
) -> Result<&'a str, Fault> {
    nonnull(pointer, position, field)?;
    let bad = |reason| Fault {
        code: RM_ORBIT_INVALID_INPUT + 256 * (position + 1),
        field,
        reason,
    };
    let len = usize::try_from(len).map_err(|_| bad("the length is too large"))?;
    // SAFETY: the exporting caller guarantees `len` readable bytes at the non-null pointer.
    let bytes = unsafe { core::slice::from_raw_parts(pointer.cast::<u8>(), len) };
    core::str::from_utf8(bytes).map_err(|_| bad("the text must be UTF-8"))
}

fn sgp4_fault(e: ricemath_orbit::Sgp4Error, field: &'static str, position: i32) -> Fault {
    use ricemath_orbit::Sgp4Error as S;
    let (kind, reason) = match e {
        S::EccentricityOutOfRange => (RM_ORBIT_INVALID_INPUT, "the eccentricity is out of range"),
        S::NegativeMeanMotion => (
            RM_ORBIT_INVALID_INPUT,
            "the mean motion must be positive and finite",
        ),
        S::InvalidInput => (
            RM_ORBIT_INVALID_INPUT,
            "the input must be finite and within range",
        ),
        S::DeepSpaceNotSupported => (
            RM_ORBIT_INVALID_INPUT,
            "deep-space orbits (period 225 minutes or more) are not supported",
        ),
        S::DecayedSatellite => (RM_ORBIT_NO_VALUE, "the satellite has decayed"),
        S::NoConvergence => (
            RM_ORBIT_NO_CONVERGENCE,
            "the Kepler equation did not converge",
        ),
        _ => (RM_ORBIT_UNKNOWN_ERROR, "unknown SGP4 error"),
    };
    let named = kind == RM_ORBIT_INVALID_INPUT;
    Fault {
        code: if named {
            kind + 256 * (position + 1)
        } else {
            kind
        },
        field: if named { field } else { "" },
        reason,
    }
}

const TLE_INPUTS: &[(&str, i32)] = &[("line1", 0), ("line2", 2)];

/// Check digit of the first 68 characters of a TLE line, 0 to 9. `line` has `len` bytes, no NUL needed.
///
/// # Safety
/// `line` is null or readable for `len` bytes; `out` and `detail` are null or writable and disjoint.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_tle_checksum(line: *const c_char, len: u64, out: *mut u8, detail: *mut RmOrbitErrorDetail) -> i32 { finish(boundary(out, 2, || Ok(ricemath_orbit::tle::tle_checksum(text(line, len, 0, "line")?))), detail) }

/// Parse two TLE lines (69 ASCII characters each) into the fields of the file; angles in degrees.
///
/// # Safety
/// Line pointers are null or readable for their lengths; `out` and `detail` are null or writable and disjoint.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_parse_tle(line1: *const c_char, len1: u64, line2: *const c_char, len2: u64, out: *mut RmOrbitTle, detail: *mut RmOrbitErrorDetail) -> i32 { finish(boundary(out, 4, || { let (a, b) = (text(line1, len1, 0, "line1")?, text(line2, len2, 2, "line2")?); ricemath_orbit::tle::parse_tle(a, b).map(Into::into).map_err(|x| mapped_fault(&x, TLE_INPUTS)) }), detail) }

/// Prepare an SGP4 model from the parsed TLE; `gravity` is 0 (WGS-72, the default) or 1 (WGS-84).
///
/// # Safety
/// Inputs are null or readable; `out` and `detail` are null or writable and disjoint.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_sgp4_init(tle: *const RmOrbitTle, gravity: i32, out: *mut RmOrbitSgp4, detail: *mut RmOrbitErrorDetail) -> i32 { finish(boundary(out, 2, || {
    let t = read_one(tle, 0, "tle")?;
    let g = match gravity { RM_ORBIT_GRAVITY_WGS72 => ricemath_orbit::GravityConstants::Wgs72, RM_ORBIT_GRAVITY_WGS84 => ricemath_orbit::GravityConstants::Wgs84, _ => return Err(Fault { code: RM_ORBIT_INVALID_INPUT + 256 * 2, field: "gravity", reason: "must be 0 (WGS-72) or 1 (WGS-84)" }) };
    let model = ricemath_orbit::sgp4_init(&t.into(), g).map_err(|e| sgp4_fault(e, "tle", 0))?;
    let mut words = [0_u64; 64];
    // SAFETY: `words` is 8-aligned and at least as large as `Sgp4`, checked at compile time.
    unsafe { words.as_mut_ptr().cast::<ricemath_orbit::Sgp4>().write(model) };
    Ok(RmOrbitSgp4 { words })
}), detail) }

/// Position (km) and velocity (km/s) in TEME at `minutes` from the TLE epoch (any sign).
///
/// # Safety
/// `model` is null or readable and made by `rm_orbit_sgp4_init`; `out` and `detail` are null or writable and disjoint.
#[rustfmt::skip]
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orbit_sgp4_propagate(model: *const RmOrbitSgp4, minutes: f64, out: *mut RmOrbitState<f64>, detail: *mut RmOrbitErrorDetail) -> i32 { finish(boundary(out, 2, || {
    let m = read_one(model, 0, "model")?;
    // SAFETY: the words came from `rm_orbit_sgp4_init`, so they hold a valid `Sgp4` (floats only).
    let core: ricemath_orbit::Sgp4 = unsafe { m.words.as_ptr().cast::<ricemath_orbit::Sgp4>().read() };
    ricemath_orbit::sgp4_propagate(&core, minutes).map(Into::into).map_err(|e| sgp4_fault(e, "minutes", 1))
}), detail) }

<<<<<<< HEAD
mod batch_c;
=======
mod number_forms;
pub use number_forms::*;
>>>>>>> 8127b7ac3c3cdbae680d6a1572772c4dcb68a92d

pub mod measured_c;
pub mod propagate_c;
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


    macro_rules! check {
        ($t:ty, $f:ident($($arg:expr),*), $core:expr, $out:ty; [$($field:ident),*]; [$($vector:ident),*]) => {
            let expected = $core.expect("core result");
            let mut out = core::mem::MaybeUninit::<$out>::uninit();
            // SAFETY: inputs are live; out is aligned writable storage and detail is null.
            assert_eq!(unsafe { $f($($arg,)* out.as_mut_ptr(), null_mut()) }, 0);
            // SAFETY: a successful call initialized the whole output.
            let out = unsafe { out.assume_init() };
            $(assert_eq!(out.$field.to_bits(), expected.$field.to_bits());)*
            $(assert_eq!(out.$vector.map(<$t>::to_bits), expected.$vector.map(<$t>::to_bits));)*
        };
    }
    macro_rules! reject {
        ($f:ident($($arg:expr),*), $code:expr, $marker:expr) => {
            let mut out = $marker;
            // SAFETY: all non-null pointers refer to live aligned objects; detail is null.
            assert_eq!(unsafe { $f($($arg,)* &raw mut out, null_mut()) }, $code);
            assert_eq!(out, $marker);
        };
    }
    macro_rules! layout {
        ($t:ty, $ty:ident, $count:expr, $field:ident, $offset:expr) => {
            assert_eq!(size_of::<$ty<$t>>(), $count * size_of::<$t>());
            assert_eq!(core::mem::offset_of!($ty<$t>, $field), $offset * size_of::<$t>());
        };
    }
    macro_rules! struct_tests {
        ($test:ident, $t:ty, $c2s:ident, $s2c:ident, $e2s:ident, $s2e:ident, $c2e:ident, $e2c:ident, $j2:ident, $sun:ident, $lam:ident, $hoh:ident, $bi:ident, $plane:ident, $combined:ident, $ua:ident, $prop:ident) => {
            mod $test {
                use super::*;
                use core::ptr::{null, null_mut};
                use ricemath_orbit as orbit;
                fn inputs() -> (RmOrbitState<$t>, RmOrbitClassical<$t>, $t) {
                let mu = "398600.4418".parse::<$t>().expect("mu");
                let mut fields = include_str!("../../tests/fixtures/values.tsv").lines()
                    .find(|line| line.starts_with("propagate\t")).expect("propagation fixture")
                    .split_whitespace().skip(2);
                let mut next = || fields.next().expect("state component").parse::<$t>().expect("float");
                let s = RmOrbitState { r: [next(), next(), next()], v: [next(), next(), next()] };
                let c = RmOrbitClassical { p: 7000.0, e: 0.1, i: 0.5, raan: 1.0, argp: 2.0, nu: 0.3 };
                (s, c, mu)
                }
                #[test]
                fn bits_and_aliasing() {
                let (s, c, mu) = inputs();
                let e: RmOrbitEquinoctial<$t> = orbit::classical_to_equinoctial(c.into()).expect("elements").into();
                check!($t, $c2s(&raw const c, mu), orbit::classical_to_state(c.into(), mu), RmOrbitState<$t>; []; [r, v]);
                check!($t, $s2c(&raw const s, mu), orbit::state_to_classical(s.into(), mu), RmOrbitClassical<$t>; [p, e, i, raan, argp, nu]; []);
                check!($t, $e2s(&raw const e, mu), orbit::equinoctial_to_state(e.into(), mu), RmOrbitState<$t>; []; [r, v]);
                check!($t, $s2e(&raw const s, mu), orbit::state_to_equinoctial(s.into(), mu), RmOrbitEquinoctial<$t>; [p, f, g, h, k, l]; []);
                check!($t, $c2e(&raw const c), orbit::classical_to_equinoctial(c.into()), RmOrbitEquinoctial<$t>; [p, f, g, h, k, l]; []);
                check!($t, $e2c(&raw const e), orbit::equinoctial_to_classical(e.into()), RmOrbitClassical<$t>; [p, e, i, raan, argp, nu]; []);
                check!($t, $j2(7000.0, 0.001, 1.7, mu, 1.08263e-3, 6378.137), orbit::j2_rates(7000.0, 0.001, 1.7, mu, 1.08263e-3, 6378.137), RmOrbitJ2Rates<$t>; [raan_dot, argp_dot, mean_anomaly_dot]; []);
                check!($t, $hoh(7000.0, 42164.0, mu), orbit::hohmann(7000.0, 42164.0, mu), RmOrbitHohmann<$t>; [dv1, dv2, tof]; []);
                check!($t, $bi(7000.0, 100000.0, 42164.0, mu), orbit::bielliptic(7000.0, 100000.0, 42164.0, mu), RmOrbitBiElliptic<$t>; [dv1, dv2, dv3, tof]; []);
                check!($t, $prop(&raw const s, 600.0, mu), orbit::propagate(s.into(), 600.0, mu), RmOrbitState<$t>; []; [r, v]);
                let r1: [$t; 3] = [1.0, 0.0, 0.0];
                let r2: [$t; 3] = [0.0, 1.0, 0.0];
                for code in [0, 1] {
                    check!($t, $lam(&raw const r1, &raw const r2, 1.0, 1.0, code), orbit::lambert(r1, r2, 1.0, 1.0, direction(code).expect("direction")), RmOrbitLambert<$t>; []; [v1, v2]);
                }
                let r0 = orbit::vector::norm(s.r);
                let rv0 = orbit::vector::dot(s.r, s.v);
                let alpha = 2.0 / r0 - orbit::vector::dot(s.v, s.v) / mu;
                let mut out: $t = 123.0;
                // SAFETY: out is live and aligned; detail is null.
                assert_eq!(unsafe { $sun(7000.0, 0.001, 1.991e-7, mu, 1.08263e-3, 6378.137, &raw mut out, null_mut()) }, 0);
                assert_eq!(out.to_bits(), orbit::sun_synchronous_inclination(7000.0, 0.001, 1.991e-7, mu, 1.08263e-3, 6378.137).expect("core scalar").to_bits());
                // SAFETY: out is live and aligned; detail is null.
                assert_eq!(unsafe { $plane(7.5, 0.3, &raw mut out, null_mut()) }, 0);
                assert_eq!(out.to_bits(), orbit::plane_change::<$t>(7.5, 0.3).expect("core scalar").to_bits());
                // SAFETY: out is live and aligned; detail is null.
                assert_eq!(unsafe { $combined(7.5, 3.1, 0.5, &raw mut out, null_mut()) }, 0);
                assert_eq!(out.to_bits(), orbit::combined_plane_change::<$t>(7.5, 3.1, 0.5).expect("core scalar").to_bits());
                // SAFETY: out is live and aligned; detail is null.
                assert_eq!(unsafe { $ua(r0, rv0, alpha, 600.0, mu, &raw mut out, null_mut()) }, 0);
                assert_eq!(out.to_bits(), orbit::universal_anomaly(r0, rv0, alpha, 600.0, mu).expect("core scalar").to_bits());
                // SAFETY: out is live and aligned; detail is null.
                assert_eq!(unsafe { $plane(7.5, 0.0, &raw mut out, null_mut()) }, 0);
                assert_eq!(out.to_bits(), orbit::plane_change::<$t>(7.5, 0.0).expect("core scalar").to_bits());
                assert_eq!(out.to_bits(), <$t>::from(0_u16).to_bits());
                let mut inplace = s;
                // SAFETY: the input is copied before writing the same aligned state.
                assert_eq!(unsafe { $prop(&raw const inplace, 600.0, mu, &raw mut inplace, null_mut()) }, 0);
                let expected = orbit::propagate(s.into(), 600.0, mu).expect("propagation");
                assert_eq!(inplace.r.map(<$t>::to_bits), expected.r.map(<$t>::to_bits));
                assert_eq!(inplace.v.map(<$t>::to_bits), expected.v.map(<$t>::to_bits));
                }
                #[test]
                fn errors_and_layout() {
                let (s, c, mu) = inputs();
                let r1: [$t; 3] = [1.0, 0.0, 0.0];
                let r2: [$t; 3] = [0.0, 1.0, 0.0];
                let mut inplace = s;
                let marker = RmOrbitState { r: [123.0; 3], v: [123.0; 3] };
                let lm = RmOrbitLambert { v1: [123.0; 3], v2: [123.0; 3] };
                let bad = RmOrbitClassical { p: -1.0, ..c };
                let bad_s = RmOrbitState { v: [<$t>::NAN; 3], ..s };
                reject!($c2s(&raw const bad, mu), 257, marker);
                reject!($c2s(&raw const c, 0.0), 513, marker);
                reject!($prop(&raw const bad_s, 600.0, mu), 257, marker);
                reject!($prop(&raw const s, <$t>::NAN, mu), 513, marker);
                reject!($prop(&raw const s, 600.0, -1.0), 769, marker);
                reject!($lam(&raw const r1, &raw const r2, -1.0, 1.0, 0), 769, lm);
                reject!($lam(&raw const r1, &raw const r2, 1.0, 1.0, 2), 1281, lm);
                let collinear: [$t; 3] = [2.0, 0.0, 0.0];
                reject!($lam(&raw const r1, &raw const collinear, 1.0, 1.0, 0), 2, lm);
                reject!($hoh(0.0, 1.0, 1.0), 257, RmOrbitHohmann { dv1: 123.0, dv2: 123.0, tof: 123.0 });
                reject!($c2s(null(), mu), 260, marker);
                reject!($lam(null(), &raw const r2, 1.0, 1.0, 0), 260, lm);
                reject!($lam(&raw const r1, null(), 1.0, 1.0, 0), 516, lm);
                let mut detail = dirty_detail();
                let mut out = marker;
                // SAFETY: input, output and detail are live, aligned and disjoint.
                assert_eq!(unsafe { $c2s(&raw const bad, mu, &raw mut out, &raw mut detail) }, 257);
                assert_detail(detail, 257, "p", "must be finite and greater than 0");
                let mut out = lm;
                for (r2, dir, code, field, reason) in [
                    (&raw const collinear, 0, 2, "", "collinear positions do not fix a transfer plane"),
                    (&raw const r2, 2, 1281, "direction", "must be 0 (prograde) or 1 (retrograde)"),
                    (null(), 0, 516, "r2", "the pointer is null")
                ] {
                    // SAFETY: non-null inputs and disjoint outputs are live and aligned.
                    assert_eq!(unsafe { $lam(&raw const r1, r2, 1.0, 1.0, dir, &raw mut out, &raw mut detail) }, code);
                    assert_detail(detail, code, field, reason);
                    assert_eq!(out, lm);
                }
                // SAFETY: null output is accepted and checked before evaluation.
                assert_eq!(unsafe { $c2s(&raw const c, mu, null_mut(), null_mut()) }, 772);
                // SAFETY: null state is accepted and checked before evaluation.
                assert_eq!(unsafe { $prop(null(), 600.0, mu, &raw mut inplace, null_mut()) }, 260);
                // SAFETY: null output is accepted and checked before evaluation.
                assert_eq!(unsafe { $lam(&raw const r1, &raw const r2, 1.0, 1.0, 0, null_mut(), null_mut()) }, 1540);
                // SAFETY: null output is accepted and checked before evaluation.
                assert_eq!(unsafe { $j2(7000.0, 0.001, 1.7, mu, 1.08263e-3, 6378.137, null_mut(), null_mut()) }, 1796);
                layout!($t, RmOrbitState, 6, v, 3);
                layout!($t, RmOrbitClassical, 6, nu, 5);
                layout!($t, RmOrbitEquinoctial, 6, l, 5);
                layout!($t, RmOrbitLambert, 6, v2, 3);
                layout!($t, RmOrbitHohmann, 3, tof, 2);
                layout!($t, RmOrbitBiElliptic, 4, tof, 3);
                layout!($t, RmOrbitJ2Rates, 3, mean_anomaly_dot, 2);
                }
            }
        };
    }
    struct_tests!(structs_f64, f64, rm_orbit_classical_to_state, rm_orbit_state_to_classical, rm_orbit_equinoctial_to_state, rm_orbit_state_to_equinoctial, rm_orbit_classical_to_equinoctial, rm_orbit_equinoctial_to_classical, rm_orbit_j2_rates, rm_orbit_sun_synchronous_inclination, rm_orbit_lambert, rm_orbit_hohmann, rm_orbit_bielliptic, rm_orbit_plane_change, rm_orbit_combined_plane_change, rm_orbit_universal_anomaly, rm_orbit_propagate);
    struct_tests!(structs_f32, f32, rm_orbit_classical_to_state_f32, rm_orbit_state_to_classical_f32, rm_orbit_equinoctial_to_state_f32, rm_orbit_state_to_equinoctial_f32, rm_orbit_classical_to_equinoctial_f32, rm_orbit_equinoctial_to_classical_f32, rm_orbit_j2_rates_f32, rm_orbit_sun_synchronous_inclination_f32, rm_orbit_lambert_f32, rm_orbit_hohmann_f32, rm_orbit_bielliptic_f32, rm_orbit_plane_change_f32, rm_orbit_combined_plane_change_f32, rm_orbit_universal_anomaly_f32, rm_orbit_propagate_f32);
}

macro_rules! batch_export {
    ($name:ident, $core:path, $a:ident, $alen:ident $(, $b:ident, $blen:ident)?) => {
        /// Evaluate f64 rows using the scalar definition. Length errors leave output untouched;
        /// scalar failures write NaN, continue, and report the first row in detail.index.
        ///
        /// # Safety
        /// Each nonnull input is aligned and readable for its stated length. Output is aligned,
        /// writable for `out_len` doubles, and disjoint from every input and detail. Empty buffers
        /// may be null; null nonempty buffers are rejected. detail is null or aligned, writable,
        /// disjoint storage for one struct.
        #[must_use]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            $a: *const f64, $alen: u64, $($b: *const f64, $blen: u64,)?
            out: *mut f64, out_len: u64, detail: *mut RmOrbitErrorDetail,
        ) -> i32 {
            let names = [stringify!($a), $(stringify!($b),)? "out"];
            let positions: [(&str, i32); 1 $(+ { let _ = stringify!($b); 1 })?] =
                [(stringify!($a), 0), $((stringify!($b), 2),)?];
            batch_c::run(detail, &positions, || {
                let out_position = i32::try_from(names.len() - 1).unwrap_or(0) * 2;
                batch_c::pointer($a, $alen, 0, stringify!($a))?;
                $(batch_c::pointer($b, $blen, 2, stringify!($b))?;)?
                batch_c::pointer(out, out_len, out_position, "out")?;
                let na = batch_c::count($alen, 1, stringify!($alen))?;
                $(let nb = batch_c::count($blen, 3, stringify!($blen))?;)?
                let no = batch_c::count(out_len, out_position + 1, "out_len")?;
                // SAFETY: pointers were checked; the caller guarantees readable buffers.
                let a = unsafe { batch_c::input($a, na) };
                $(// SAFETY: pointers were checked; the caller guarantees readable buffers.
                let b = unsafe { batch_c::input($b, nb) };)?
                // SAFETY: the caller guarantees exclusive output disjoint from all inputs.
                let dest = unsafe { batch_c::output(out, no) };
                Ok($core(a, $( { let _ = stringify!($b); b },)? dest))
            })
        }
    };
}

#[rustfmt::skip]
batch_export!(rm_orbit_eccentric_from_mean_batch, ricemath_orbit::batch::eccentric_from_mean_batch, mean_anomaly, mean_anomaly_len, e, e_len);
#[rustfmt::skip]
batch_export!(rm_orbit_true_from_mean_batch, ricemath_orbit::batch::true_from_mean_batch, mean_anomaly, mean_anomaly_len, e, e_len);
#[rustfmt::skip]
batch_export!(rm_orbit_stumpff_c2_batch, ricemath_orbit::batch::stumpff_c2_batch, psi, psi_len);
#[rustfmt::skip]
batch_export!(rm_orbit_cr3bp_angular_rate_batch, ricemath_orbit::batch::cr3bp_angular_rate_batch, mu_total, mu_total_len, a, a_len);
