//! Measured calls: each real input is a value and a standard deviation, inputs are independent,
//! and each output is a value, a standard deviation, a note and the gradient over the real
//! inputs. The numeric calls of `lib.rs` are unchanged.
//!
//! Arguments: for `phasing` the exact count `revs` first; then the values of the real inputs in
//! plain order, then their standard deviations. Result: for each output `value`, `std_dev`,
//! `note` (0, 1 + 256 * (input + 1) for a near-limit warning, 2 when unavailable) and the
//! gradient. The reason of an unavailable output is kept for `rm_orbit_wasm_reason_ptr`.
use super::{FUNCTION_NAMES, Fault, MAX_VALUES, State, Wide, address, bad, detail, whole, with};
use core::ffi::c_char;
use ricemath_orbit::uncertain::{Propagated, Unavailable, UncertainError};
use ricemath_orbit::{
    anomaly as an, classical as cl, equinoctial as eq, j2, kepler as ke, maneuver as ma,
    propagate as pr, stumpff as st,
};
use ricemath_orbit_capi::{RmOrbitErrorDetail, fault_of};

type Rows<T, const N: usize, const M: usize> =
    Result<[Result<Propagated<T, N>, Unavailable>; M], UncertainError>;

const INVALID_INPUT: i32 = 1;
const NO_VALUE: i32 = 2;
const UNKNOWN_ERROR: i32 = 6;

fn fault_of_u(e: &UncertainError, plain: &[&str]) -> Fault {
    match e {
        UncertainError::BadStdDev { .. } => Fault::Named(
            INVALID_INPUT + 256 * 2,
            "std_dev",
            "std_dev is negative, infinite or NaN",
        ),
        UncertainError::BadCorrelation { reason } => {
            Fault::Named(INVALID_INPUT + 256 * 3, "corr", reason)
        }
        UncertainError::Unavailable(u) => Fault::Named(NO_VALUE, "", u.reason),
        UncertainError::Plain(p) => Fault::Core(fault_of(p, plain)),
        _ => Fault::Named(UNKNOWN_ERROR, "", ""),
    }
}

/// An error detail with a field name.
pub(crate) fn named_detail(code: i32, field: &str, reason: &str) -> RmOrbitErrorDetail {
    let mut d = detail(code, reason);
    for (dest, byte) in d.field.iter_mut().zip(field.bytes().take(31)) {
        *dest = c_char::from_ne_bytes([byte]);
    }
    d
}

fn one<T, const N: usize>(r: Result<Propagated<T, N>, UncertainError>) -> Rows<T, N, 1> {
    r.map(|p| [Ok(p)])
}
fn state7<T>(r: Result<cl::StatePropagated<T, 7>, UncertainError>) -> Rows<T, 7, 6> {
    r.map(|p| {
        let [a, b, c] = p.r;
        let [d, e, f] = p.v;
        [a, b, c, d, e, f]
    })
}
fn bielliptic4<T, const N: usize>(
    r: Result<ma::BiEllipticPropagated<T, N>, UncertainError>,
) -> Rows<T, N, 4> {
    r.map(|p| [p.dv1, p.dv2, p.dv3, p.tof])
}
fn hohmann_n<T, const N: usize>(
    r: Result<ma::HohmannPropagated<T, N>, UncertainError>,
) -> Rows<T, N, 3> {
    r.map(|p| [p.dv1, p.dv2, p.tof])
}
fn delaunay7<T>(r: Result<cl::DelaunayPropagated<T, 7>, UncertainError>) -> Rows<T, 7, 6> {
    r.map(|p| [p.big_l, p.big_g, p.big_h, p.l, p.g, p.h])
}
fn classical_n<T, const N: usize>(
    r: Result<cl::ClassicalPropagated<T, N>, UncertainError>,
) -> Rows<T, N, 6> {
    r.map(|p| [p.p, p.e, p.i, p.raan, p.argp, p.nu])
}
fn equinoctial_n<T, const N: usize>(
    r: Result<eq::EquinoctialPropagated<T, N>, UncertainError>,
) -> Rows<T, N, 6> {
    r.map(|p| [p.p, p.f, p.g, p.h, p.k, p.l])
}
fn rates6<T>(r: Result<j2::J2RatesPropagated<T>, UncertainError>) -> Rows<T, 6, 3> {
    r.map(|p| [Ok(p.raan_dot), Ok(p.argp_dot), Ok(p.mean_anomaly_dot)])
}

/// The note of an output: 0, or 1 + 256 * (position of the input + 1) for a warning.
fn note_of<T: Wide, const N: usize>(q: &Propagated<T, N>, names: &[&str; N]) -> f64 {
    q.output.warning.map_or(0.0, |w| {
        names.iter().position(|n| *n == w.input).map_or(1.0, |k| {
            1.0 + 256.0 * (f64::from(u16::try_from(k).unwrap_or(0)) + 1.0)
        })
    })
}

/// Run one call; `skip` leading exact arguments are read by the caller.
fn go<T: Wide, const N: usize, const M: usize>(
    args: &[f64],
    skip: usize,
    plain: &[&str],
    names: &[&str; N],
    s: &mut State,
    call: impl FnOnce([T; N], [T; N], Option<&[[T; N]; N]>) -> Rows<T, N, M>,
) -> Result<(), Fault> {
    let Some(rest) = args.get(skip..).filter(|r| r.len() == 2 * N) else {
        return bad("wrong argument count");
    };
    let mut v = [T::arg(0.0); N];
    let mut sd = [T::arg(0.0); N];
    for (slot, x) in v.iter_mut().chain(sd.iter_mut()).zip(rest) {
        *slot = T::arg(*x);
    }
    let rows = call(v, sd, None).map_err(|e| fault_of_u(&e, plain))?;
    if rows.iter().all(Result::is_err) {
        let reason = rows
            .iter()
            .find_map(|r| r.as_ref().err())
            .map_or("", |u| u.reason);
        return Err(Fault::Named(NO_VALUE, "", reason));
    }
    s.reasons.clear();
    for f in &rows {
        let (val, dev, note, g, why) = match f {
            Ok(q) => (
                q.output.value.to_f64(),
                q.output.std_dev.to_f64(),
                note_of(q, names),
                q.gradient.map(ricemath_orbit::Float::to_f64),
                "",
            ),
            Err(u) => (f64::NAN, f64::NAN, 2.0, [f64::NAN; N], u.reason),
        };
        s.result.extend([val, dev, note]);
        s.result.extend(g);
        let mut text = why.as_bytes().to_vec();
        text.push(0);
        s.reasons.push(text);
    }
    Ok(())
}

macro_rules! table {
    ($s:expr, $args:expr, $name:expr; $( $fname:literal, $n:literal, $names:expr, $plain:expr, |$v:ident, $sd:ident, $c:ident| $call:expr; )*) => {
        match $name {
            $( $fname => {
                let names: [&str; $n] = $names;
                go($args, 0, &$plain, &names, $s, |$v: [T; $n], $sd: [T; $n], $c| $call)
            } )*
            _ => bad("the function has no measured form"),
        }
    };
}

/// Call a measured form of function number `function`.
///
/// # Errors
/// `BadCall` for a wrong count or a function without a measured form; `Core` or `Named` for
/// an error of the call.
pub(crate) fn call_u<T: Wide>(function: u32, args: &[f64], s: &mut State) -> Result<(), Fault> {
    s.result.clear();
    if args.len() > MAX_VALUES {
        return bad("the list is too long");
    }
    let name = usize::try_from(function)
        .ok()
        .and_then(|n| FUNCTION_NAMES.get(n))
        .and_then(|c| c.to_str().ok());
    let Some(name) = name else {
        return bad("unknown function number");
    };
    if name == "phasing" {
        let revs = args
            .first()
            .copied()
            .map_or_else(|| bad("wrong argument count"), whole)?;
        let names = ["r", "phase", "mu"];
        return go::<T, 3, 3>(
            args,
            1,
            &["r", "phase", "revs", "mu"],
            &names,
            s,
            |v, sd, c| hohmann_n(ma::phasing_propagate(v, revs, sd, c)),
        );
    }
    table! { s, args, name;
        "true_from_eccentric", 2, ["eccentric_anomaly", "e"], ["eccentric_anomaly", "e"], |v, sd, c| one(an::true_from_eccentric_propagate(v, sd, c));
        "eccentric_from_true", 2, ["true_anomaly", "e"], ["true_anomaly", "e"], |v, sd, c| one(an::eccentric_from_true_propagate(v, sd, c));
        "mean_from_eccentric", 2, ["eccentric_anomaly", "e"], ["eccentric_anomaly", "e"], |v, sd, c| one(an::mean_from_eccentric_propagate(v, sd, c));
        "true_from_hyperbolic", 2, ["hyperbolic_anomaly", "e"], ["hyperbolic_anomaly", "e"], |v, sd, c| one(an::true_from_hyperbolic_propagate(v, sd, c));
        "hyperbolic_from_true", 2, ["true_anomaly", "e"], ["true_anomaly", "e"], |v, sd, c| one(an::hyperbolic_from_true_propagate(v, sd, c));
        "mean_from_hyperbolic", 2, ["hyperbolic_anomaly", "e"], ["hyperbolic_anomaly", "e"], |v, sd, c| one(an::mean_from_hyperbolic_propagate(v, sd, c));
        "eccentric_from_mean", 2, ["mean_anomaly", "e"], ["mean_anomaly", "e"], |v, sd, c| one(ke::eccentric_from_mean_propagate(v, sd, c));
        "hyperbolic_from_mean", 2, ["mean_anomaly", "e"], ["mean_anomaly", "e"], |v, sd, c| one(ke::hyperbolic_from_mean_propagate(v, sd, c));
        "true_from_parabolic_mean", 1, ["mean_anomaly"], ["mean_anomaly"], |v, sd, c| one(ke::true_from_parabolic_mean_propagate(v, sd, c));
        "parabolic_mean_from_true", 1, ["true_anomaly"], ["true_anomaly"], |v, sd, c| one(ke::parabolic_mean_from_true_propagate(v, sd, c));
        "true_from_mean", 2, ["mean_anomaly", "e"], ["mean_anomaly", "e"], |v, sd, c| one(ke::true_from_mean_propagate(v, sd, c));
        "time_of_flight", 5, ["p", "e", "nu1", "nu2", "mu"], ["p", "e", "nu1", "nu2", "mu"], |v, sd, c| one(ke::time_of_flight_propagate(v, sd, c));
        "true_at_time", 5, ["p", "e", "nu0", "dt", "mu"], ["p", "e", "nu0", "dt", "mu"], |v, sd, c| one(ke::true_at_time_propagate(v, sd, c));
        "stumpff_c2", 1, ["psi"], ["psi"], |v, sd, c| one(st::stumpff_c2_propagate(v, sd, c));
        "stumpff_c3", 1, ["psi"], ["psi"], |v, sd, c| one(st::stumpff_c3_propagate(v, sd, c));
        "flight_path_angle", 2, ["e", "nu"], ["e", "nu"], |v, sd, c| one(cl::flight_path_angle_propagate(v, sd, c));
        "radius_at_true", 3, ["p", "e", "nu"], ["p", "e", "nu"], |v, sd, c| one(cl::radius_at_true_propagate(v, sd, c));
        "speed_at_true", 4, ["p", "e", "nu", "mu"], ["p", "e", "nu", "mu"], |v, sd, c| one(cl::speed_at_true_propagate(v, sd, c));
        "true_at_radius", 3, ["p", "e", "r"], ["p", "e", "r"], |v, sd, c| one(cl::true_at_radius_propagate(v, sd, c));
        "classical_to_state", 7, ["p", "e", "i", "raan", "argp", "nu", "mu"], ["p", "e", "i", "raan", "argp", "nu", "mu"], |v, sd, c| state7(cl::classical_to_state_propagate(v, sd, c));
        "equinoctial_to_state", 7, ["p", "f", "g", "h", "k", "l", "mu"], ["p", "f", "g", "h", "k", "l", "mu"], |v, sd, c| state7(eq::equinoctial_to_state_propagate(v, sd, c));
        "classical_to_delaunay", 7, ["p", "e", "i", "raan", "argp", "nu", "mu"], ["p", "e", "i", "raan", "argp", "nu", "mu"], |v, sd, c| delaunay7(cl::classical_to_delaunay_propagate(v, sd, c));
        "delaunay_to_classical", 7, ["big_l", "big_g", "big_h", "l", "g", "h", "mu"], ["big_l", "big_g", "big_h", "l", "g", "h", "mu"], |v, sd, c| classical_n(cl::delaunay_to_classical_propagate(v, sd, c));
        "classical_to_equinoctial", 6, ["p", "e", "i", "raan", "argp", "nu"], ["p", "e", "i", "raan", "argp", "nu"], |v, sd, c| equinoctial_n(eq::classical_to_equinoctial_propagate(v, sd, c));
        "equinoctial_to_classical", 6, ["p", "f", "g", "h", "k", "l"], ["p", "f", "g", "h", "k", "l"], |v, sd, c| classical_n(eq::equinoctial_to_classical_propagate(v, sd, c));
        "mean_longitude_from_true", 3, ["f", "g", "true_longitude"], ["f", "g", "true_longitude"], |v, sd, c| one(eq::mean_longitude_from_true_propagate(v, sd, c));
        "eccentric_longitude_from_mean", 3, ["f", "g", "mean_longitude"], ["f", "g", "mean_longitude"], |v, sd, c| one(eq::eccentric_longitude_from_mean_propagate(v, sd, c));
        "true_longitude_from_mean", 3, ["f", "g", "mean_longitude"], ["f", "g", "mean_longitude"], |v, sd, c| one(eq::true_longitude_from_mean_propagate(v, sd, c));
        "j2_rates", 6, ["a", "e", "i", "mu", "j2", "r_eq"], ["a", "e", "i", "mu", "j2", "r_eq"], |v, sd, c| rates6(j2::j2_rates_propagate(v, sd, c));
        "nodal_period", 6, ["a", "e", "i", "mu", "j2", "r_eq"], ["a", "e", "i", "mu", "j2", "r_eq"], |v, sd, c| one(j2::nodal_period_propagate(v, sd, c));
        "apsidal_period", 6, ["a", "e", "i", "mu", "j2", "r_eq"], ["a", "e", "i", "mu", "j2", "r_eq"], |v, sd, c| one(j2::apsidal_period_propagate(v, sd, c));
        "sun_synchronous_inclination", 6, ["a", "e", "raan_dot", "mu", "j2", "r_eq"], ["a", "e", "raan_dot", "mu", "j2", "r_eq"], |v, sd, c| one(j2::sun_synchronous_inclination_propagate(v, sd, c));
        "sun_synchronous_semi_major_axis", 6, ["e", "i", "raan_dot", "mu", "j2", "r_eq"], ["e", "i", "raan_dot", "mu", "j2", "r_eq"], |v, sd, c| one(j2::sun_synchronous_semi_major_axis_propagate(v, sd, c));
        "hohmann", 3, ["r1", "r2", "mu"], ["r1", "r2", "mu"], |v, sd, c| hohmann_n(ma::hohmann_propagate(v, sd, c));
        "bielliptic", 4, ["r1", "rb", "r2", "mu"], ["r1", "rb", "r2", "mu"], |v, sd, c| bielliptic4(ma::bielliptic_propagate(v, sd, c));
        "plane_change", 2, ["v", "angle"], ["v", "angle"], |v, sd, c| one(ma::plane_change_propagate(v, sd, c));
        "combined_plane_change", 3, ["v1", "v2", "angle"], ["v1", "v2", "angle"], |v, sd, c| one(ma::combined_plane_change_propagate(v, sd, c));
        "departure_delta_v", 3, ["r", "v_inf", "mu"], ["r", "v_inf", "mu"], |v, sd, c| one(ma::departure_delta_v_propagate(v, sd, c));
        "rendezvous_phase_angle", 3, ["r1", "r2", "mu"], ["r1", "r2", "mu"], |v, sd, c| one(ma::rendezvous_phase_angle_propagate(v, sd, c));
        "universal_anomaly", 5, ["r0", "rv0", "alpha", "dt", "mu"], ["r0", "rv0", "alpha", "dt", "mu"], |v, sd, c| one(pr::universal_anomaly_propagate(v, sd, c));
        "propagate_j2_secular", 10, ["p", "e", "i", "raan", "argp", "nu", "dt", "mu", "j2", "r_eq"], ["p", "e", "i", "raan", "argp", "nu", "dt", "mu", "j2", "r_eq"], |v, sd, c| classical_n(pr::propagate_j2_secular_propagate(v, sd, c));
    }
}

/// Call a measured form with `f64`; return the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_orbit_wasm_call_u(function: u32) -> i32 {
    run::<f64>(function)
}

/// Call a measured form with each float argument rounded to `f32`; return the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_orbit_wasm_call_f32_u(function: u32) -> i32 {
    run::<f32>(function)
}

fn run<T: Wide>(function: u32) -> i32 {
    with(|s| {
        let args = core::mem::take(&mut s.args);
        let outcome = call_u::<T>(function, &args, s);
        s.args = args;
        *s.error = match outcome {
            Ok(()) => detail(0, ""),
            Err(e) => super::fault_detail(e),
        };
        if s.error.code != 0 {
            s.result.clear();
        }
        s.error.code
    })
}

/// The address of the NUL-terminated reason of output `k` of the last measured call; the text
/// is empty when that output is available. 0 when `k` is out of range.
#[unsafe(no_mangle)]
pub extern "C" fn rm_orbit_wasm_reason_ptr(k: u32) -> u32 {
    with(|s| {
        usize::try_from(k)
            .ok()
            .and_then(|k| s.reasons.get(k))
            .map_or(0, |t| address(t.as_ptr()))
    })
}
