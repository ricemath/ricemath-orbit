//! The public functions of the ctypes package with the same names, parameters and f64/f32 forms;
//! each releases the GIL (`Python::detach`) and raises the ctypes class for the C status.

use core::convert::identity as tried;
use core::panic::AssertUnwindSafe;

use pyo3::buffer::{Element, PyBuffer};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyInt, PyTuple};
use ricemath_orbit::lambert_izzo::{lambert_izzo as core_izzo, lambert_izzo_multi as core_multi};
use ricemath_orbit::{BiElliptic, Classical, Equinoctial, Error, Hohmann, J2Rates, State};
use ricemath_orbit::{Direction, Float, Lambert};
use ricemath_orbit::{anomaly as an, classical as cl, equinoctial as eq, j2 as jt, kepler as kp};
use ricemath_orbit::{
    low_thrust as lt, maneuver as mv, relative as rel, stumpff as st, vector as vc,
};

use super::{MODULE, PANIC, status_error};

/// The field table of a C call: each of the space-separated `names` at position 0, then `rest`.
fn fields(names: &'static str, rest: &[(&'static str, i32)]) -> Vec<(&'static str, i32)> {
    let names = names.split_whitespace().map(|name| (name, 0));
    names.chain(rest.iter().copied()).collect()
}

/// Run `call` without the GIL; map a core error or a panic to the status of `mapped_fault`.
fn run<T: Send>(
    py: Python<'_>,
    table: &[(&str, i32)],
    call: impl FnOnce() -> Result<T, Error> + Send,
) -> PyResult<T> {
    let outcome = py.detach(|| std::panic::catch_unwind(AssertUnwindSafe(call)));
    let (status, name, reason) = match outcome {
        Ok(Ok(value)) => return Ok(value),
        Ok(Err(Error::InvalidInput { name, reason })) => {
            let position = table.iter().find_map(|(f, k)| (*f == name).then_some(*k));
            (1 + position.map_or(0, |k| 256 * (k + 1)), name, reason)
        }
        Ok(Err(Error::NoValue { reason })) => (2, "", reason),
        Ok(Err(Error::NoConvergence { reason })) => (3, "", reason),
        Ok(Err(_)) => (super::UNKNOWN, "", ""),
        Err(_) => (PANIC, "", "the library had an internal error"),
    };
    Err(status_error(py, status, name, reason))
}

/// A float type of the f64 and f32 forms; `read` rounds a Python float as ctypes does.
trait Real: Element + Copy + Into<f64> + Send {
    /// Read a Python float as this C type.
    fn read(value: &Bound<'_, PyAny>) -> PyResult<Self>;
}

/// `Real` for each float type, with `extract`.
macro_rules! real {
    ($($t:ty)+) => {$(impl Real for $t {
        fn read(value: &Bound<'_, PyAny>) -> PyResult<Self> { value.extract() }
    })+};
}
real!(f64 f32);

/// `N` numbers: a C-contiguous buffer of `T` through the buffer protocol, else each item through
/// `float` as the ctypes layer reads it; another count raises the ctypes `ValueError`.
fn vector<T: Real, const N: usize>(value: &Bound<'_, PyAny>) -> PyResult<[T; N]> {
    let py = value.py();
    let items: Vec<T> = match PyBuffer::<T>::get(value) {
        Ok(buffer) if buffer.is_c_contiguous() => buffer.to_vec(py)?,
        _ => {
            let float = py.import("builtins")?.getattr("float")?;
            let read = |item: PyResult<_>| T::read(&float.call1((item?,))?);
            value.try_iter()?.map(read).collect::<PyResult<_>>()?
        }
    };
    let message = || format!("expected {N} numbers, got {}", items.len());
    <[T; N]>::try_from(items.as_slice()).map_err(|_| PyValueError::new_err(message()))
}

/// The `direction` check of the C library.
fn direction_of(code: i32) -> Result<Direction, Error> {
    match code {
        0 => Ok(Direction::Prograde),
        1 => Ok(Direction::Retrograde),
        _ => Err(Error::InvalidInput {
            name: "direction",
            reason: "must be 0 (prograde) or 1 (retrograde)",
        }),
    }
}

/// `lambert_izzo` with the integer direction of the C library.
fn izzo<T: Float>(
    r1: [T; 3],
    r2: [T; 3],
    tof: T,
    mu: T,
    direction: i32,
) -> Result<Lambert<T>, Error> {
    core_izzo(r1, r2, tof, mu, direction_of(direction)?)
}

/// `lambert_izzo_multi` with the integer direction and branch of the C library.
fn izzo_multi<T: Float>(
    r1: [T; 3],
    r2: [T; 3],
    tof: T,
    mu: T,
    direction: i32,
    revs: u32,
    right_branch: i32,
) -> Result<Lambert<T>, Error> {
    let direction = direction_of(direction)?;
    let right = match right_branch {
        0 => false,
        1 => true,
        _ => {
            return Err(Error::InvalidInput {
                name: "right_branch",
                reason: "must be 0 (left) or 1 (right)",
            });
        }
    };
    core_multi(r1, r2, tof, mu, direction, revs, right)
}

impl<T: Real> Out for Lambert<T> {
    fn out(self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        let ([a, b, c], [d, e, f]) = (self.v1, self.v2);
        [a, b, c, d, e, f].out(py)
    }
}

/// `cw_propagate` with the state of the C library.
fn relative_propagate<T: Float>(state: State<T>, n: T, t: T) -> Result<State<T>, Error> {
    rel::cw_propagate(state.r, state.v, n, t).map(|(r, v)| State { r, v })
}

/// `cw_two_impulse` with the state of the C library: the first burn in `v1`, the second in `v2`.
fn relative_two_impulse<T: Float>(state: State<T>, n: T, tof: T) -> Result<Lambert<T>, Error> {
    rel::cw_two_impulse(state.r, state.v, n, tof).map(|(v1, v2)| Lambert { v1, v2 })
}

/// `cw_state_transition` as 36 numbers, row by row.
fn relative_transition<T: Float>(n: T, t: T) -> Result<[T; 36], Error> {
    let matrix = rel::cw_state_transition(n, t)?;
    let mut flat = [n - n; 36];
    for (slot, value) in flat.iter_mut().zip(matrix.iter().flatten()) {
        *slot = *value;
    }
    Ok(flat)
}

/// The `revs` check of the ctypes layer: an `int` in `uint32_t` range.
fn revs_of(revs: &Bound<'_, PyAny>) -> PyResult<u32> {
    let int = revs.is_instance_of::<PyInt>();
    let value = int.then(|| revs.extract().ok()).flatten();
    value.ok_or_else(|| PyValueError::new_err("revs must be an integer in uint32_t range"))
}

/// The `days` check of the ctypes layer: an `int` in `uint32_t` range.
fn days_of(days: &Bound<'_, PyAny>) -> PyResult<u32> {
    let int = days.is_instance_of::<PyInt>();
    let value = int.then(|| days.extract().ok()).flatten();
    value.ok_or_else(|| PyValueError::new_err("days must be an integer in uint32_t range"))
}

/// A core result as the Python value of the ctypes layer: a float, a tuple or a dataclass.
trait Out {
    /// Convert to the Python value.
    fn out(self, py: Python<'_>) -> PyResult<Py<PyAny>>;
}

impl<T: Real> Out for T {
    fn out(self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        Ok(self.into().into_pyobject(py)?.into_any().unbind())
    }
}

impl<T: Real, const N: usize> Out for [T; N] {
    fn out(self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        let items = PyTuple::new(py, self.map(Into::<f64>::into))?;
        Ok(items.into_any().unbind())
    }
}

/// A C structure as its six numbers in field order (`build`, `flatten` of the ctypes layer).
trait Packed<T: Real> {
    /// Make the value from the numbers in field order.
    fn unpack(x: [T; 6]) -> Self;
}

/// `Packed` and `Out` (the `flatten` tuple) for each structure, by its six field expressions.
macro_rules! packed {
    ($($class:ident { $($field:ident $(: $get:expr)?),+ } [$($x:ident)+];)+) => {$(
        impl<T: Real> Packed<T> for $class<T> {
            fn unpack([$($x),+]: [T; 6]) -> Self { Self { $($field $(: $get)?),+ } }
        }
        impl<T: Real> Out for $class<T> {
            fn out(self, py: Python<'_>) -> PyResult<Py<PyAny>> {
                let $class { $($field),+ } = self;
                packed!(@flat $class $($field)+).out(py)
            }
        }
    )+};
    (@flat State $r:ident $v:ident) => { [$r[0], $r[1], $r[2], $v[0], $v[1], $v[2]] };
    (@flat $class:ident $($field:ident)+) => { [$($field),+] };
}
packed! {
    State { r: [a, b, c], v: [d, e, f] } [a b c d e f];
    Classical { p, e, i, raan, argp, nu } [p e i raan argp nu];
    Equinoctial { p, f, g, h, k, l } [p f g h k l];
}

/// The frozen result dataclasses: `Out` for each, and the class and field names for `register`.
macro_rules! results {
    ($($class:ident: $($field:ident)+;)+) => {
        $(impl<T: Real> Out for $class<T> {
            fn out(self, py: Python<'_>) -> PyResult<Py<PyAny>> {
                let class = py.import(MODULE)?.getattr(stringify!($class))?;
                Ok(class.call1(PyTuple::new(py, [$(Into::<f64>::into(self.$field)),+])?)?.unbind())
            }
        })+
        /// The class name and the field names of each result dataclass.
        const RESULTS: &[(&str, &[&str])] = &[$((stringify!($class), &[$(stringify!($field)),+])),+];
    };
}
results! { Hohmann: dv1 dv2 tof; BiElliptic: dv1 dv2 dv3 tof; J2Rates: raan_dot argp_dot mean_anomaly_dot; }

/// The Python parameter type and the core value of an argument kind (`num`, `vec`, `pack`, `revs`).
#[rustfmt::skip]
macro_rules! arg {
    (type num, $t:ident) => { $t };
    (type int, $t:ident) => { i32 };
    (int, $t:ident, $a:ident) => { $a };
    (type $kind:ident, $t:ident) => { &Bound<'_, PyAny> };
    (num, $t:ident, $a:ident) => { $a };
    (vec, $t:ident, $a:ident) => { vector::<$t, 3>($a)? };
    (pack, $t:ident, $a:ident) => { Packed::unpack(vector::<$t, 6>($a)?) };
    (revs, $t:ident, $a:ident) => { revs_of($a)? };
    (days, $t:ident, $a:ident) => { days_of($a)? };
}

/// Each row: `Ok` (cannot fail) or `tried`, f64 name, f32 name, core path, the arguments in C
/// order, then an optional `@` field table (default: each argument at its index).
macro_rules! functions {
    ($($wrap:ident $f64:ident $f32:ident $core:path => ($($arg:ident $kind:ident),+) $(@ $table:expr)?;)+) => {
        $(
            functions!(@one $wrap $f64 f64 $core => ($($arg $kind),+) $($table)?);
            functions!(@one $wrap $f32 f32 $core => ($($arg $kind),+) $($table)?);
        )+
        /// Add the public functions to the module.
        fn add_functions(m: &Bound<'_, PyModule>) -> PyResult<()> {
            $(m.add_function(wrap_pyfunction!($f64, m)?)?; m.add_function(wrap_pyfunction!($f32, m)?)?;)+
            Ok(())
        }
    };
    (@one $wrap:ident $name:ident $t:ident $core:path => ($($arg:ident $kind:ident),+)) => {
        functions!(@one $wrap $name $t $core => ($($arg $kind),+) (0..).zip([$(stringify!($arg)),+]).map(|(k, f)| (f, k)).collect());
    };
    (@one $wrap:ident $name:ident $t:ident $core:path => ($($arg:ident $kind:ident),+) $table:expr) => {
        #[doc = concat!("Compute `", stringify!($name), "`; raises `OrbitError` on C failure.")]
        #[pyfunction]
        fn $name(py: Python<'_>, $($arg: arg!(type $kind, $t)),+) -> PyResult<Py<PyAny>> {
            $(let $arg = arg!($kind, $t, $arg);)+
            let table: Vec<(&str, i32)> = $table;
            run(py, &table, move || $wrap($core($($arg),+)))?.out(py)
        }
    };
}

functions! {
    tried true_from_eccentric true_from_eccentric_f32 an::true_from_eccentric => (eccentric_anomaly num, e num);
    tried eccentric_from_true eccentric_from_true_f32 an::eccentric_from_true => (true_anomaly num, e num);
    tried mean_from_eccentric mean_from_eccentric_f32 an::mean_from_eccentric => (eccentric_anomaly num, e num);
    tried true_from_hyperbolic true_from_hyperbolic_f32 an::true_from_hyperbolic => (hyperbolic_anomaly num, e num);
    tried hyperbolic_from_true hyperbolic_from_true_f32 an::hyperbolic_from_true => (true_anomaly num, e num);
    tried mean_from_hyperbolic mean_from_hyperbolic_f32 an::mean_from_hyperbolic => (hyperbolic_anomaly num, e num);
    tried eccentric_from_mean eccentric_from_mean_f32 kp::eccentric_from_mean => (mean_anomaly num, e num);
    tried hyperbolic_from_mean hyperbolic_from_mean_f32 kp::hyperbolic_from_mean => (mean_anomaly num, e num);
    tried true_from_parabolic_mean true_from_parabolic_mean_f32 kp::true_from_parabolic_mean => (mean_anomaly num);
    tried parabolic_mean_from_true parabolic_mean_from_true_f32 kp::parabolic_mean_from_true => (true_anomaly num);
    tried true_from_mean true_from_mean_f32 kp::true_from_mean => (mean_anomaly num, e num);
    tried stumpff_c2 stumpff_c2_f32 st::stumpff_c2 => (psi num);
    tried stumpff_c3 stumpff_c3_f32 st::stumpff_c3 => (psi num);
    tried plane_change plane_change_f32 ricemath_orbit::plane_change => (v num, angle num);
    tried combined_plane_change combined_plane_change_f32 ricemath_orbit::combined_plane_change => (v1 num, v2 num, angle num);
    tried sun_synchronous_inclination sun_synchronous_inclination_f32 ricemath_orbit::sun_synchronous_inclination => (a num, e num, raan_dot num, mu num, j2 num, r_eq num);
    tried nodal_period nodal_period_f32 jt::nodal_period => (a num, e num, i num, mu num, j2 num, r_eq num);
    tried apsidal_period apsidal_period_f32 jt::apsidal_period => (a num, e num, i num, mu num, j2 num, r_eq num);
    tried sun_synchronous_semi_major_axis sun_synchronous_semi_major_axis_f32 jt::sun_synchronous_semi_major_axis => (e num, i num, raan_dot num, mu num, j2 num, r_eq num);
    tried time_of_flight time_of_flight_f32 kp::time_of_flight => (p num, e num, nu1 num, nu2 num, mu num);
    tried true_at_time true_at_time_f32 kp::true_at_time => (p num, e num, nu0 num, dt num, mu num);
    tried departure_delta_v departure_delta_v_f32 mv::departure_delta_v => (r num, v_inf num, mu num);
    tried rendezvous_phase_angle rendezvous_phase_angle_f32 mv::rendezvous_phase_angle => (r1 num, r2 num, mu num);
    tried flight_path_angle flight_path_angle_f32 cl::flight_path_angle => (e num, nu num);
    tried radius_at_true radius_at_true_f32 cl::radius_at_true => (p num, e num, nu num);
    tried speed_at_true speed_at_true_f32 cl::speed_at_true => (p num, e num, nu num, mu num);
    tried true_at_radius true_at_radius_f32 cl::true_at_radius => (p num, e num, r num);
    tried mean_longitude_from_true mean_longitude_from_true_f32 eq::mean_longitude_from_true => (f num, g num, true_longitude num);
    tried eccentric_longitude_from_mean eccentric_longitude_from_mean_f32 eq::eccentric_longitude_from_mean => (f num, g num, mean_longitude num);
    tried true_longitude_from_mean true_longitude_from_mean_f32 eq::true_longitude_from_mean => (f num, g num, mean_longitude num);
    tried universal_anomaly universal_anomaly_f32 ricemath_orbit::universal_anomaly => (r0 num, rv0 num, alpha num, dt num, mu num);
    tried j2_rates j2_rates_f32 ricemath_orbit::j2_rates => (a num, e num, i num, mu num, j2 num, r_eq num);
    tried hohmann hohmann_f32 ricemath_orbit::hohmann => (r1 num, r2 num, mu num);
    tried bielliptic bielliptic_f32 ricemath_orbit::bielliptic => (r1 num, rb num, r2 num, mu num);
    tried cw_state_transition cw_state_transition_f32 relative_transition => (n num, t num);
    tried cw_propagate cw_propagate_f32 relative_propagate => (state pack, n num, t num) @ fields("r v", &[("n", 1), ("t", 2)]);
    tried cw_two_impulse cw_two_impulse_f32 relative_two_impulse => (state pack, n num, tof num) @ fields("r v", &[("n", 1), ("tof", 2)]);
    tried hill_drift_per_orbit hill_drift_per_orbit_f32 rel::hill_drift_per_orbit => (da num);
    tried hill_drift_rate hill_drift_rate_f32 rel::hill_drift_rate => (n num, da num);
    tried edelbaum_delta_v edelbaum_delta_v_f32 lt::edelbaum_delta_v => (v0 num, vf num, di num);
    tried edelbaum_start_yaw edelbaum_start_yaw_f32 lt::edelbaum_start_yaw => (v0 num, vf num, di num);
    tried constant_acceleration_time constant_acceleration_time_f32 lt::constant_acceleration_time => (dv num, a num);
    tried oberth_excess_speed oberth_excess_speed_f32 lt::oberth_excess_speed => (v_inf num, dv num, rp num, mu num);
    tried ground_track_shift ground_track_shift_f32 lt::ground_track_shift => (period num, omega num);
    tried repeat_ground_track_semi_major_axis repeat_ground_track_semi_major_axis_f32 lt::repeat_ground_track_semi_major_axis => (revs revs, days days, omega num, mu num);
    tried phasing phasing_f32 mv::phasing => (r num, phase num, revs revs, mu num);
    tried lambert_izzo lambert_izzo_f32 izzo => (r1 vec, r2 vec, tof num, mu num, direction int);
    tried lambert_izzo_multi lambert_izzo_multi_f32 izzo_multi => (r1 vec, r2 vec, tof num, mu num, direction int, revs revs, right_branch int);
    Ok add add_f32 vc::add => (a vec, b vec);
    Ok sub sub_f32 vc::sub => (a vec, b vec);
    Ok scale scale_f32 vc::scale => (s num, a vec);
    Ok dot dot_f32 vc::dot => (a vec, b vec);
    Ok cross cross_f32 vc::cross => (a vec, b vec);
    Ok norm norm_f32 vc::norm => (a vec);
    tried classical_to_state classical_to_state_f32 ricemath_orbit::classical_to_state => (elements pack, mu num) @ fields("p e i raan argp nu", &[("mu", 1)]);
    tried state_to_classical state_to_classical_f32 ricemath_orbit::state_to_classical => (state pack, mu num) @ fields("r v", &[("mu", 1)]);
    tried equinoctial_to_state equinoctial_to_state_f32 eq::equinoctial_to_state => (elements pack, mu num) @ fields("p f g h k l", &[("mu", 1)]);
    tried state_to_equinoctial state_to_equinoctial_f32 eq::state_to_equinoctial => (state pack, mu num) @ fields("r v", &[("mu", 1)]);
    tried classical_to_equinoctial classical_to_equinoctial_f32 eq::classical_to_equinoctial => (elements pack) @ fields("p e i raan argp nu", &[("mu", 1)]);
    tried equinoctial_to_classical equinoctial_to_classical_f32 eq::equinoctial_to_classical => (elements pack) @ fields("p f g h k l", &[("mu", 1)]);
    tried propagate propagate_f32 ricemath_orbit::propagate => (state pack, dt num, mu num) @ fields("r v", &[("dt", 1), ("mu", 2)]);
}

/// Add the public functions and the frozen result dataclasses to the module.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let make = py.import("dataclasses")?.getattr("make_dataclass")?;
    let kwargs = PyDict::new(py);
    kwargs.set_item("frozen", true)?;
    kwargs.set_item("module", "pyrmathorbit")?;
    let float = py.import("builtins")?.getattr("float")?;
    for &(class, fields) in RESULTS {
        let spec: Vec<_> = fields.iter().map(|f| (*f, float.clone())).collect();
        m.add(class, make.call((class, spec), Some(&kwargs))?)?;
    }
    add_functions(m)
}
