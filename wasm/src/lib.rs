//! A WebAssembly module with a plain C ABI over `ricemath-orbit`; it has no import.
//!
//! The host writes the argument list, calls one numbered export, then reads the result list.
//! Argument and result lists hold `f64`; the f32 form rounds each float argument to `f32`.
//! Status 0 is success, a C status code is a core error, and 100 is a bad call.
use core::cell::RefCell;
use core::ffi::{CStr, c_char};
use ricemath_orbit::{
    Classical, Direction, Equinoctial, Error, Float, Lambert, State as OrbitState, anomaly,
<<<<<<< HEAD
    classical, equinoctial, j2, kepler, lambert, lambert_izzo, low_thrust, maneuver, propagate,
    relative, stumpff, vector,
=======
    classical, covariance, equinoctial, j2, kepler, lambert, lambert_izzo, maneuver, propagate,
    stumpff, three_body, vector,
>>>>>>> origin/dev-001
};
use ricemath_orbit_capi::{Fault as CFault, RmOrbitErrorDetail, fault_of};

pub mod measured;

/// Status of a call with a wrong argument count, an unknown function number or a list too long.
pub const RM_ORBIT_WASM_BAD_CALL: i32 = 100;
/// The most values in one list.
pub const MAX_VALUES: usize = 16_777_216;

/// The numeric function names; the index is the function number.
#[rustfmt::skip]
pub const FUNCTION_NAMES: [&CStr; 57] = [
    // C export order of `capi/src/lib.rs`.
    c"true_from_eccentric", c"eccentric_from_true", c"mean_from_eccentric",
    c"true_from_hyperbolic", c"hyperbolic_from_true", c"mean_from_hyperbolic",
    c"eccentric_from_mean", c"hyperbolic_from_mean", c"true_from_parabolic_mean",
    c"parabolic_mean_from_true", c"true_from_mean", c"stumpff_c2", c"stumpff_c3",
    c"classical_to_state", c"state_to_classical", c"equinoctial_to_state", c"state_to_equinoctial",
    c"classical_to_equinoctial", c"equinoctial_to_classical", c"propagate", c"j2_rates",
    c"hohmann", c"bielliptic", c"plane_change", c"combined_plane_change", c"universal_anomaly",
    c"sun_synchronous_inclination", c"lambert",
    // Core functions with no C export yet, in the module order of `src/lib.rs`.
    c"classical_to_delaunay", c"delaunay_to_classical", c"flight_path_angle", c"radius_at_true",
    c"speed_at_true", c"true_at_radius", c"mean_longitude_from_true",
    c"eccentric_longitude_from_mean", c"true_longitude_from_mean", c"nodal_period",
    c"apsidal_period", c"sun_synchronous_semi_major_axis", c"time_of_flight", c"true_at_time",
    c"lambert_multi", c"lambert_min_energy", c"lambert_parabolic_time", c"departure_delta_v",
    c"phasing", c"rendezvous_phase_angle", c"propagate_j2_secular", c"add", c"sub", c"scale",
    c"dot", c"cross", c"norm",
    // Izzo Lambert, in module `lambert_izzo`.
    c"lambert_izzo", c"lambert_izzo_multi",
];

/// Text functions follow the numeric catalogue in the exported function numbers.
/// Keep them separate: numeric replay clients share their catalogue with the C API.
pub const TEXT_FUNCTION_NAMES: [&CStr; 5] = [
    c"tle_checksum",
    c"parse_tle",
    c"sgp4_init",
    c"sgp4_propagate",
    c"sgp4_free",
];

<<<<<<< HEAD
/// The functions of `relative` and `low_thrust`, numbers 62 to 72 (after the text functions).
pub const EXTRA_FUNCTION_NAMES: [&CStr; 11] = [
    c"cw_state_transition",
    c"cw_propagate",
    c"cw_two_impulse",
    c"hill_drift_per_orbit",
    c"hill_drift_rate",
    c"edelbaum_delta_v",
    c"edelbaum_start_yaw",
    c"constant_acceleration_time",
    c"oberth_excess_speed",
    c"ground_track_shift",
    c"repeat_ground_track_semi_major_axis",
=======
/// Three-body and covariance functions; their numbers follow the text functions (62 to 73).
pub const THREE_BODY_FUNCTION_NAMES: [&CStr; 12] = [
    c"cr3bp_mass_ratio",
    c"cr3bp_acceleration",
    c"jacobi_constant",
    c"lagrange_points",
    c"cr3bp_angular_rate",
    c"cr3bp_to_si",
    c"cr3bp_from_si",
    c"cr3bp_time_to_si",
    c"cr3bp_time_from_si",
    c"state_transition_matrix",
    c"propagate_covariance",
    c"propagate_covariance_with_noise",
>>>>>>> origin/dev-001
];

/// A failed call.
#[derive(Clone, Copy, Debug)]
pub enum Fault {
    /// A wrong argument count, an unknown or not yet added function number, or a list too long.
    BadCall(&'static str),
    /// An error of the core, with the C status code and detail.
    Core(CFault),
    /// An SGP4 error with its C status code and reason.
    Sgp4(i32, &'static str),
    /// An error of a measured call: status code, field name and reason.
    Named(i32, &'static str, &'static str),
}

/// A float type that is built from an `f64` argument; `f32` rounds.
pub trait Wide: Float {
    /// The argument as this type.
    fn arg(x: f64) -> Self;
}
impl Wide for f64 {
    fn arg(x: f64) -> Self {
        x
    }
}
impl Wide for f32 {
    fn arg(x: f64) -> Self {
        let bits = x.to_bits();
        let sign = (bits >> 32) & 0x8000_0000;
        let exponent = (bits >> 52) & 0x7ff;
        let fraction = bits & 0x000f_ffff_ffff_ffff;
        let magnitude = if exponent == 0x7ff {
            // Preserve the representable NaN payload and quiet signaling NaNs.
            0x7f80_0000
                | if fraction == 0 {
                    0
                } else {
                    (fraction >> 29) | 0x0040_0000
                }
        } else if exponent > 1150 {
            0x7f80_0000
        } else if exponent < 873 {
            0
        } else {
            // Normal f32 values discard 29 significand bits. Subnormals discard
            // more, down to 53 bits at the halfway point above signed zero.
            let significand = fraction | (1_u64 << 52);
            let shift = if exponent >= 897 { 29 } else { 926 - exponent };
            let retained = significand >> shift;
            let remainder = significand & ((1_u64 << shift) - 1);
            let halfway = 1_u64 << (shift - 1);
            let round_up = remainder > halfway || (remainder == halfway && retained & 1 != 0);
            // A carry naturally enters the next exponent, including infinity.
            (exponent.saturating_sub(897) << 23) + retained + u64::from(round_up)
        };
        // The assembled IEEE binary32 encoding occupies only the low four bytes.
        let [a, b, c, d, _, _, _, _] = (sign | magnitude).to_le_bytes();
        Self::from_bits(u32::from_le_bytes([a, b, c, d]))
    }
}

fn bad<R>(reason: &'static str) -> Result<R, Fault> {
    Err(Fault::BadCall(reason))
}

fn exact<const N: usize>(args: &[f64]) -> Result<[f64; N], Fault> {
    args.try_into().or(bad("wrong argument count"))
}

fn take<T: Wide, const N: usize>(args: &[f64]) -> Result<[T; N], Fault> {
    exact::<N>(args).map(|a| a.map(T::arg))
}

fn whole(x: f64) -> Result<u32, Fault> {
    if x.fract() == 0.0 && (0.0..=f64::from(u32::MAX)).contains(&x) {
        return format!("{x}")
            .parse::<u32>()
            .or_else(|_| bad("a count must be a whole number of u32"));
    }
    bad("a count must be a whole number of u32")
}

fn emit<T: Wide, R, const M: usize>(
    out: &mut Vec<f64>,
    result: Result<R, Error>,
    names: &[&str],
    fields: impl FnOnce(R) -> [T; M],
) -> Result<(), Fault> {
    let value = result.map_err(|e| Fault::Core(fault_of(&e, names)))?;
    out.extend(fields(value).map(Float::to_f64));
    Ok(())
}

// Record fields share the C argument position of their record; later arguments follow it.
const REC_STATE: [&str; 2] = ["r", "v"];
const REC_CLASSICAL: [&str; 6] = ["p", "e", "i", "raan", "argp", "nu"];
const REC_DELAUNAY: [&str; 6] = ["big_l", "big_g", "big_h", "l", "g", "h"];
const REC_EQUINOCTIAL: [&str; 6] = ["p", "f", "g", "h", "k", "l"];
fn emit_record<T: Wide, R, const M: usize>(
    out: &mut Vec<f64>,
    result: Result<R, Error>,
    record: &[&str],
    rest: &[&str],
    fields: impl FnOnce(R) -> [T; M],
) -> Result<(), Fault> {
    let value = result.map_err(|e| {
        let first = match &e {
            Error::InvalidInput { name, .. } if record.contains(name) => *name,
            _ => "",
        };
        let mut table = vec![first];
        table.extend_from_slice(rest);
        Fault::Core(fault_of(&e, &table))
    })?;
    out.extend(fields(value).map(Float::to_f64));
    Ok(())
}

// Take the arguments by name, call the core and push the result fields.
macro_rules! run {
    ($args:expr, $out:expr, $core:path, [$($n:ident),+], $fields:expr) => {{
        let [$($n),+] = take::<T, { [$(stringify!($n)),+].len() }>($args)?;
        emit($out, $core($($n),+), &[$(stringify!($n)),+], $fields)
    }};
}

/// Call function number `function` with `args`; the result fields go to `out`.
///
/// # Errors
/// `BadCall` for a wrong count, an unknown number or a list above 16777216 values;
/// `Core` for a core error.
pub fn call<T: Wide>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    if args.len() > MAX_VALUES {
        return bad("the list is too long");
    }
    let one = |v: T| [v];
    match function {
        0 => run!(
            args,
            out,
            anomaly::true_from_eccentric,
            [eccentric_anomaly, e],
            one
        ),
        1 => run!(
            args,
            out,
            anomaly::eccentric_from_true,
            [true_anomaly, e],
            one
        ),
        2 => run!(
            args,
            out,
            anomaly::mean_from_eccentric,
            [eccentric_anomaly, e],
            one
        ),
        3 => run!(
            args,
            out,
            anomaly::true_from_hyperbolic,
            [hyperbolic_anomaly, e],
            one
        ),
        4 => run!(
            args,
            out,
            anomaly::hyperbolic_from_true,
            [true_anomaly, e],
            one
        ),
        5 => run!(
            args,
            out,
            anomaly::mean_from_hyperbolic,
            [hyperbolic_anomaly, e],
            one
        ),
        6 => run!(
            args,
            out,
            kepler::eccentric_from_mean,
            [mean_anomaly, e],
            one
        ),
        7 => run!(
            args,
            out,
            kepler::hyperbolic_from_mean,
            [mean_anomaly, e],
            one
        ),
        8 => run!(
            args,
            out,
            kepler::true_from_parabolic_mean,
            [mean_anomaly],
            one
        ),
        9 => run!(
            args,
            out,
            kepler::parabolic_mean_from_true,
            [true_anomaly],
            one
        ),
        10 => run!(args, out, kepler::true_from_mean, [mean_anomaly, e], one),
        _ => call_high::<T>(function, args, out),
    }
}

fn call_high<T: Wide>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    let one = |v: T| [v];
    match function {
        11 => run!(args, out, stumpff::stumpff_c2, [psi], one),
        12 => run!(args, out, stumpff::stumpff_c3, [psi], one),
        20 => run!(args, out, j2::j2_rates, [a, e, i, mu, j2, r_eq], |v| {
            [v.raan_dot, v.argp_dot, v.mean_anomaly_dot]
        }),
        21 => run!(args, out, maneuver::hohmann, [r1, r2, mu], |v| [
            v.dv1, v.dv2, v.tof
        ]),
        22 => run!(args, out, maneuver::bielliptic, [r1, rb, r2, mu], |v| {
            [v.dv1, v.dv2, v.dv3, v.tof]
        }),
        23 => run!(args, out, maneuver::plane_change, [v, angle], one),
        24 => run!(
            args,
            out,
            maneuver::combined_plane_change,
            [v1, v2, angle],
            one
        ),
        26 => run!(
            args,
            out,
            j2::sun_synchronous_inclination,
            [a, e, raan_dot, mu, j2, r_eq],
            one
        ),
        37 => run!(args, out, j2::nodal_period, [a, e, i, mu, j2, r_eq], one),
        38 => run!(args, out, j2::apsidal_period, [a, e, i, mu, j2, r_eq], one),
        39 => run!(
            args,
            out,
            j2::sun_synchronous_semi_major_axis,
            [e, i, raan_dot, mu, j2, r_eq],
            one
        ),
        40 => run!(args, out, kepler::time_of_flight, [p, e, nu1, nu2, mu], one),
        41 => run!(args, out, kepler::true_at_time, [p, e, nu0, dt, mu], one),
        45 => run!(args, out, maneuver::departure_delta_v, [r, v_inf, mu], one),
        46 => {
            let [r, phase, revs, mu] = exact::<4>(args)?;
            let result = maneuver::phasing(T::arg(r), T::arg(phase), whole(revs)?, T::arg(mu));
            emit(out, result, &["r", "phase", "revs", "mu"], |v| {
                [v.dv1, v.dv2, v.tof]
            })
        }
        47 => run!(
            args,
            out,
            maneuver::rendezvous_phase_angle,
            [r1, r2, mu],
            one
        ),
        _ => call_remaining::<T>(function, args, out),
    }
}

// Record fields are flattened in declaration order; core errors retain argument names.
fn state_fields<T>(v: OrbitState<T>) -> [T; 6] {
    let OrbitState {
        r: [a, b, c],
        v: [d, e, f],
    } = v;
    [a, b, c, d, e, f]
}
fn classical_fields<T>(v: Classical<T>) -> [T; 6] {
    [v.p, v.e, v.i, v.raan, v.argp, v.nu]
}
fn equinoctial_fields<T>(v: Equinoctial<T>) -> [T; 6] {
    [v.p, v.f, v.g, v.h, v.k, v.l]
}
fn delaunay_fields<T>(v: classical::Delaunay<T>) -> [T; 6] {
    [v.big_l, v.big_g, v.big_h, v.l, v.g, v.h]
}
fn classical_record<T>([p, e, i, raan, argp, nu]: [T; 6]) -> Classical<T> {
    Classical {
        p,
        e,
        i,
        raan,
        argp,
        nu,
    }
}
fn equinoctial_record<T>([p, f, g, h, k, l]: [T; 6]) -> Equinoctial<T> {
    Equinoctial { p, f, g, h, k, l }
}
fn state_record<T>([a, b, c, d, e, f]: [T; 6]) -> OrbitState<T> {
    OrbitState {
        r: [a, b, c],
        v: [d, e, f],
    }
}

fn call_extra<T: Wide>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    let one = |v: T| [v];
    match function {
        62 => {
            let [n, t] = take::<T, 2>(args)?;
            emit(out, relative::cw_state_transition(n, t), &["n", "t"], |m| {
                let mut flat = [T::ZERO; 36];
                for (slot, value) in flat.iter_mut().zip(m.iter().flatten()) {
                    *slot = *value;
                }
                flat
            })
        }
        63 => {
            let (r0, v0, n, t) = take_relative::<T>(args)?;
            emit(
                out,
                relative::cw_propagate(r0, v0, n, t),
                &["r0", "v0", "n", "t"],
                |(r, v)| [r[0], r[1], r[2], v[0], v[1], v[2]],
            )
        }
        64 => {
            let (r0, v0, n, tof) = take_relative::<T>(args)?;
            emit(
                out,
                relative::cw_two_impulse(r0, v0, n, tof),
                &["r0", "v0", "n", "tof"],
                |(a, b)| [a[0], a[1], a[2], b[0], b[1], b[2]],
            )
        }
        65 => run!(args, out, relative::hill_drift_per_orbit, [da], one),
        66 => run!(args, out, relative::hill_drift_rate, [n, da], one),
        67 => run!(args, out, low_thrust::edelbaum_delta_v, [v0, vf, di], one),
        68 => run!(args, out, low_thrust::edelbaum_start_yaw, [v0, vf, di], one),
        69 => run!(
            args,
            out,
            low_thrust::constant_acceleration_time,
            [dv, a],
            one
        ),
        70 => run!(
            args,
            out,
            low_thrust::oberth_excess_speed,
            [v_inf, dv, rp, mu],
            one
        ),
        71 => run!(
            args,
            out,
            low_thrust::ground_track_shift,
            [period, omega],
            one
        ),
        72 => {
            let [revs, days, omega, mu] = exact::<4>(args)?;
            let result = low_thrust::repeat_ground_track_semi_major_axis(
                whole(revs)?,
                whole(days)?,
                T::arg(omega),
                T::arg(mu),
            );
            emit(out, result, &["revs", "days", "omega", "mu"], one)
        }
        _ => bad("unknown function number"),
    }
}

/// The eight values `r0 (3), v0 (3), n, t` of a Clohessy-Wiltshire call.
fn take_relative<T: Wide>(args: &[f64]) -> Result<([T; 3], [T; 3], T, T), Fault> {
    let [a, b, c, d, e, f, n, t] = take::<T, 8>(args)?;
    Ok(([a, b, c], [d, e, f], n, t))
}

#[rustfmt::skip]
fn call_remaining<T: Wide>(function: u32, inputs: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
<<<<<<< HEAD
    if (62..=72).contains(&function) { return call_extra::<T>(function, inputs, out); }
=======
    if (62..=73).contains(&function) { return call_three_body::<T>(function, inputs, out); }
>>>>>>> origin/dev-001
    if function == 57 || function == 58 { return call_tle(function, inputs, out); }
    if (59..=61).contains(&function) { return call_sgp4(function, inputs, out); }
    let one = |v: T| [v];
    match function {
        13..=18 | 28..=29 => call_records::<T>(function, inputs, out),
        19 => {
            let [a,b,c,d,e,f,dt,mu] = take::<T,8>(inputs)?;
            emit_record(out, propagate(state_record([a,b,c,d,e,f]),dt,mu), &REC_STATE, &["dt","mu"], state_fields)
        }
        25 => run!(inputs,out,propagate::universal_anomaly,[r0,rv0,alpha,dt,mu],one),
        27 | 42..=44 | 55..=56 => call_lambert::<T>(function,inputs,out),
        30 => run!(inputs,out,classical::flight_path_angle,[e,nu],one),
        31 => run!(inputs,out,classical::radius_at_true,[p,e,nu],one),
        32 => run!(inputs,out,classical::speed_at_true,[p,e,nu,mu],one),
        33 => run!(inputs,out,classical::true_at_radius,[p,e,r],one),
        34 => run!(inputs,out,equinoctial::mean_longitude_from_true,[f,g,true_longitude],one),
        35 => run!(inputs,out,equinoctial::eccentric_longitude_from_mean,[f,g,mean_longitude],one),
        36 => run!(inputs,out,equinoctial::true_longitude_from_mean,[f,g,mean_longitude],one),
        48 => {
            let [p,e,i,raan,argp,nu,dt,mu,j2,r_eq] = take::<T,10>(inputs)?;
            emit_record(out,propagate::propagate_j2_secular(classical_record([p,e,i,raan,argp,nu]),dt,mu,j2,r_eq),
                &REC_CLASSICAL,&["dt","mu","j2","r_eq"],classical_fields)
        }
        49..=54 => call_vector::<T>(function,inputs,out),
        _ => bad("unknown function number"),
    }
}

fn vec3<T: Copy>(a: &[T], at: usize) -> Result<[T; 3], Fault> {
    match a.get(at..at + 3) {
        Some(&[x, y, z]) => Ok([x, y, z]),
        _ => bad("wrong argument count"),
    }
}

fn at<T: Copy>(a: &[T], i: usize) -> Result<T, Fault> {
    a.get(i)
        .copied()
        .ok_or(Fault::BadCall("wrong argument count"))
}

fn matrix6<T: Copy>(a: &[T], first: usize) -> Result<[[T; 6]; 6], Fault> {
    let cell = |i: usize, j: usize| at(a, first + 6 * i + j);
    let row = |i: usize| -> Result<[T; 6], Fault> {
        Ok([
            cell(i, 0)?,
            cell(i, 1)?,
            cell(i, 2)?,
            cell(i, 3)?,
            cell(i, 4)?,
            cell(i, 5)?,
        ])
    };
    Ok([row(0)?, row(1)?, row(2)?, row(3)?, row(4)?, row(5)?])
}

fn matrix_fields<T: Copy>(m: [[T; 6]; 6]) -> Vec<T> {
    m.iter().flatten().copied().collect()
}

fn emit_list<T: Wide, R>(
    out: &mut Vec<f64>,
    result: Result<R, Error>,
    record: &[&str],
    rest: &[&str],
    fields: impl FnOnce(R) -> Vec<T>,
) -> Result<(), Fault> {
    let value = result.map_err(|e| {
        let first = match &e {
            Error::InvalidInput { name, .. } if record.contains(name) => *name,
            _ => "",
        };
        let mut table = vec![first];
        table.extend_from_slice(rest);
        Fault::Core(fault_of(&e, &table))
    })?;
    out.extend(fields(value).into_iter().map(Float::to_f64));
    Ok(())
}

#[rustfmt::skip]
fn call_three_body<T: Wide>(function: u32, inputs: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    let one = |v: T| vec![v];
    let a: Vec<T> = inputs.iter().map(|&x| T::arg(x)).collect();
    let want = |n: usize| if a.len() == n { Ok(()) } else { bad("wrong argument count") };
    match function {
        62 => { want(2)?; emit_list(out, three_body::cr3bp_mass_ratio(at(&a, 0)?, at(&a, 1)?), &["m1"], &["m2"], one) }
        63 => { want(7)?; let (r, v) = (vec3(&a, 0)?, vec3(&a, 3)?);
            emit_list(out, three_body::cr3bp_acceleration(r, v, at(&a, 6)?), &["r", "v"], &["m"], |x| x.to_vec()) }
        64 => { want(7)?; let (r, v) = (vec3(&a, 0)?, vec3(&a, 3)?);
            emit_list(out, three_body::jacobi_constant(r, v, at(&a, 6)?), &["r", "v"], &["m"], one) }
        65 => { want(1)?;
            emit_list(out, three_body::lagrange_points(at(&a, 0)?), &["m"], &[], |p| {
                [p.l1, p.l2, p.l3, p.l4, p.l5].into_iter().flatten().collect() }) }
        66 => { want(2)?; emit_list(out, three_body::cr3bp_angular_rate(at(&a, 0)?, at(&a, 1)?), &["mu_total"], &["a"], one) }
        67 | 68 => { want(8)?;
            let s = state_record([at(&a, 0)?, at(&a, 1)?, at(&a, 2)?, at(&a, 3)?, at(&a, 4)?, at(&a, 5)?]);
            let r = if function == 67 { three_body::cr3bp_to_si(s, at(&a, 6)?, at(&a, 7)?) } else { three_body::cr3bp_from_si(s, at(&a, 6)?, at(&a, 7)?) };
            emit_list(out, r, &["state"], &["a", "n"], |x| [x.r, x.v].into_iter().flatten().collect()) }
        69 => { want(2)?; emit_list(out, three_body::cr3bp_time_to_si(at(&a, 0)?, at(&a, 1)?), &["t"], &["n"], one) }
        70 => { want(2)?; emit_list(out, three_body::cr3bp_time_from_si(at(&a, 0)?, at(&a, 1)?), &["t"], &["n"], one) }
        71 => { want(8)?;
            let s = state_record([at(&a, 0)?, at(&a, 1)?, at(&a, 2)?, at(&a, 3)?, at(&a, 4)?, at(&a, 5)?]);
            emit_list(out, covariance::state_transition_matrix(s, at(&a, 6)?, at(&a, 7)?), &["r", "v"], &["dt", "mu"], matrix_fields) }
        72 => { want(44)?;
            let s = state_record([at(&a, 0)?, at(&a, 1)?, at(&a, 2)?, at(&a, 3)?, at(&a, 4)?, at(&a, 5)?]);
            let p = matrix6(&a, 6)?;
            emit_list(out, covariance::propagate_covariance(s, p, at(&a, 42)?, at(&a, 43)?), &["r", "v"], &["cov", "dt", "mu"], matrix_fields) }
        _ => { want(80)?;
            let s = state_record([at(&a, 0)?, at(&a, 1)?, at(&a, 2)?, at(&a, 3)?, at(&a, 4)?, at(&a, 5)?]);
            let (p, q) = (matrix6(&a, 6)?, matrix6(&a, 42)?);
            emit_list(out, covariance::propagate_covariance_with_noise(s, p, q, at(&a, 78)?, at(&a, 79)?), &["r", "v"], &["cov", "noise", "dt", "mu"], matrix_fields) }
    }
}

#[rustfmt::skip]
fn call_records<T: Wide>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    if function == 17 || function == 18 {
        let a = take::<T,6>(args)?;
        return if function == 17 {
            emit_record(out,equinoctial::classical_to_equinoctial(classical_record(a)), &REC_CLASSICAL, &[],equinoctial_fields)
        } else {
            emit_record(out,equinoctial::equinoctial_to_classical(equinoctial_record(a)), &REC_EQUINOCTIAL, &[],classical_fields)
        };
    }
    let [a,b,c,d,e,f,mu] = take::<T,7>(args)?;
    let fields = [a,b,c,d,e,f];
    match function {
        13 => emit_record(out,classical::classical_to_state(classical_record(fields),mu), &REC_CLASSICAL, &["mu"],state_fields),
        14 => emit_record(out,classical::state_to_classical(state_record(fields),mu), &REC_STATE, &["mu"],classical_fields),
        15 => emit_record(out,equinoctial::equinoctial_to_state(equinoctial_record(fields),mu), &REC_EQUINOCTIAL, &["mu"],state_fields),
        16 => emit_record(out,equinoctial::state_to_equinoctial(state_record(fields),mu), &REC_STATE, &["mu"],equinoctial_fields),
        28 => emit_record(out,classical::classical_to_delaunay(classical_record(fields),mu), &REC_CLASSICAL, &["mu"],delaunay_fields),
        _ => emit_record(out,classical::delaunay_to_classical(classical::Delaunay { big_l:a,big_g:b,big_h:c,l:d,g:e,h:f },mu), &REC_DELAUNAY, &["mu"],classical_fields),
    }
}

fn flag(x: f64) -> Result<bool, Fault> {
    match x {
        0.0 => Ok(false),
        1.0 => Ok(true),
        _ => bad("a flag must be 0 or 1"),
    }
}
fn direction(x: f64, names: &[&str]) -> Result<Direction, Fault> {
    match x {
        0.0 => Ok(Direction::Prograde),
        1.0 => Ok(Direction::Retrograde),
        _ => Err(Fault::Core(fault_of(
            &Error::InvalidInput {
                name: "direction",
                reason: "must be 0 (prograde) or 1 (retrograde)",
            },
            names,
        ))),
    }
}

#[rustfmt::skip]
fn call_lambert<T: Wide>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    let velocities = |v: Lambert<T>| {
        let [a,b,c] = v.v1;
        let [d,e,f] = v.v2;
        [a,b,c,d,e,f]
    };
    if function == 43 || function == 44 {
        let [a,b,c,d,e,f,mu,dir] = exact::<8>(args)?;
        let [a,b,c,d,e,f,mu] = [a,b,c,d,e,f,mu].map(T::arg);
        let names = &["r1","r2","mu","direction"];
        let dir = direction(dir,names)?;
        return if function == 43 {
            emit(out,lambert::lambert_min_energy([a,b,c],[d,e,f],mu,dir),names,|(a,t)| [a,t])
        } else {
            emit(out,lambert::lambert_parabolic_time([a,b,c],[d,e,f],mu,dir),names,|v| [v])
        };
    }
    let (base, revs, right) = if function == 42 || function == 56 {
        let [a,b,c,d,e,f,tof,mu,dir,revs,right] = exact::<11>(args)?;
        ([a,b,c,d,e,f,tof,mu,dir],whole(revs)?,flag(right)?)
    } else { (exact::<9>(args)?,0,false) };
    let [a,b,c,d,e,f,tof,mu,dir] = base;
    let [a,b,c,d,e,f,tof,mu] = [a,b,c,d,e,f,tof,mu].map(T::arg);
    let names = &["r1","r2","tof","mu","direction","revs","right_branch"];
    let dir = direction(dir,names)?;
    let result = if function == 56 {
        lambert_izzo::lambert_izzo_multi([a,b,c],[d,e,f],tof,mu,dir,revs,right)
    } else if function == 55 {
        lambert_izzo::lambert_izzo([a,b,c],[d,e,f],tof,mu,dir)
    } else if function == 42 {
        lambert::lambert_multi([a,b,c],[d,e,f],tof,mu,dir,revs,right)
    } else { lambert([a,b,c],[d,e,f],tof,mu,dir) };
    emit(out,result,names,velocities)
}

#[rustfmt::skip]
fn call_vector<T: Wide>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    let values = match function {
        51 => { let [s,a,b,c] = take::<T,4>(args)?; vector::scale(s,[a,b,c]).to_vec() }
        54 => { let a = take::<T,3>(args)?; vec![vector::norm(a)] }
        _ => {
            let [a,b,c,d,e,f] = take::<T,6>(args)?;
            let (a,b) = ([a,b,c],[d,e,f]);
            match function {
                49 => vector::add(a,b).to_vec(),
                50 => vector::sub(a,b).to_vec(),
                52 => vec![vector::dot(a,b)],
                _ => vector::cross(a,b).to_vec(),
            }
        }
    };
    out.extend(values.into_iter().map(Float::to_f64));
    Ok(())
}

// Text uses UTF-8 bytes stored as exact f64 integers; parser results retain f64 precision.
fn tle_text(args: &[f64]) -> Result<String, Fault> {
    let bytes: Result<Vec<u8>, Fault> = args
        .iter()
        .map(|&v| u8::try_from(whole(v)?).map_err(|_| Fault::BadCall("expected a UTF-8 byte")))
        .collect();
    String::from_utf8(bytes?).map_err(|_| Fault::BadCall("expected UTF-8 text"))
}

fn call_tle(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    if function == 57 {
        out.push(f64::from(ricemath_orbit::tle::tle_checksum(&tle_text(
            args,
        )?)));
        return Ok(());
    }
    let Some((&length, bytes)) = args.split_first() else {
        return bad("expected two text lines");
    };
    let n = usize::try_from(whole(length)?).map_err(|_| Fault::BadCall("line too long"))?;
    let Some(a) = bytes.get(..n) else {
        return bad("line too long");
    };
    let Some(b) = bytes.get(n..) else {
        return bad("line too long");
    };
    let value = ricemath_orbit::tle::parse_tle(&tle_text(a)?, &tle_text(b)?);
    let t = value.map_err(|e| Fault::Core(fault_of(&e, &["line1", "line2"])))?;
    out.extend([f64::from(t.satnum), f64::from(t.classification)]);
    out.extend(t.designator.map(f64::from));
    out.extend([
        f64::from(t.epoch_year),
        t.epoch_day,
        t.ndot,
        t.nddot,
        t.bstar,
        f64::from(t.ephemeris_type),
        f64::from(t.element_number),
        t.inclination,
        t.raan,
        t.eccentricity,
        t.arg_perigee,
        t.mean_anomaly,
        t.mean_motion,
        f64::from(t.rev_number),
    ]);
    Ok(())
}

/// Largest number of SGP4 models that the module keeps at once.
const MAX_MODELS: usize = 1024;

std::thread_local! {
    static MODELS: RefCell<Vec<Option<ricemath_orbit::Sgp4>>> = const { RefCell::new(Vec::new()) };
}

// Status codes are those of the C library: kind + 256 * (argument position + 1) for an input.
fn sgp4_fault(e: ricemath_orbit::Sgp4Error, position: i32) -> Fault {
    use ricemath_orbit::Sgp4Error as S;
    let named = |reason| Fault::Sgp4(1 + 256 * (position + 1), reason);
    match e {
        S::EccentricityOutOfRange => named("the eccentricity is out of range"),
        S::NegativeMeanMotion => named("the mean motion must be positive and finite"),
        S::InvalidInput => named("the input must be finite and within range"),
        S::DeepSpaceNotSupported => {
            named("deep-space orbits (period 225 minutes or more) are not supported")
        }
        S::DecayedSatellite => Fault::Sgp4(2, "the satellite has decayed"),
        S::NoConvergence => Fault::Sgp4(3, "the Kepler equation did not converge"),
        _ => Fault::Sgp4(6, "unknown SGP4 error"),
    }
}

fn byte(v: f64) -> Result<u8, Fault> {
    u8::try_from(whole(v)?).or(bad("expected a byte"))
}

fn gravity_of(g: f64) -> Result<ricemath_orbit::GravityConstants, Fault> {
    use ricemath_orbit::GravityConstants;
    match whole(g) {
        Ok(0) => Ok(GravityConstants::Wgs72),
        Ok(1) => Ok(GravityConstants::Wgs84),
        _ => Err(Fault::Sgp4(1 + 256 * 2, "must be 0 (WGS-72) or 1 (WGS-84)")),
    }
}

fn tle_of(v: &[f64]) -> Result<ricemath_orbit::tle::Tle, Fault> {
    let [
        satnum,
        class,
        d @ ..,
        year,
        day,
        ndot,
        ddot,
        bstar,
        eph,
        elnum,
        inc,
        raan,
        ecc,
        argp,
        ma,
        mm,
        rev,
    ] = v
    else {
        return bad("expected a parsed TLE");
    };
    let mut designator = [0_u8; 8];
    for (dest, x) in designator.iter_mut().zip(d) {
        *dest = byte(*x)?;
    }
    Ok(ricemath_orbit::tle::Tle {
        satnum: whole(*satnum)?,
        classification: byte(*class)?,
        designator,
        epoch_year: whole(*year)?,
        epoch_day: *day,
        ndot: *ndot,
        nddot: *ddot,
        bstar: *bstar,
        ephemeris_type: byte(*eph)?,
        element_number: whole(*elnum)?,
        inclination: *inc,
        raan: *raan,
        eccentricity: *ecc,
        arg_perigee: *argp,
        mean_anomaly: *ma,
        mean_motion: *mm,
        rev_number: whole(*rev)?,
    })
}

fn store_model(model: ricemath_orbit::Sgp4, out: &mut Vec<f64>) -> Result<(), Fault> {
    MODELS.with(|cell| {
        let mut models = cell.borrow_mut();
        let slot = match models.iter().position(Option::is_none) {
            Some(i) => i,
            None if models.len() < MAX_MODELS => {
                models.push(None);
                models.len().saturating_sub(1)
            }
            None => return bad("too many SGP4 models; free one with sgp4_free"),
        };
        let Some(place) = models.get_mut(slot) else {
            return bad("too many SGP4 models; free one with sgp4_free");
        };
        *place = Some(model);
        out.push(f64::from(u32::try_from(slot).unwrap_or(0)));
        Ok(())
    })
}

fn handle_of(v: f64) -> Result<usize, Fault> {
    usize::try_from(whole(v)?).or(bad("unknown SGP4 model"))
}

fn sgp4_init_call(args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    let [g, rest @ ..] = args else {
        return bad("expected gravity and two text lines");
    };
    let gravity = gravity_of(*g)?;
    let mut parsed = Vec::new();
    call_tle(58, rest, &mut parsed)?;
    let tle = tle_of(&parsed)?;
    let model = ricemath_orbit::sgp4_init(&tle, gravity).map_err(|e| sgp4_fault(e, 0))?;
    store_model(model, out)
}

// 59 sgp4_init(gravity, len1, line1 bytes, line2 bytes) -> [handle]
// 60 sgp4_propagate(handle, minutes) -> r, v (TEME km, km/s)
// 61 sgp4_free(handle) -> []
fn call_sgp4(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    if function == 59 {
        return sgp4_init_call(args, out);
    }
    if function == 61 {
        let [h] = exact::<1>(args)?;
        let index = handle_of(h)?;
        return MODELS.with(|cell| match cell.borrow_mut().get_mut(index) {
            Some(slot @ Some(_)) => {
                *slot = None;
                Ok(())
            }
            _ => bad("unknown SGP4 model"),
        });
    }
    let [h, minutes] = exact::<2>(args)?;
    let index = handle_of(h)?;
    let found = MODELS.with(|cell| cell.borrow().get(index).copied().flatten());
    let Some(model) = found else {
        return bad("unknown SGP4 model");
    };
    let s = ricemath_orbit::sgp4_propagate(&model, minutes).map_err(|e| sgp4_fault(e, 1))?;
    out.extend(s.r.into_iter().chain(s.v));
    Ok(())
}

struct State {
    args: Vec<f64>,
    result: Vec<f64>,
    error: Box<RmOrbitErrorDetail>,
    reasons: Vec<Vec<u8>>,
}

fn detail(code: i32, reason: &str) -> RmOrbitErrorDetail {
    let mut d = RmOrbitErrorDetail {
        code,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    };
    for (dest, byte) in d.reason.iter_mut().zip(reason.bytes().take(127)) {
        *dest = c_char::from_ne_bytes([byte]);
    }
    d
}

std::thread_local! {
    static STATE: RefCell<State> = RefCell::new(State {
        args: Vec::new(),
        result: Vec::new(),
        error: Box::new(detail(0, "")),
        reasons: Vec::new(),
    });
}

fn fault_detail(fault: Fault) -> RmOrbitErrorDetail {
    match fault {
        Fault::BadCall(reason) => detail(RM_ORBIT_WASM_BAD_CALL, reason),
        Fault::Core(fault) => fault.detail(),
        Fault::Sgp4(code, reason) => detail(code, reason),
        Fault::Named(code, field, reason) => measured::named_detail(code, field, reason),
    }
}

fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    STATE.with(|s| f(&mut s.borrow_mut()))
}

fn address<T>(ptr: *const T) -> u32 {
    u32::try_from(ptr.addr() & 0xFFFF_FFFF).unwrap_or(0)
}

fn run_call<T: Wide>(function: u32) -> i32 {
    with(|s| {
        let outcome = call::<T>(function, &s.args, &mut s.result);
        *s.error = match outcome {
            Ok(()) => detail(0, ""),
            Err(e) => fault_detail(e),
        };
        s.error.code
    })
}

/// Set the argument list to `count` values and return its address; 0 when `count` is too large.
#[unsafe(no_mangle)]
pub extern "C" fn rm_orbit_wasm_args(count: u32) -> u32 {
    with(|s| match usize::try_from(count) {
        Ok(n) if n <= MAX_VALUES => {
            s.args.clear();
            s.args.resize(n, 0.0);
            address(s.args.as_ptr())
        }
        _ => 0,
    })
}

/// Call function `function` with `f64`; return the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_orbit_wasm_call(function: u32) -> i32 {
    run_call::<f64>(function)
}

/// Call function `function` with each float argument rounded to `f32`; return the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_orbit_wasm_call_f32(function: u32) -> i32 {
    run_call::<f32>(function)
}

/// The address of the result list.
#[unsafe(no_mangle)]
pub extern "C" fn rm_orbit_wasm_result_ptr() -> u32 {
    with(|s| address(s.result.as_ptr()))
}

/// The number of values in the result list.
#[unsafe(no_mangle)]
pub extern "C" fn rm_orbit_wasm_result_len() -> u32 {
    with(|s| u32::try_from(s.result.len()).unwrap_or(u32::MAX))
}

/// The address of the detail record of the last call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_orbit_wasm_error_ptr() -> u32 {
    with(|s| address(&raw const *s.error))
}

/// The number of functions.
#[unsafe(no_mangle)]
pub extern "C" fn rm_orbit_wasm_function_count() -> u32 {
<<<<<<< HEAD
    u32::try_from(FUNCTION_NAMES.len() + TEXT_FUNCTION_NAMES.len() + EXTRA_FUNCTION_NAMES.len())
        .unwrap_or(u32::MAX)
=======
    u32::try_from(
        FUNCTION_NAMES.len() + TEXT_FUNCTION_NAMES.len() + THREE_BODY_FUNCTION_NAMES.len(),
    )
    .unwrap_or(u32::MAX)
>>>>>>> origin/dev-001
}

/// The address of the NUL-terminated name of `function`; 0 for an unknown number.
#[unsafe(no_mangle)]
pub extern "C" fn rm_orbit_wasm_function_name(function: u32) -> u32 {
    usize::try_from(function)
        .ok()
        .and_then(|n| {
            FUNCTION_NAMES
                .iter()
                .chain(TEXT_FUNCTION_NAMES.iter())
<<<<<<< HEAD
                .chain(EXTRA_FUNCTION_NAMES.iter())
=======
                .chain(THREE_BODY_FUNCTION_NAMES.iter())
>>>>>>> origin/dev-001
                .nth(n)
        })
        .map_or(0, |name| address(name.as_ptr()))
}

/// The address of the NUL-terminated name of a status code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_orbit_wasm_status_name(status: i32) -> u32 {
    if status == RM_ORBIT_WASM_BAD_CALL {
        return address(c"bad_call".as_ptr());
    }
    address(ricemath_orbit_capi::rm_orbit_error_kind_name(status))
}

/// The address of the NUL-terminated version of the core.
#[unsafe(no_mangle)]
pub extern "C" fn rm_orbit_wasm_version() -> u32 {
    address(ricemath_orbit_capi::rm_orbit_version())
}

#[cfg(test)]
mod tests {
    #[test]
    fn f32_arguments_round_midpoints_to_even() {
        // Given adjacent finite binary32 values, when an argument is at or next
        // to their midpoint, then conversion rounds to nearest, ties to even.
        for exponent in 0_u32..=254 {
            for fraction in [0, 1, 2, 0x003f_ffff, 0x007f_fffe, 0x007f_ffff] {
                let lower = (exponent << 23) | fraction;
                if lower == f32::MAX.to_bits() {
                    continue;
                }
                let upper = lower + 1;
                let midpoint = f64::midpoint(
                    f64::from(f32::from_bits(lower)),
                    f64::from(f32::from_bits(upper)),
                );
                for (input, expected) in [
                    (f64::from(f32::from_bits(lower)), lower),
                    (f64::from_bits(midpoint.to_bits() - 1), lower),
                    (midpoint, if lower & 1 == 0 { lower } else { upper }),
                    (f64::from_bits(midpoint.to_bits() + 1), upper),
                ] {
                    assert_eq!(<f32 as Wide>::arg(input).to_bits(), expected);
                    assert_eq!(<f32 as Wide>::arg(-input).to_bits(), expected | 0x8000_0000);
                }
            }
        }
    }

    #[test]
    fn f32_arguments_preserve_special_values_and_overflow_rounding() {
        // Given signed zeros, tiny values, overflow boundaries and NaNs, when
        // converted, then their binary32 encodings keep the cast behavior.
        let overflow_midpoint = f64::from(f32::MAX) + f64::from_bits(1126_u64 << 52);
        for (input, expected) in [
            (0.0, 0),
            (f64::from_bits(1), 0),
            (f64::MIN_POSITIVE, 0),
            (
                f64::from_bits(overflow_midpoint.to_bits() - 1),
                f32::MAX.to_bits(),
            ),
            (overflow_midpoint, f32::INFINITY.to_bits()),
            (f64::MAX, f32::INFINITY.to_bits()),
            (f64::INFINITY, f32::INFINITY.to_bits()),
            (f64::from_bits(0x7ff0_0000_0000_0001), 0x7fc0_0000),
            (f64::from_bits(0x7ff8_2468_a000_0000), 0x7fc1_2345),
        ] {
            assert_eq!(<f32 as Wide>::arg(input).to_bits(), expected);
            assert_eq!(<f32 as Wide>::arg(-input).to_bits(), expected | 0x8000_0000);
        }
    }
    use super::*;

    const MU: f64 = 398_600.0;

    fn run_args(function: u32, args: &[f64], f32_form: bool) -> (i32, Vec<f64>) {
        assert_ne!(rm_orbit_wasm_args(u32::try_from(args.len()).unwrap()), 0);
        with(|s| s.args.copy_from_slice(args));
        let status = if f32_form {
            rm_orbit_wasm_call_f32(function)
        } else {
            rm_orbit_wasm_call(function)
        };
        (status, with(|s| s.result.clone()))
    }

    // Each case: function number, arguments, the core called directly.
    fn cases<T: Wide>() -> Vec<(u32, Vec<f64>, Vec<f64>)> {
        let mut all = cases_low::<T>();
        all.extend(cases_high::<T>());
        all
    }

    fn cases_low<T: Wide>() -> Vec<(u32, Vec<f64>, Vec<f64>)> {
        let x = T::arg;
        let one = |r: Result<T, Error>| vec![r.unwrap().to_f64()];
        let h = maneuver::hohmann(x(7000.0), x(42000.0), x(MU)).unwrap();
        let six = vec![7000.0, 0.01, 0.9, MU, 1.08e-3, 6378.0];
        let [a, e, i, mu, jj, req] = [0, 1, 2, 3, 4, 5].map(|k| x(six[k]));
        let r = j2::j2_rates(a, e, i, mu, jj, req).unwrap();
        vec![
            (
                0,
                vec![0.5, 0.3],
                one(anomaly::true_from_eccentric(x(0.5), x(0.3))),
            ),
            (
                1,
                vec![0.5, 0.3],
                one(anomaly::eccentric_from_true(x(0.5), x(0.3))),
            ),
            (
                2,
                vec![0.5, 0.3],
                one(anomaly::mean_from_eccentric(x(0.5), x(0.3))),
            ),
            (
                3,
                vec![0.5, 1.5],
                one(anomaly::true_from_hyperbolic(x(0.5), x(1.5))),
            ),
            (
                4,
                vec![0.5, 1.5],
                one(anomaly::hyperbolic_from_true(x(0.5), x(1.5))),
            ),
            (
                5,
                vec![0.5, 1.5],
                one(anomaly::mean_from_hyperbolic(x(0.5), x(1.5))),
            ),
            (
                6,
                vec![0.5, 0.3],
                one(kepler::eccentric_from_mean(x(0.5), x(0.3))),
            ),
            (
                7,
                vec![0.5, 1.5],
                one(kepler::hyperbolic_from_mean(x(0.5), x(1.5))),
            ),
            (8, vec![0.5], one(kepler::true_from_parabolic_mean(x(0.5)))),
            (9, vec![0.5], one(kepler::parabolic_mean_from_true(x(0.5)))),
            (
                10,
                vec![0.5, 0.3],
                one(kepler::true_from_mean(x(0.5), x(0.3))),
            ),
            (11, vec![0.5], one(stumpff::stumpff_c2(x(0.5)))),
            (12, vec![0.5], one(stumpff::stumpff_c3(x(0.5)))),
            (
                20,
                six.clone(),
                [r.raan_dot, r.argp_dot, r.mean_anomaly_dot]
                    .map(Float::to_f64)
                    .to_vec(),
            ),
            (
                21,
                vec![7000.0, 42000.0, MU],
                [h.dv1, h.dv2, h.tof].map(Float::to_f64).to_vec(),
            ),
        ]
    }

    fn cases_high<T: Wide>() -> Vec<(u32, Vec<f64>, Vec<f64>)> {
        let x = T::arg;
        let one = |r: Result<T, Error>| vec![r.unwrap().to_f64()];
        let six = vec![7000.0, 0.01, 0.9, MU, 1.08e-3, 6378.0];
        let sun = vec![0.01, 1.7, 1.99e-7, MU, 1.08e-3, 6378.0];
        let [a, e, i, mu, jj, req] = [0, 1, 2, 3, 4, 5].map(|k| x(six[k]));
        let b = maneuver::bielliptic(x(7000.0), x(90000.0), x(42000.0), x(MU)).unwrap();
        let ph = maneuver::phasing(x(7000.0), x(0.5), 2, x(MU)).unwrap();
        let incl = vec![7000.0, 0.01, 1.99e-7, MU, 1.08e-3, 6378.0];
        let [sa, si, sr] = [x(sun[0]), x(sun[1]), x(sun[2])];
        vec![
            (
                22,
                vec![7000.0, 90000.0, 42000.0, MU],
                [b.dv1, b.dv2, b.dv3, b.tof].map(Float::to_f64).to_vec(),
            ),
            (
                23,
                vec![7.5, 0.1],
                one(maneuver::plane_change(x(7.5), x(0.1))),
            ),
            (
                24,
                vec![7.5, 3.0, 0.1],
                one(maneuver::combined_plane_change(x(7.5), x(3.0), x(0.1))),
            ),
            (
                26,
                incl,
                one(j2::sun_synchronous_inclination(a, e, sr, mu, jj, req)),
            ),
            (37, six.clone(), one(j2::nodal_period(a, e, i, mu, jj, req))),
            (
                38,
                six.clone(),
                one(j2::apsidal_period(a, e, i, mu, jj, req)),
            ),
            (
                39,
                sun,
                one(j2::sun_synchronous_semi_major_axis(sa, si, sr, mu, jj, req)),
            ),
            (
                40,
                vec![7000.0, 0.1, 0.0, 1.0, MU],
                one(kepler::time_of_flight(
                    x(7000.0),
                    x(0.1),
                    x(0.0),
                    x(1.0),
                    mu,
                )),
            ),
            (
                41,
                vec![7000.0, 0.1, 0.1, 100.0, MU],
                one(kepler::true_at_time(
                    x(7000.0),
                    x(0.1),
                    x(0.1),
                    x(100.0),
                    mu,
                )),
            ),
            (
                45,
                vec![7000.0, 2.0, MU],
                one(maneuver::departure_delta_v(x(7000.0), x(2.0), mu)),
            ),
            (
                46,
                vec![7000.0, 0.5, 2.0, MU],
                [ph.dv1, ph.dv2, ph.tof].map(Float::to_f64).to_vec(),
            ),
            (
                47,
                vec![7000.0, 42000.0, MU],
                one(maneuver::rendezvous_phase_angle(x(7000.0), x(42000.0), mu)),
            ),
        ]
    }

    #[rustfmt::skip]
    fn remaining_cases<T: Wide>() -> Vec<(u32, Vec<f64>, Vec<f64>)> {
        use ricemath_orbit::{Classical, Direction, Equinoctial, State, classical, equinoctial, lambert, lambert_izzo, propagate, vector};
        let x = T::arg;
        let c = Classical { p: x(1.3), e: x(0.2), i: x(0.4), raan: x(0.3), argp: x(0.6), nu: x(0.7) };
        let q = Equinoctial { p: x(1.3), f: x(0.1), g: x(0.2), h: x(0.3), k: x(0.4), l: x(0.7) };
        let state = State { r: [x(1.1), x(0.2), x(0.3)], v: [x(-0.1), x(0.8), x(0.2)] };
        let d = classical::Delaunay { big_l: x(1.3), big_g: x(1.1), big_h: x(0.7), l: x(0.4), g: x(0.2), h: x(0.3) };
        let cs = |v: Classical<T>| [v.p, v.e, v.i, v.raan, v.argp, v.nu];
        let qs = |v: Equinoctial<T>| [v.p, v.f, v.g, v.h, v.k, v.l];
        let ss = |v: State<T>| { let [a,b,c] = v.r; let [d,e,f] = v.v; [a,b,c,d,e,f] };
        let ds = |v: classical::Delaunay<T>| [v.big_l,v.big_g,v.big_h,v.l,v.g,v.h];
        let ls = |v: Lambert<T>| { let [a,b,c] = v.v1; let [d,e,f] = v.v2; [a,b,c,d,e,f] };
        let mut all = Vec::new();
        macro_rules! case {
            ($n:expr, $args:expr, $want:expr) => {
                all.push(($n, $args.to_vec(), $want.map(Float::to_f64).to_vec()));
            };
        }
        let ca = cs(c).map(Float::to_f64);
        let qa = qs(q).map(Float::to_f64);
        let sa = ss(state).map(Float::to_f64);
        let da = ds(d).map(Float::to_f64);
        let tail = |a: [f64; 6], t: &[f64]| { let mut v = a.to_vec(); v.extend(t); v };
        case!(13, tail(ca, &[1.0]), ss(classical::classical_to_state(c, x(1.0)).unwrap()));
        case!(14, tail(sa, &[1.0]), cs(classical::state_to_classical(state, x(1.0)).unwrap()));
        case!(15, tail(qa, &[1.0]), ss(equinoctial::equinoctial_to_state(q, x(1.0)).unwrap()));
        case!(16, tail(sa, &[1.0]), qs(equinoctial::state_to_equinoctial(state, x(1.0)).unwrap()));
        case!(17, ca, qs(equinoctial::classical_to_equinoctial(c).unwrap()));
        case!(18, qa, cs(equinoctial::equinoctial_to_classical(q).unwrap()));
        case!(19, tail(sa, &[0.3, 1.0]), ss(propagate(state, x(0.3), x(1.0)).unwrap()));
        case!(25, [1.1, 0.2, 0.8, 0.3, 1.0], [propagate::universal_anomaly(x(1.1),x(0.2),x(0.8),x(0.3),x(1.0)).unwrap()]);
        case!(28, tail(ca, &[1.0]), ds(classical::classical_to_delaunay(c, x(1.0)).unwrap()));
        case!(29, tail(da, &[1.0]), cs(classical::delaunay_to_classical(d, x(1.0)).unwrap()));
        case!(30, [0.2,0.7], [classical::flight_path_angle(x(0.2),x(0.7)).unwrap()]);
        case!(31, [1.3,0.2,0.7], [classical::radius_at_true(x(1.3),x(0.2),x(0.7)).unwrap()]);
        case!(32, [1.3,0.2,0.7,1.0], [classical::speed_at_true(x(1.3),x(0.2),x(0.7),x(1.0)).unwrap()]);
        case!(33, [1.3,0.2,1.3], [classical::true_at_radius(x(1.3),x(0.2),x(1.3)).unwrap()]);
        case!(34, [0.1,0.2,0.7], [equinoctial::mean_longitude_from_true(x(0.1),x(0.2),x(0.7)).unwrap()]);
        case!(35, [0.1,0.2,0.7], [equinoctial::eccentric_longitude_from_mean(x(0.1),x(0.2),x(0.7)).unwrap()]);
        case!(36, [0.1,0.2,0.7], [equinoctial::true_longitude_from_mean(x(0.1),x(0.2),x(0.7)).unwrap()]);
        let a = [x(1.1),x(0.2),x(0.3)];
        let b = [x(-0.2),x(1.2),x(0.4)];
        let ab = [1.1,0.2,0.3,-0.2,1.2,0.4];
        for (flag, direction) in [(0.0,Direction::Prograde),(1.0,Direction::Retrograde)] {
            case!(27, tail(ab, &[2.0,1.0,flag]), ls(lambert(a,b,x(2.0),x(1.0),direction).unwrap()));
            for right in [false,true] {
                let branch = if right {1.0} else {0.0};
                case!(42, tail(ab, &[10.0,1.0,flag,1.0,branch]), ls(lambert::lambert_multi(a,b,x(10.0),x(1.0),direction,1,right).unwrap()));
            }
            case!(55, tail(ab, &[2.0,1.0,flag]), ls(lambert_izzo::lambert_izzo(a,b,x(2.0),x(1.0),direction).unwrap()));
            for right in [false,true] {
                let branch = if right {1.0} else {0.0};
                case!(56, tail(ab, &[10.0,1.0,flag,1.0,branch]), ls(lambert_izzo::lambert_izzo_multi(a,b,x(10.0),x(1.0),direction,1,right).unwrap()));
            }
            let (axis,time) = lambert::lambert_min_energy(a,b,x(1.0),direction).unwrap();
            case!(43, tail(ab, &[1.0,flag]), [axis,time]);
            case!(44, tail(ab, &[1.0,flag]), [lambert::lambert_parabolic_time(a,b,x(1.0),direction).unwrap()]);
        }
        case!(48, tail(ca, &[0.3,1.0,0.001,0.5]), cs(propagate::propagate_j2_secular(c,x(0.3),x(1.0),x(0.001),x(0.5)).unwrap()));
        case!(49, ab, vector::add(a,b));
        case!(50, ab, vector::sub(a,b));
        case!(51, [0.7,1.1,0.2,0.3], vector::scale(x(0.7),a));
        case!(52, ab, [vector::dot(a,b)]);
        case!(53, ab, vector::cross(a,b));
        case!(54, [1.1,0.2,0.3], [vector::norm(a)]);
        all
    }

    #[test]
    fn remaining_functions_give_core_bits_and_reject_wrong_counts() {
        for (f32_form, cases) in [
            (false, remaining_cases::<f64>()),
            (true, remaining_cases::<f32>()),
        ] {
            for (n, args, want) in cases {
                let (status, got) = run_args(n, &args, f32_form);
                assert_eq!(status, 0, "function {n}, f32 {f32_form}");
                same_bits(&want, &got);
                for bad_args in [&args[..args.len() - 1], &[args.as_slice(), &[0.0]].concat()] {
                    let (status, got) = run_args(n, bad_args, f32_form);
                    assert_eq!(status, 100);
                    assert_eq!(got, Vec::<f64>::new());
                }
            }
        }
    }

    #[test]
    fn remaining_core_errors_preserve_c_details() {
        // Vector operations are infallible and have no core error to replay.
        for f32_form in [false, true] {
            for (n, args, code, field) in [
                (13, vec![-1.0, 0.2, 0.4, 0.3, 0.6, 0.7, 1.0], 257, "p"),
                (15, vec![-1.0, 0.1, 0.2, 0.3, 0.4, 0.7, 1.0], 257, "p"),
                (25, vec![-1.0, 0.2, 0.8, 0.3, 1.0], 257, "r0"),
                (
                    27,
                    vec![1.1, 0.2, 0.3, -0.2, 1.2, 0.4, -1.0, 1.0, 0.0],
                    769,
                    "tof",
                ),
            ] {
                let (status, got) = run_args(n, &args, f32_form);
                assert_eq!(status, code);
                assert_eq!(got, Vec::<f64>::new());
                let d = with(|s| *s.error);
                let text: Vec<u8> = d
                    .field
                    .iter()
                    .take_while(|c| **c != 0)
                    .map(|c| c.to_ne_bytes()[0])
                    .collect();
                assert_eq!(text, field.as_bytes());
            }
        }
    }

    fn same_bits(want: &[f64], got: &[f64]) {
        assert_eq!(want.len(), got.len());
        assert!(
            want.iter()
                .zip(got)
                .all(|(w, g)| w.to_bits() == g.to_bits())
        );
    }

    #[test]
    fn row_functions_give_core_bits() {
        for (n, args, want) in cases::<f64>() {
            let (status, got) = run_args(n, &args, false);
            assert_eq!(status, 0, "f64 function {n}");
            same_bits(&want, &got);
        }
        for (n, args, want) in cases::<f32>() {
            let (status, got) = run_args(n, &args, true);
            assert_eq!(status, 0, "f32 function {n}");
            same_bits(&want, &got);
        }
    }

    #[test]
    fn core_error_gives_c_code_and_field() {
        let cases = [
            (0, vec![0.5, 1.0], 513, "e"),
            (23, vec![f64::NAN, 0.1], 257, "v"),
            (11, vec![f64::NAN], 257, "psi"),
        ];
        for (n, args, code, field) in cases {
            let (status, got) = run_args(n, &args, false);
            assert_eq!(status, code);
            assert_eq!(got, Vec::<f64>::new());
            let d = with(|s| *s.error);
            let text: Vec<u8> = d
                .field
                .iter()
                .take_while(|c| **c != 0)
                .map(|c| c.to_ne_bytes()[0])
                .collect();
            assert_eq!(text, field.as_bytes());
        }
        assert_eq!(run_args(21, &[-1.0, 2.0, 3.0], true).0, 257);
    }

    #[test]
    fn bad_call_gives_100_and_empty_result() {
        let bad_calls = [
            (0, vec![0.5]),
            (0, vec![0.5, 0.3, 0.1]),
            (99, vec![]),
            (13, vec![0.0]),
            (46, vec![7000.0, 0.5, 1.5, MU]),
        ];
        for (n, args) in bad_calls {
            let (status, got) = run_args(n, &args, false);
            assert_eq!(status, RM_ORBIT_WASM_BAD_CALL);
            assert_eq!(got, Vec::<f64>::new());
            assert_eq!(rm_orbit_wasm_result_len(), 0);
        }
        let mut out = vec![1.0];
        assert!(call::<f64>(0, &vec![0.0; MAX_VALUES + 1], &mut out).is_err());
        assert_eq!(out, Vec::<f64>::new());
        assert_eq!(rm_orbit_wasm_args(u32::MAX), 0);
    }

    #[test]
    fn function_names_match_the_c_exports() {
        let source = include_str!("../../capi/src/lib.rs");
        let starts = ["one!(", "two!(", "many!(", "structured!("];
        let exports = source
            .lines()
            .filter(|l| starts.iter().any(|p| l.starts_with(p)))
            // Relative-motion and low-thrust exports are not in the wasm table yet.
            .filter(|l| {
                !l.contains("ricemath_orbit::relative::")
                    && !l.contains("ricemath_orbit::low_thrust::")
            })
            // The WebAssembly module does not offer the three-body and covariance functions.
            .filter(|l| !l.contains("::three_body::") && !l.contains("::covariance::"))
            .count()
            + source
                .lines()
                .filter(|l| l.starts_with("lambert_export!(") && l.contains("f64"))
                .count();
        assert_eq!(exports, 43);
        assert_eq!(exports + 14, FUNCTION_NAMES.len());
<<<<<<< HEAD
        assert_eq!(rm_orbit_wasm_function_count(), 73);
        assert_ne!(rm_orbit_wasm_function_name(56), 0);
        assert_ne!(rm_orbit_wasm_function_name(61), 0);
        assert_ne!(rm_orbit_wasm_function_name(72), 0);
        assert_eq!(rm_orbit_wasm_function_name(73), 0);
=======
        assert_eq!(rm_orbit_wasm_function_count(), 74);
        assert_ne!(rm_orbit_wasm_function_name(56), 0);
        assert_ne!(rm_orbit_wasm_function_name(61), 0);
        assert_ne!(rm_orbit_wasm_function_name(73), 0);
        assert_eq!(rm_orbit_wasm_function_name(74), 0);
>>>>>>> origin/dev-001
        assert_eq!(FUNCTION_NAMES[21].to_str().unwrap(), "hohmann");
    }
}
