//! A WebAssembly module with a plain C ABI over `ricemath-orbit`; it has no import.
//!
//! The host writes the argument list, calls one numbered export, then reads the result list.
//! Argument and result lists hold `f64`; the f32 form rounds each float argument to `f32`.
//! Status 0 is success, a C status code is a core error, and 100 is a bad call.
use core::cell::RefCell;
use core::ffi::{CStr, c_char};
use ricemath_orbit::{Error, Float, anomaly, j2, kepler, maneuver, stumpff};
use ricemath_orbit_capi::{Fault as CFault, RmOrbitErrorDetail, fault_of};

/// Status of a call with a wrong argument count, an unknown function number or a list too long.
pub const RM_ORBIT_WASM_BAD_CALL: i32 = 100;
/// The most values in one list.
pub const MAX_VALUES: usize = 16_777_216;

/// The function names; the index is the function number.
#[rustfmt::skip]
pub const FUNCTION_NAMES: [&CStr; 55] = [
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
];

/// A failed call.
#[derive(Clone, Copy, Debug)]
pub enum Fault {
    /// A wrong argument count, an unknown or not yet added function number, or a list too long.
    BadCall(&'static str),
    /// An error of the core, with the C status code and detail.
    Core(CFault),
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
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the f32 form rounds each argument"
    )]
    fn arg(x: f64) -> Self {
        x as f32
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
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "range checked"
        )]
        return Ok(x as u32);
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
        _ if usize::try_from(function).is_ok_and(|n| n < FUNCTION_NAMES.len()) => {
            bad("the function is not added yet")
        }
        _ => bad("unknown function number"),
    }
}

struct State {
    args: Vec<f64>,
    result: Vec<f64>,
    error: Box<RmOrbitErrorDetail>,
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
    });
}

fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    STATE.with(|s| f(&mut s.borrow_mut()))
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "a WebAssembly address has 32 bits"
)]
fn address<T>(ptr: *const T) -> u32 {
    ptr as usize as u32
}

fn run_call<T: Wide>(function: u32) -> i32 {
    with(|s| {
        let outcome = call::<T>(function, &s.args, &mut s.result);
        *s.error = match outcome {
            Ok(()) => detail(0, ""),
            Err(Fault::BadCall(reason)) => detail(RM_ORBIT_WASM_BAD_CALL, reason),
            Err(Fault::Core(fault)) => fault.detail(),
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
    u32::try_from(FUNCTION_NAMES.len()).unwrap_or(u32::MAX)
}

/// The address of the NUL-terminated name of `function`; 0 for an unknown number.
#[unsafe(no_mangle)]
pub extern "C" fn rm_orbit_wasm_function_name(function: u32) -> u32 {
    usize::try_from(function)
        .ok()
        .and_then(|n| FUNCTION_NAMES.get(n))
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
            .count()
            + source
                .lines()
                .filter(|l| l.starts_with("lambert_export!(") && l.contains("f64"))
                .count();
        assert_eq!(exports, 28);
        assert_eq!(exports + 27, FUNCTION_NAMES.len());
        assert_eq!(rm_orbit_wasm_function_count(), 55);
        assert_ne!(rm_orbit_wasm_function_name(54), 0);
        assert_eq!(rm_orbit_wasm_function_name(55), 0);
        assert_eq!(FUNCTION_NAMES[21].to_str().unwrap(), "hohmann");
    }
}
