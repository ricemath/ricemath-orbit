//! Measured `_u` and `_f32_u` exports: each real input is an `rm_measured` (value and standard
//! deviation), structs of reals are structs of measured fields, and each result is a measured
//! output (value, standard deviation, note) or a struct of them. Inputs are independent. The call
//! uses the propagation core of `propagate_c`; results are written once, after the whole call
//! succeeded, so every error leaves the result memory unchanged.
//!
//! Note positions count the real inputs in plain order, struct fields included; an exact integer
//! (`revs`) takes no part in the count of the note but takes its place in the status position.
use super::propagate_c::{Ptrs, run};
use super::propagate_c::{
    bielliptic4, classical_n, delaunay7, equinoctial_n, hohmann_n, one, rates6, state7,
};
use super::{Fault, RmOrbitErrorDetail, finish, nonnull};
use ricemath_orbit::Float;
use ricemath_orbit::{
    anomaly as an, classical as cl, equinoctial as eq, j2, kepler as ke, maneuver as ma,
    propagate as pr, stumpff as st,
};

/// A measured real input: `rm_measured` or `rm_measured_f32`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Mz<T> {
    /// The nominal value.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
}

/// A measured output: `rm_measured_out` or `rm_measured_out_f32`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Mo<T> {
    /// The nominal value.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
    /// The note: 0, or kind + 256 * (input position + 1).
    pub note: i32,
}

fn push<T: Copy>(v: &mut [T], s: &mut [T], k: &mut usize, x: Mz<T>) {
    if let (Some(a), Some(b)) = (v.get_mut(*k), s.get_mut(*k)) {
        *a = x.value;
        *b = x.std_dev;
    }
    *k += 1;
}

/// # Safety
/// `p` points to `L` readable measured fields.
unsafe fn push_all<T: Copy, const L: usize>(
    v: &mut [T],
    s: &mut [T],
    k: &mut usize,
    p: *const [Mz<T>; L],
) {
    // SAFETY: the caller guarantees `L` readable fields; null was checked.
    for x in unsafe { *p } {
        push(v, s, k, x);
    }
}

/// Write the finished results once.
///
/// # Safety
/// `out` is valid for `M` writable measured outputs.
unsafe fn store<T: Copy, const M: usize>(
    out: *mut [Mo<T>; M],
    ov: &[T; M],
    os: &[T; M],
    on: &[i32; M],
) {
    // SAFETY: the caller guarantees `M` writable outputs; null was checked.
    let slots = unsafe { &mut *out };
    for (((slot, a), b), c) in slots.iter_mut().zip(ov).zip(os).zip(on) {
        *slot = Mo {
            value: *a,
            std_dev: *b,
            note: *c,
        };
    }
}

/// Run the propagation without a correlation matrix and store the outputs when it succeeded.
///
/// # Safety
/// `out` is valid for `M` writable measured outputs or null; `detail` is null or writable.
pub(crate) unsafe fn measured<T: Float, const N: usize, const M: usize>(
    v: [T; N],
    sd: [T; N],
    out: *mut [Mo<T>; M],
    revs_shift: i32,
    detail: *mut RmOrbitErrorDetail,
    plain: &[&str],
    names: &[&str; N],
    call: impl FnOnce([T; N], [T; N], Option<&[[T; N]; N]>) -> super::propagate_c::Rows<T, N, M>,
) -> i32 {
    let mut ov = [T::ZERO; M];
    let mut os = [T::ZERO; M];
    let mut on = [0_i32; M];
    let p = Ptrs {
        value: v.as_ptr(),
        std_dev: sd.as_ptr(),
        corr: core::ptr::null(),
        out_value: ov.as_mut_ptr(),
        out_std_dev: os.as_mut_ptr(),
        out_note: on.as_mut_ptr(),
        out_grad: core::ptr::null_mut(),
        detail,
        shift: revs_shift,
    };
    // SAFETY: every pointer refers to a local array of the length `run` expects.
    let status = unsafe { run::<T, N, M>(&p, plain, names, call) };
    if status == 0 {
        // SAFETY: the caller guarantees `out`; the null check ran before the call.
        unsafe { store(out, &ov, &os, &on) };
    }
    status
}

macro_rules! ity {
    (m, $t:ty) => { Mz<$t> };
    (revs, $t:ty) => { u32 };
    (classical, $t:ty) => { *const [Mz<$t>; 6] };
    (equinoctial, $t:ty) => { *const [Mz<$t>; 6] };
    (delaunay, $t:ty) => { *const [Mz<$t>; 6] };
}
macro_rules! feed {
    (m, $x:ident, $v:ident, $s:ident, $k:ident, $t:ty) => {
        push(&mut $v, &mut $s, &mut $k, $x)
    };
    (revs, $x:ident, $v:ident, $s:ident, $k:ident, $t:ty) => {
        let _ = $x;
    };
    ($other:ident, $x:ident, $v:ident, $s:ident, $k:ident, $t:ty) => {
        // SAFETY: the pointer is not null (checked) and valid for six measured fields.
        unsafe { push_all::<$t, 6>(&mut $v, &mut $s, &mut $k, $x) }
    };
}
macro_rules! check {
    (m, $x:ident, $pos:expr) => {
        Ok::<(), Fault>(())
    };
    (revs, $x:ident, $pos:expr) => {
        Ok::<(), Fault>(())
    };
    ($other:ident, $x:ident, $pos:expr) => {
        nonnull($x, $pos, stringify!($x))
    };
}

macro_rules! mexp {
    ($doc:literal, $name:ident, $t:ty, $n:literal, $m:literal, $names:expr, $plain:expr, $call:expr,
     ($($pn:ident : $pk:ident),*), $ok:ident, $shift:literal) => {
        #[doc = $doc]
        ///
        /// Inputs are measured, in the order of the plain call. The result is written once, after
        /// the whole call succeeded; on an error the result memory is unchanged.
        ///
        /// # Safety
        /// Struct pointers are readable for their fields; `out` is writable for the measured
        /// outputs; `detail` is null or writable for one struct. Nothing overlaps.
        #[must_use]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            $($pn: ity!($pk, $t),)*
            out: *mut [Mo<$t>; $m],
            detail: *mut RmOrbitErrorDetail,
        ) -> i32 {
            let mut pos = -1_i32;
            let checked = (|| -> Result<(), Fault> {
                $( pos += 1; check!($pk, $pn, pos)?; )*
                nonnull(out, pos + 1, "out")
            })();
            if let Err(f) = checked {
                return finish(Err(f), detail);
            }
            let mut v = [<$t as Float>::ZERO; $n];
            let mut s = [<$t as Float>::ZERO; $n];
            let mut k = 0_usize;
            $( feed!($pk, $pn, v, s, k, $t); )*
            let names: [&str; $n] = $names;
            // SAFETY: the contract of this export is the contract of `measured`.
            unsafe { measured::<$t, $n, $m>(v, s, out, $shift, detail, &$plain, &names, $call) }
        }
    };
}
macro_rules! mboth {
    ($doc:literal, $f64:ident, $f32:ident, $n:literal, $m:literal, $names:expr, $plain:expr, $call:expr,
     ($($pn:ident : $pk:ident),*), $ok:ident) => {
        mexp!($doc, $f64, f64, $n, $m, $names, $plain, $call, ($($pn: $pk),*), $ok, 0);
        mexp!($doc, $f32, f32, $n, $m, $names, $plain, $call, ($($pn: $pk),*), $ok, 0);
    };
}

#[rustfmt::skip]
/// The measured exports of the in-scope functions.
pub mod exports {
    use super::{Fault, Float, Mo, Mz, RmOrbitErrorDetail, an, cl, classical_n, delaunay7, eq, equinoctial_n, finish, hohmann_n, j2, ke, ma, measured, nonnull, one, pr, push, push_all, rates6, st, state7, bielliptic4};
    mboth!("Measured `true_from_eccentric`.", rm_orbit_true_from_eccentric_u, rm_orbit_true_from_eccentric_f32_u, 2, 1, ["eccentric_anomaly", "e"], ["eccentric_anomaly", "e"], |v, s, c| one(an::true_from_eccentric_propagate(v, s, c)), (eccentric_anomaly: m, e: m), scalar);
    mboth!("Measured `eccentric_from_true`.", rm_orbit_eccentric_from_true_u, rm_orbit_eccentric_from_true_f32_u, 2, 1, ["true_anomaly", "e"], ["true_anomaly", "e"], |v, s, c| one(an::eccentric_from_true_propagate(v, s, c)), (true_anomaly: m, e: m), scalar);
    mboth!("Measured `mean_from_eccentric`.", rm_orbit_mean_from_eccentric_u, rm_orbit_mean_from_eccentric_f32_u, 2, 1, ["eccentric_anomaly", "e"], ["eccentric_anomaly", "e"], |v, s, c| one(an::mean_from_eccentric_propagate(v, s, c)), (eccentric_anomaly: m, e: m), scalar);
    mboth!("Measured `true_from_hyperbolic`.", rm_orbit_true_from_hyperbolic_u, rm_orbit_true_from_hyperbolic_f32_u, 2, 1, ["hyperbolic_anomaly", "e"], ["hyperbolic_anomaly", "e"], |v, s, c| one(an::true_from_hyperbolic_propagate(v, s, c)), (hyperbolic_anomaly: m, e: m), scalar);
    mboth!("Measured `hyperbolic_from_true`.", rm_orbit_hyperbolic_from_true_u, rm_orbit_hyperbolic_from_true_f32_u, 2, 1, ["true_anomaly", "e"], ["true_anomaly", "e"], |v, s, c| one(an::hyperbolic_from_true_propagate(v, s, c)), (true_anomaly: m, e: m), scalar);
    mboth!("Measured `mean_from_hyperbolic`.", rm_orbit_mean_from_hyperbolic_u, rm_orbit_mean_from_hyperbolic_f32_u, 2, 1, ["hyperbolic_anomaly", "e"], ["hyperbolic_anomaly", "e"], |v, s, c| one(an::mean_from_hyperbolic_propagate(v, s, c)), (hyperbolic_anomaly: m, e: m), scalar);
    mboth!("Measured `eccentric_from_mean`.", rm_orbit_eccentric_from_mean_u, rm_orbit_eccentric_from_mean_f32_u, 2, 1, ["mean_anomaly", "e"], ["mean_anomaly", "e"], |v, s, c| one(ke::eccentric_from_mean_propagate(v, s, c)), (mean_anomaly: m, e: m), scalar);
    mboth!("Measured `hyperbolic_from_mean`.", rm_orbit_hyperbolic_from_mean_u, rm_orbit_hyperbolic_from_mean_f32_u, 2, 1, ["mean_anomaly", "e"], ["mean_anomaly", "e"], |v, s, c| one(ke::hyperbolic_from_mean_propagate(v, s, c)), (mean_anomaly: m, e: m), scalar);
    mboth!("Measured `true_from_parabolic_mean`.", rm_orbit_true_from_parabolic_mean_u, rm_orbit_true_from_parabolic_mean_f32_u, 1, 1, ["mean_anomaly"], ["mean_anomaly"], |v, s, c| one(ke::true_from_parabolic_mean_propagate(v, s, c)), (mean_anomaly: m), scalar);
    mboth!("Measured `parabolic_mean_from_true`.", rm_orbit_parabolic_mean_from_true_u, rm_orbit_parabolic_mean_from_true_f32_u, 1, 1, ["true_anomaly"], ["true_anomaly"], |v, s, c| one(ke::parabolic_mean_from_true_propagate(v, s, c)), (true_anomaly: m), scalar);
    mboth!("Measured `true_from_mean`.", rm_orbit_true_from_mean_u, rm_orbit_true_from_mean_f32_u, 2, 1, ["mean_anomaly", "e"], ["mean_anomaly", "e"], |v, s, c| one(ke::true_from_mean_propagate(v, s, c)), (mean_anomaly: m, e: m), scalar);
    mboth!("Measured `time_of_flight`.", rm_orbit_time_of_flight_u, rm_orbit_time_of_flight_f32_u, 5, 1, ["p", "e", "nu1", "nu2", "mu"], ["p", "e", "nu1", "nu2", "mu"], |v, s, c| one(ke::time_of_flight_propagate(v, s, c)), (p: m, e: m, nu1: m, nu2: m, mu: m), scalar);
    mboth!("Measured `true_at_time`.", rm_orbit_true_at_time_u, rm_orbit_true_at_time_f32_u, 5, 1, ["p", "e", "nu0", "dt", "mu"], ["p", "e", "nu0", "dt", "mu"], |v, s, c| one(ke::true_at_time_propagate(v, s, c)), (p: m, e: m, nu0: m, dt: m, mu: m), scalar);
    mboth!("Measured `stumpff_c2`.", rm_orbit_stumpff_c2_u, rm_orbit_stumpff_c2_f32_u, 1, 1, ["psi"], ["psi"], |v, s, c| one(st::stumpff_c2_propagate(v, s, c)), (psi: m), scalar);
    mboth!("Measured `stumpff_c3`.", rm_orbit_stumpff_c3_u, rm_orbit_stumpff_c3_f32_u, 1, 1, ["psi"], ["psi"], |v, s, c| one(st::stumpff_c3_propagate(v, s, c)), (psi: m), scalar);
    mboth!("Measured `flight_path_angle`.", rm_orbit_flight_path_angle_u, rm_orbit_flight_path_angle_f32_u, 2, 1, ["e", "nu"], ["e", "nu"], |v, s, c| one(cl::flight_path_angle_propagate(v, s, c)), (e: m, nu: m), scalar);
    mboth!("Measured `radius_at_true`.", rm_orbit_radius_at_true_u, rm_orbit_radius_at_true_f32_u, 3, 1, ["p", "e", "nu"], ["p", "e", "nu"], |v, s, c| one(cl::radius_at_true_propagate(v, s, c)), (p: m, e: m, nu: m), scalar);
    mboth!("Measured `speed_at_true`.", rm_orbit_speed_at_true_u, rm_orbit_speed_at_true_f32_u, 4, 1, ["p", "e", "nu", "mu"], ["p", "e", "nu", "mu"], |v, s, c| one(cl::speed_at_true_propagate(v, s, c)), (p: m, e: m, nu: m, mu: m), scalar);
    mboth!("Measured `true_at_radius`.", rm_orbit_true_at_radius_u, rm_orbit_true_at_radius_f32_u, 3, 1, ["p", "e", "r"], ["p", "e", "r"], |v, s, c| one(cl::true_at_radius_propagate(v, s, c)), (p: m, e: m, r: m), scalar);
    mboth!("Measured `classical_to_state`.", rm_orbit_classical_to_state_u, rm_orbit_classical_to_state_f32_u, 7, 6, ["p", "e", "i", "raan", "argp", "nu", "mu"], ["p", "e", "i", "raan", "argp", "nu", "mu"], |v, s, c| state7(cl::classical_to_state_propagate(v, s, c)), (elements: classical, mu: m), state);
    mboth!("Measured `equinoctial_to_state`.", rm_orbit_equinoctial_to_state_u, rm_orbit_equinoctial_to_state_f32_u, 7, 6, ["p", "f", "g", "h", "k", "l", "mu"], ["p", "f", "g", "h", "k", "l", "mu"], |v, s, c| state7(eq::equinoctial_to_state_propagate(v, s, c)), (elements: equinoctial, mu: m), state);
    mboth!("Measured `classical_to_delaunay`.", rm_orbit_classical_to_delaunay_u, rm_orbit_classical_to_delaunay_f32_u, 7, 6, ["p", "e", "i", "raan", "argp", "nu", "mu"], ["p", "e", "i", "raan", "argp", "nu", "mu"], |v, s, c| delaunay7(cl::classical_to_delaunay_propagate(v, s, c)), (elements: classical, mu: m), delaunay);
    mboth!("Measured `delaunay_to_classical`.", rm_orbit_delaunay_to_classical_u, rm_orbit_delaunay_to_classical_f32_u, 7, 6, ["big_l", "big_g", "big_h", "l", "g", "h", "mu"], ["big_l", "big_g", "big_h", "l", "g", "h", "mu"], |v, s, c| classical_n(cl::delaunay_to_classical_propagate(v, s, c)), (d: delaunay, mu: m), classical);
    mboth!("Measured `classical_to_equinoctial`.", rm_orbit_classical_to_equinoctial_u, rm_orbit_classical_to_equinoctial_f32_u, 6, 6, ["p", "e", "i", "raan", "argp", "nu"], ["p", "e", "i", "raan", "argp", "nu"], |v, s, c| equinoctial_n(eq::classical_to_equinoctial_propagate(v, s, c)), (elements: classical), equinoctial);
    mboth!("Measured `equinoctial_to_classical`.", rm_orbit_equinoctial_to_classical_u, rm_orbit_equinoctial_to_classical_f32_u, 6, 6, ["p", "f", "g", "h", "k", "l"], ["p", "f", "g", "h", "k", "l"], |v, s, c| classical_n(eq::equinoctial_to_classical_propagate(v, s, c)), (elements: equinoctial), classical);
    mboth!("Measured `mean_longitude_from_true`.", rm_orbit_mean_longitude_from_true_u, rm_orbit_mean_longitude_from_true_f32_u, 3, 1, ["f", "g", "true_longitude"], ["f", "g", "true_longitude"], |v, s, c| one(eq::mean_longitude_from_true_propagate(v, s, c)), (f: m, g: m, true_longitude: m), scalar);
    mboth!("Measured `eccentric_longitude_from_mean`.", rm_orbit_eccentric_longitude_from_mean_u, rm_orbit_eccentric_longitude_from_mean_f32_u, 3, 1, ["f", "g", "mean_longitude"], ["f", "g", "mean_longitude"], |v, s, c| one(eq::eccentric_longitude_from_mean_propagate(v, s, c)), (f: m, g: m, mean_longitude: m), scalar);
    mboth!("Measured `true_longitude_from_mean`.", rm_orbit_true_longitude_from_mean_u, rm_orbit_true_longitude_from_mean_f32_u, 3, 1, ["f", "g", "mean_longitude"], ["f", "g", "mean_longitude"], |v, s, c| one(eq::true_longitude_from_mean_propagate(v, s, c)), (f: m, g: m, mean_longitude: m), scalar);
    mboth!("Measured `j2_rates`.", rm_orbit_j2_rates_u, rm_orbit_j2_rates_f32_u, 6, 3, ["a", "e", "i", "mu", "j2", "r_eq"], ["a", "e", "i", "mu", "j2", "r_eq"], |v, s, c| rates6(j2::j2_rates_propagate(v, s, c)), (a: m, e: m, i: m, mu: m, j2: m, r_eq: m), j2rates);
    mboth!("Measured `nodal_period`.", rm_orbit_nodal_period_u, rm_orbit_nodal_period_f32_u, 6, 1, ["a", "e", "i", "mu", "j2", "r_eq"], ["a", "e", "i", "mu", "j2", "r_eq"], |v, s, c| one(j2::nodal_period_propagate(v, s, c)), (a: m, e: m, i: m, mu: m, j2: m, r_eq: m), scalar);
    mboth!("Measured `apsidal_period`.", rm_orbit_apsidal_period_u, rm_orbit_apsidal_period_f32_u, 6, 1, ["a", "e", "i", "mu", "j2", "r_eq"], ["a", "e", "i", "mu", "j2", "r_eq"], |v, s, c| one(j2::apsidal_period_propagate(v, s, c)), (a: m, e: m, i: m, mu: m, j2: m, r_eq: m), scalar);
    mboth!("Measured `sun_synchronous_inclination`.", rm_orbit_sun_synchronous_inclination_u, rm_orbit_sun_synchronous_inclination_f32_u, 6, 1, ["a", "e", "raan_dot", "mu", "j2", "r_eq"], ["a", "e", "raan_dot", "mu", "j2", "r_eq"], |v, s, c| one(j2::sun_synchronous_inclination_propagate(v, s, c)), (a: m, e: m, raan_dot: m, mu: m, j2: m, r_eq: m), scalar);
    mboth!("Measured `sun_synchronous_semi_major_axis`.", rm_orbit_sun_synchronous_semi_major_axis_u, rm_orbit_sun_synchronous_semi_major_axis_f32_u, 6, 1, ["e", "i", "raan_dot", "mu", "j2", "r_eq"], ["e", "i", "raan_dot", "mu", "j2", "r_eq"], |v, s, c| one(j2::sun_synchronous_semi_major_axis_propagate(v, s, c)), (e: m, i: m, raan_dot: m, mu: m, j2: m, r_eq: m), scalar);
    mboth!("Measured `hohmann`.", rm_orbit_hohmann_u, rm_orbit_hohmann_f32_u, 3, 3, ["r1", "r2", "mu"], ["r1", "r2", "mu"], |v, s, c| hohmann_n(ma::hohmann_propagate(v, s, c)), (r1: m, r2: m, mu: m), hohmann);
    mboth!("Measured `bielliptic`.", rm_orbit_bielliptic_u, rm_orbit_bielliptic_f32_u, 4, 4, ["r1", "rb", "r2", "mu"], ["r1", "rb", "r2", "mu"], |v, s, c| bielliptic4(ma::bielliptic_propagate(v, s, c)), (r1: m, rb: m, r2: m, mu: m), bielliptic);
    mboth!("Measured `plane_change`.", rm_orbit_plane_change_u, rm_orbit_plane_change_f32_u, 2, 1, ["v", "angle"], ["v", "angle"], |v, s, c| one(ma::plane_change_propagate(v, s, c)), (v: m, angle: m), scalar);
    mboth!("Measured `combined_plane_change`.", rm_orbit_combined_plane_change_u, rm_orbit_combined_plane_change_f32_u, 3, 1, ["v1", "v2", "angle"], ["v1", "v2", "angle"], |v, s, c| one(ma::combined_plane_change_propagate(v, s, c)), (v1: m, v2: m, angle: m), scalar);
    mboth!("Measured `departure_delta_v`.", rm_orbit_departure_delta_v_u, rm_orbit_departure_delta_v_f32_u, 3, 1, ["r", "v_inf", "mu"], ["r", "v_inf", "mu"], |v, s, c| one(ma::departure_delta_v_propagate(v, s, c)), (r: m, v_inf: m, mu: m), scalar);
    mboth!("Measured `rendezvous_phase_angle`.", rm_orbit_rendezvous_phase_angle_u, rm_orbit_rendezvous_phase_angle_f32_u, 3, 1, ["r1", "r2", "mu"], ["r1", "r2", "mu"], |v, s, c| one(ma::rendezvous_phase_angle_propagate(v, s, c)), (r1: m, r2: m, mu: m), scalar);
    mboth!("Measured `universal_anomaly`.", rm_orbit_universal_anomaly_u, rm_orbit_universal_anomaly_f32_u, 5, 1, ["r0", "rv0", "alpha", "dt", "mu"], ["r0", "rv0", "alpha", "dt", "mu"], |v, s, c| one(pr::universal_anomaly_propagate(v, s, c)), (r0: m, rv0: m, alpha: m, dt: m, mu: m), scalar);
    mboth!("Measured `propagate_j2_secular`.", rm_orbit_propagate_j2_secular_u, rm_orbit_propagate_j2_secular_f32_u, 10, 6, ["p", "e", "i", "raan", "argp", "nu", "dt", "mu", "j2", "r_eq"], ["p", "e", "i", "raan", "argp", "nu", "dt", "mu", "j2", "r_eq"], |v, s, c| classical_n(pr::propagate_j2_secular_propagate(v, s, c)), (elements: classical, dt: m, mu: m, j2: m, r_eq: m), classical);
    mboth!("Measured `phasing`; `revs` is exact.", rm_orbit_phasing_u, rm_orbit_phasing_f32_u, 3, 3, ["r", "phase", "mu"], ["r", "phase", "revs", "mu"], |v, s, c| hohmann_n(ma::phasing_propagate(v, revs, s, c)), (r: m, phase: m, revs: revs, mu: m), hohmann);
}
