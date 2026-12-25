//! Linked-input `_propagate` exports: flat value and standard deviation arrays, an optional
//! row-major correlation matrix, and results written once, after the whole call succeeded.
//!
//! Argument order: `value`, `std_dev`, `corr` (or NULL), then (only `phasing`) the exact integer
//! `revs`, then `out_value`, `out_std_dev`, `out_note`, `out_grad` (or NULL) and `detail` last.
//! `out_grad` holds one row of N partial derivatives for each output, row-major.
use super::{Fault, RM_ORBIT_INVALID_INPUT, RM_ORBIT_NO_VALUE, RM_ORBIT_UNKNOWN_ERROR};
use super::{RmOrbitErrorDetail, fault_of, finish, nonnull};
use ricemath_orbit::Float;
use ricemath_orbit::uncertain::{Propagated, Unavailable, UncertainError};

type Field<T, const N: usize> = Result<Propagated<T, N>, Unavailable>;
pub(crate) type Rows<T, const N: usize, const M: usize> = Result<[Field<T, N>; M], UncertainError>;

/// All pointers of one call; `shift` is 1 when an exact integer argument precedes the outputs.
pub(crate) struct Ptrs<T> {
    pub value: *const T,
    pub std_dev: *const T,
    pub corr: *const T,
    pub out_value: *mut T,
    pub out_std_dev: *mut T,
    pub out_note: *mut i32,
    pub out_grad: *mut T,
    pub detail: *mut RmOrbitErrorDetail,
    pub shift: i32,
}

fn arg_fault(code: i32, position: i32, field: &'static str, reason: &'static str) -> Fault {
    Fault {
        code: code + 256 * (position + 1),
        field,
        reason,
    }
}

fn fault_of_u(e: &UncertainError, plain: &[&str]) -> Fault {
    match e {
        UncertainError::BadStdDev { .. } => arg_fault(
            RM_ORBIT_INVALID_INPUT,
            1,
            "std_dev",
            "std_dev is negative, infinite or NaN",
        ),
        UncertainError::BadCorrelation { reason } => {
            arg_fault(RM_ORBIT_INVALID_INPUT, 2, "corr", reason)
        }
        UncertainError::Unavailable(u) => Fault {
            code: RM_ORBIT_NO_VALUE,
            field: "",
            reason: u.reason,
        },
        UncertainError::Plain(p) => fault_of(p, plain),
        _ => Fault {
            code: RM_ORBIT_UNKNOWN_ERROR,
            field: "",
            reason: "",
        },
    }
}

fn guarded<R>(call: impl FnOnce() -> R) -> Result<R, Fault> {
    #[cfg(feature = "std")]
    {
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(call)).map_err(|_| Fault {
            code: super::RM_ORBIT_PANIC,
            field: "",
            reason: "the library had an internal error",
        })
    }
    #[cfg(not(feature = "std"))]
    {
        Ok(call())
    }
}

fn note_of<T: Float, const N: usize>(q: &Propagated<T, N>, names: &[&str; N]) -> i32 {
    match q.output.warning {
        None => 0,
        Some(w) => names
            .iter()
            .position(|n| *n == w.input)
            .and_then(|k| i32::try_from(k).ok())
            .map_or(1, |k| 1 + 256 * (k + 1)),
    }
}

fn load<T: Float>(dst: &mut [T], src: &[T]) {
    for (d, s) in dst.iter_mut().zip(src) {
        *d = *s;
    }
}

/// Run one propagation and write the results once.
///
/// # Safety
/// Every non-null pointer is valid and aligned for N (inputs), N*N (`corr`), M (outputs) or
/// M*N (`out_grad`) elements; `detail` is null or valid for one struct; nothing overlaps.
pub(crate) unsafe fn run<T: Float, const N: usize, const M: usize>(
    p: &Ptrs<T>,
    plain: &[&str],
    names: &[&str; N],
    call: impl FnOnce([T; N], [T; N], Option<&[[T; N]; N]>) -> Rows<T, N, M>,
) -> i32 {
    let s = p.shift;
    let result = (|| -> Result<(), Fault> {
        nonnull(p.value, 0, "value")?;
        nonnull(p.std_dev, 1, "std_dev")?;
        nonnull(p.out_value, 3 + s, "out_value")?;
        nonnull(p.out_std_dev, 4 + s, "out_std_dev")?;
        nonnull(p.out_note, 5 + s, "out_note")?;
        let mut v = [T::ZERO; N];
        let mut sd = [T::ZERO; N];
        let mut m = [[T::ZERO; N]; N];
        // SAFETY: the caller guarantees N readable elements; null was checked.
        load(&mut v, unsafe { core::slice::from_raw_parts(p.value, N) });
        // SAFETY: the caller guarantees N readable elements; null was checked.
        load(&mut sd, unsafe {
            core::slice::from_raw_parts(p.std_dev, N)
        });
        let has_corr = !p.corr.is_null();
        if has_corr {
            // SAFETY: the caller guarantees N*N readable elements when `corr` is not null.
            let flat = unsafe { core::slice::from_raw_parts(p.corr, N * N) };
            for (row, chunk) in m.iter_mut().zip(flat.chunks(N)) {
                load(row, chunk);
            }
        }
        let rows =
            guarded(|| call(v, sd, has_corr.then_some(&m)))?.map_err(|e| fault_of_u(&e, plain))?;
        if rows.iter().all(Result::is_err) {
            let reason = rows
                .iter()
                .find_map(|r| r.as_ref().err())
                .map_or("", |u| u.reason);
            return Err(Fault {
                code: RM_ORBIT_NO_VALUE,
                field: "",
                reason,
            });
        }
        // Everything is known: write the results.
        // SAFETY: the caller guarantees M writable elements; null was checked.
        let ov = unsafe { core::slice::from_raw_parts_mut(p.out_value, M) };
        // SAFETY: the caller guarantees M writable elements; null was checked.
        let os = unsafe { core::slice::from_raw_parts_mut(p.out_std_dev, M) };
        // SAFETY: the caller guarantees M writable elements; null was checked.
        let on = unsafe { core::slice::from_raw_parts_mut(p.out_note, M) };
        let mut grad = [[T::NAN; N]; M];
        for (k, f) in rows.iter().enumerate() {
            let (val, dev, g, note) = match f {
                Ok(q) => (
                    q.output.value,
                    q.output.std_dev,
                    q.gradient,
                    note_of(q, names),
                ),
                Err(_) => (T::NAN, T::NAN, [T::NAN; N], 2),
            };
            if let (Some(a), Some(b), Some(c), Some(d)) =
                (ov.get_mut(k), os.get_mut(k), on.get_mut(k), grad.get_mut(k))
            {
                *a = val;
                *b = dev;
                *c = note;
                *d = g;
            }
        }
        if !p.out_grad.is_null() {
            // SAFETY: the caller guarantees M*N writable elements; null was checked.
            let og = unsafe { core::slice::from_raw_parts_mut(p.out_grad, M * N) };
            for (dst, src) in og.iter_mut().zip(grad.iter().flatten()) {
                *dst = *src;
            }
        }
        Ok(())
    })();
    finish(result, p.detail)
}

pub(crate) fn one<T: Float, const N: usize>(
    r: Result<Propagated<T, N>, UncertainError>,
) -> Rows<T, N, 1> {
    r.map(|p| [Ok(p)])
}

pub(crate) fn state7<T: Float>(
    r: Result<ricemath_orbit::classical::StatePropagated<T, 7>, UncertainError>,
) -> Rows<T, 7, 6> {
    r.map(|p| {
        let [a, b, c] = p.r;
        let [d, e, f] = p.v;
        [a, b, c, d, e, f]
    })
}

pub(crate) fn bielliptic4<T: Float>(
    r: Result<ricemath_orbit::maneuver::BiEllipticPropagated<T, 4>, UncertainError>,
) -> Rows<T, 4, 4> {
    r.map(|p| [p.dv1, p.dv2, p.dv3, p.tof])
}

pub(crate) fn hohmann_n<T: Float, const N: usize>(
    r: Result<ricemath_orbit::maneuver::HohmannPropagated<T, N>, UncertainError>,
) -> Rows<T, N, 3> {
    r.map(|p| [p.dv1, p.dv2, p.tof])
}

pub(crate) fn delaunay7<T: Float>(
    r: Result<ricemath_orbit::classical::DelaunayPropagated<T, 7>, UncertainError>,
) -> Rows<T, 7, 6> {
    r.map(|p| [p.big_l, p.big_g, p.big_h, p.l, p.g, p.h])
}

pub(crate) fn classical_n<T: Float, const N: usize>(
    r: Result<ricemath_orbit::classical::ClassicalPropagated<T, N>, UncertainError>,
) -> Rows<T, N, 6> {
    r.map(|p| [p.p, p.e, p.i, p.raan, p.argp, p.nu])
}

pub(crate) fn equinoctial_n<T: Float, const N: usize>(
    r: Result<ricemath_orbit::equinoctial::EquinoctialPropagated<T, N>, UncertainError>,
) -> Rows<T, N, 6> {
    r.map(|p| [p.p, p.f, p.g, p.h, p.k, p.l])
}

pub(crate) fn rates6<T: Float>(
    r: Result<j2::J2RatesPropagated<T>, UncertainError>,
) -> Rows<T, 6, 3> {
    r.map(|p| [Ok(p.raan_dot), Ok(p.argp_dot), Ok(p.mean_anomaly_dot)])
}

macro_rules! export {
    ($doc:literal, $name:ident, $t:ty, $n:literal, $m:literal, $names:expr, $adapt:path, $f:path) => {
        #[doc = $doc]
        ///
        /// Flat inputs in the order of the plain call; `corr` is row-major N by N or NULL;
        /// `out_grad` is row-major, one row of N derivatives for each output, or NULL.
        ///
        /// # Safety
        /// `value` and `std_dev` are readable for N elements, `corr` for N*N or NULL; the outputs
        /// are writable for the output count (`out_grad`: times N) and do not overlap; `detail`
        /// is null or writable for one struct. Each call in progress uses its own detail.
        #[must_use]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            value: *const $t,
            std_dev: *const $t,
            corr: *const $t,
            out_value: *mut $t,
            out_std_dev: *mut $t,
            out_note: *mut i32,
            out_grad: *mut $t,
            detail: *mut RmOrbitErrorDetail,
        ) -> i32 {
            let p = Ptrs {
                value,
                std_dev,
                corr,
                out_value,
                out_std_dev,
                out_note,
                out_grad,
                detail,
                shift: 0,
            };
            let names: [&str; $n] = $names;
            // SAFETY: the contract of this export is the contract of `run`.
            unsafe { run::<$t, $n, $m>(&p, &names, &names, |v, s, c| $adapt($f(v, s, c))) }
        }
    };
}
macro_rules! both {
    ($doc:literal, $f64:ident, $f32:ident, $n:literal, $m:literal, $names:expr, $adapt:path, $f:path) => {
        export!($doc, $f64, f64, $n, $m, $names, $adapt, $f);
        export!($doc, $f32, f32, $n, $m, $names, $adapt, $f);
    };
}

use ricemath_orbit::{
    anomaly as an, classical as cl, equinoctial as eq, j2, kepler as ke, maneuver as ma,
    propagate as pr, stumpff as st,
};

#[rustfmt::skip]
/// The `_propagate` exports of the in-scope functions.
pub mod exports {
    use super::{Ptrs, RmOrbitErrorDetail, bielliptic4, classical_n, cl, an, delaunay7, eq, equinoctial_n, hohmann_n, j2, ke, ma, one, pr, rates6, run, st, state7};
    both!("Propagate `true_from_eccentric`.", rm_orbit_true_from_eccentric_propagate, rm_orbit_true_from_eccentric_propagate_f32, 2, 1, ["eccentric_anomaly", "e"], one, an::true_from_eccentric_propagate);
    both!("Propagate `eccentric_from_true`.", rm_orbit_eccentric_from_true_propagate, rm_orbit_eccentric_from_true_propagate_f32, 2, 1, ["true_anomaly", "e"], one, an::eccentric_from_true_propagate);
    both!("Propagate `mean_from_eccentric`.", rm_orbit_mean_from_eccentric_propagate, rm_orbit_mean_from_eccentric_propagate_f32, 2, 1, ["eccentric_anomaly", "e"], one, an::mean_from_eccentric_propagate);
    both!("Propagate `true_from_hyperbolic`.", rm_orbit_true_from_hyperbolic_propagate, rm_orbit_true_from_hyperbolic_propagate_f32, 2, 1, ["hyperbolic_anomaly", "e"], one, an::true_from_hyperbolic_propagate);
    both!("Propagate `hyperbolic_from_true`.", rm_orbit_hyperbolic_from_true_propagate, rm_orbit_hyperbolic_from_true_propagate_f32, 2, 1, ["true_anomaly", "e"], one, an::hyperbolic_from_true_propagate);
    both!("Propagate `mean_from_hyperbolic`.", rm_orbit_mean_from_hyperbolic_propagate, rm_orbit_mean_from_hyperbolic_propagate_f32, 2, 1, ["hyperbolic_anomaly", "e"], one, an::mean_from_hyperbolic_propagate);
    both!("Propagate `eccentric_from_mean`.", rm_orbit_eccentric_from_mean_propagate, rm_orbit_eccentric_from_mean_propagate_f32, 2, 1, ["mean_anomaly", "e"], one, ke::eccentric_from_mean_propagate);
    both!("Propagate `hyperbolic_from_mean`.", rm_orbit_hyperbolic_from_mean_propagate, rm_orbit_hyperbolic_from_mean_propagate_f32, 2, 1, ["mean_anomaly", "e"], one, ke::hyperbolic_from_mean_propagate);
    both!("Propagate `true_from_parabolic_mean`.", rm_orbit_true_from_parabolic_mean_propagate, rm_orbit_true_from_parabolic_mean_propagate_f32, 1, 1, ["mean_anomaly"], one, ke::true_from_parabolic_mean_propagate);
    both!("Propagate `parabolic_mean_from_true`.", rm_orbit_parabolic_mean_from_true_propagate, rm_orbit_parabolic_mean_from_true_propagate_f32, 1, 1, ["true_anomaly"], one, ke::parabolic_mean_from_true_propagate);
    both!("Propagate `true_from_mean`.", rm_orbit_true_from_mean_propagate, rm_orbit_true_from_mean_propagate_f32, 2, 1, ["mean_anomaly", "e"], one, ke::true_from_mean_propagate);
    both!("Propagate `time_of_flight`.", rm_orbit_time_of_flight_propagate, rm_orbit_time_of_flight_propagate_f32, 5, 1, ["p", "e", "nu1", "nu2", "mu"], one, ke::time_of_flight_propagate);
    both!("Propagate `true_at_time`.", rm_orbit_true_at_time_propagate, rm_orbit_true_at_time_propagate_f32, 5, 1, ["p", "e", "nu0", "dt", "mu"], one, ke::true_at_time_propagate);
    both!("Propagate `stumpff_c2`.", rm_orbit_stumpff_c2_propagate, rm_orbit_stumpff_c2_propagate_f32, 1, 1, ["psi"], one, st::stumpff_c2_propagate);
    both!("Propagate `stumpff_c3`.", rm_orbit_stumpff_c3_propagate, rm_orbit_stumpff_c3_propagate_f32, 1, 1, ["psi"], one, st::stumpff_c3_propagate);
    both!("Propagate `flight_path_angle`.", rm_orbit_flight_path_angle_propagate, rm_orbit_flight_path_angle_propagate_f32, 2, 1, ["e", "nu"], one, cl::flight_path_angle_propagate);
    both!("Propagate `radius_at_true`.", rm_orbit_radius_at_true_propagate, rm_orbit_radius_at_true_propagate_f32, 3, 1, ["p", "e", "nu"], one, cl::radius_at_true_propagate);
    both!("Propagate `speed_at_true`.", rm_orbit_speed_at_true_propagate, rm_orbit_speed_at_true_propagate_f32, 4, 1, ["p", "e", "nu", "mu"], one, cl::speed_at_true_propagate);
    both!("Propagate `true_at_radius`.", rm_orbit_true_at_radius_propagate, rm_orbit_true_at_radius_propagate_f32, 3, 1, ["p", "e", "r"], one, cl::true_at_radius_propagate);
    both!("Propagate `classical_to_state`; outputs `r[3]`, `v[3]`.", rm_orbit_classical_to_state_propagate, rm_orbit_classical_to_state_propagate_f32, 7, 6, ["p", "e", "i", "raan", "argp", "nu", "mu"], state7, cl::classical_to_state_propagate);
    both!("Propagate `equinoctial_to_state`; outputs `r[3]`, `v[3]`.", rm_orbit_equinoctial_to_state_propagate, rm_orbit_equinoctial_to_state_propagate_f32, 7, 6, ["p", "f", "g", "h", "k", "l", "mu"], state7, eq::equinoctial_to_state_propagate);
    both!("Propagate `classical_to_delaunay`; outputs `big_l`, `big_g`, `big_h`, `l`, `g`, `h`.", rm_orbit_classical_to_delaunay_propagate, rm_orbit_classical_to_delaunay_propagate_f32, 7, 6, ["p", "e", "i", "raan", "argp", "nu", "mu"], delaunay7, cl::classical_to_delaunay_propagate);
    both!("Propagate `delaunay_to_classical`; outputs `p`, `e`, `i`, `raan`, `argp`, `nu`.", rm_orbit_delaunay_to_classical_propagate, rm_orbit_delaunay_to_classical_propagate_f32, 7, 6, ["big_l", "big_g", "big_h", "l", "g", "h", "mu"], classical_n, cl::delaunay_to_classical_propagate);
    both!("Propagate `classical_to_equinoctial`; outputs `p`, `f`, `g`, `h`, `k`, `l`.", rm_orbit_classical_to_equinoctial_propagate, rm_orbit_classical_to_equinoctial_propagate_f32, 6, 6, ["p", "e", "i", "raan", "argp", "nu"], equinoctial_n, eq::classical_to_equinoctial_propagate);
    both!("Propagate `equinoctial_to_classical`; outputs `p`, `e`, `i`, `raan`, `argp`, `nu`.", rm_orbit_equinoctial_to_classical_propagate, rm_orbit_equinoctial_to_classical_propagate_f32, 6, 6, ["p", "f", "g", "h", "k", "l"], classical_n, eq::equinoctial_to_classical_propagate);
    both!("Propagate `mean_longitude_from_true`.", rm_orbit_mean_longitude_from_true_propagate, rm_orbit_mean_longitude_from_true_propagate_f32, 3, 1, ["f", "g", "true_longitude"], one, eq::mean_longitude_from_true_propagate);
    both!("Propagate `eccentric_longitude_from_mean`.", rm_orbit_eccentric_longitude_from_mean_propagate, rm_orbit_eccentric_longitude_from_mean_propagate_f32, 3, 1, ["f", "g", "mean_longitude"], one, eq::eccentric_longitude_from_mean_propagate);
    both!("Propagate `true_longitude_from_mean`.", rm_orbit_true_longitude_from_mean_propagate, rm_orbit_true_longitude_from_mean_propagate_f32, 3, 1, ["f", "g", "mean_longitude"], one, eq::true_longitude_from_mean_propagate);
    both!("Propagate `j2_rates`; outputs `raan_dot`, `argp_dot`, `mean_anomaly_dot`.", rm_orbit_j2_rates_propagate, rm_orbit_j2_rates_propagate_f32, 6, 3, ["a", "e", "i", "mu", "j2", "r_eq"], rates6, j2::j2_rates_propagate);
    both!("Propagate `nodal_period`.", rm_orbit_nodal_period_propagate, rm_orbit_nodal_period_propagate_f32, 6, 1, ["a", "e", "i", "mu", "j2", "r_eq"], one, j2::nodal_period_propagate);
    both!("Propagate `apsidal_period`.", rm_orbit_apsidal_period_propagate, rm_orbit_apsidal_period_propagate_f32, 6, 1, ["a", "e", "i", "mu", "j2", "r_eq"], one, j2::apsidal_period_propagate);
    both!("Propagate `sun_synchronous_inclination`.", rm_orbit_sun_synchronous_inclination_propagate, rm_orbit_sun_synchronous_inclination_propagate_f32, 6, 1, ["a", "e", "raan_dot", "mu", "j2", "r_eq"], one, j2::sun_synchronous_inclination_propagate);
    both!("Propagate `sun_synchronous_semi_major_axis`.", rm_orbit_sun_synchronous_semi_major_axis_propagate, rm_orbit_sun_synchronous_semi_major_axis_propagate_f32, 6, 1, ["e", "i", "raan_dot", "mu", "j2", "r_eq"], one, j2::sun_synchronous_semi_major_axis_propagate);
    both!("Propagate `hohmann`; outputs `dv1`, `dv2`, `tof`.", rm_orbit_hohmann_propagate, rm_orbit_hohmann_propagate_f32, 3, 3, ["r1", "r2", "mu"], hohmann_n, ma::hohmann_propagate);
    both!("Propagate `bielliptic`; outputs `dv1`, `dv2`, `dv3`, `tof`.", rm_orbit_bielliptic_propagate, rm_orbit_bielliptic_propagate_f32, 4, 4, ["r1", "rb", "r2", "mu"], bielliptic4, ma::bielliptic_propagate);
    both!("Propagate `plane_change`.", rm_orbit_plane_change_propagate, rm_orbit_plane_change_propagate_f32, 2, 1, ["v", "angle"], one, ma::plane_change_propagate);
    both!("Propagate `combined_plane_change`.", rm_orbit_combined_plane_change_propagate, rm_orbit_combined_plane_change_propagate_f32, 3, 1, ["v1", "v2", "angle"], one, ma::combined_plane_change_propagate);
    both!("Propagate `departure_delta_v`.", rm_orbit_departure_delta_v_propagate, rm_orbit_departure_delta_v_propagate_f32, 3, 1, ["r", "v_inf", "mu"], one, ma::departure_delta_v_propagate);
    both!("Propagate `rendezvous_phase_angle`.", rm_orbit_rendezvous_phase_angle_propagate, rm_orbit_rendezvous_phase_angle_propagate_f32, 3, 1, ["r1", "r2", "mu"], one, ma::rendezvous_phase_angle_propagate);
    both!("Propagate `universal_anomaly`.", rm_orbit_universal_anomaly_propagate, rm_orbit_universal_anomaly_propagate_f32, 5, 1, ["r0", "rv0", "alpha", "dt", "mu"], one, pr::universal_anomaly_propagate);
    both!("Propagate `propagate_j2_secular`; outputs `p`, `e`, `i`, `raan`, `argp`, `nu`.", rm_orbit_propagate_j2_secular_propagate, rm_orbit_propagate_j2_secular_propagate_f32, 10, 6, ["p", "e", "i", "raan", "argp", "nu", "dt", "mu", "j2", "r_eq"], classical_n, pr::propagate_j2_secular_propagate);
}

macro_rules! phasing_export {
    ($name:ident, $t:ty) => {
        /// Propagate `phasing`; inputs `r, phase, mu` in `value`; `revs` is exact. Outputs `dv1`, `dv2`, `tof`.
        ///
        /// # Safety
        /// As the other `_propagate` exports; `value` and `std_dev` hold 3 elements.
        #[must_use]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            value: *const $t,
            std_dev: *const $t,
            corr: *const $t,
            revs: u32,
            out_value: *mut $t,
            out_std_dev: *mut $t,
            out_note: *mut i32,
            out_grad: *mut $t,
            detail: *mut RmOrbitErrorDetail,
        ) -> i32 {
            let p = Ptrs {
                value,
                std_dev,
                corr,
                out_value,
                out_std_dev,
                out_note,
                out_grad,
                detail,
                shift: 1,
            };
            // SAFETY: the contract of this export is the contract of `run`.
            unsafe {
                run::<$t, 3, 3>(
                    &p,
                    &["r", "phase", "revs", "mu"],
                    &["r", "phase", "mu"],
                    |v, s, c| hohmann_n(ma::phasing_propagate(v, revs, s, c)),
                )
            }
        }
    };
}
phasing_export!(rm_orbit_phasing_propagate, f64);
phasing_export!(rm_orbit_phasing_propagate_f32, f32);
