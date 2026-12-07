//! The public functions of the ctypes package `pyrmorbit`, with the same names, parameter names
//! and f64 and f32 forms. Each call releases the GIL around the core math (`Python::detach`),
//! catches a panic, and raises the class and fields that the ctypes layer raises for the same C
//! status (`capi/src/lib.rs`: `fault_of`, `mapped_fault`, `boundary`).

use core::convert::identity as tried;
use core::panic::AssertUnwindSafe;

use pyo3::buffer::{Element, PyBuffer};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyInt, PyTuple};
use ricemath_orbit::{BiElliptic, Classical, Equinoctial, Error, Hohmann, J2Rates, State};
use ricemath_orbit::{anomaly as an, classical as cl, equinoctial as eq, j2 as jt, kepler as kp};
use ricemath_orbit::{maneuver as mv, stumpff as st, vector as vc};

use super::{MODULE, PANIC, status_error};

/// A field table of a C call: each field name with its C argument position.
type Table = Vec<(&'static str, i32)>;

/// The table of the space-separated `names` at C argument position `at`, then `rest`.
fn fields(names: &'static str, at: i32, rest: &[(&'static str, i32)]) -> Table {
    let names = names.split_whitespace().map(|name| (name, at));
    names.chain(rest.iter().copied()).collect()
}

/// Run `call` without the GIL, and map a core error or a panic to the ctypes exception with the
/// status of `mapped_fault` (an invalid input adds 256 times its C position plus 1 from `table`).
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

/// A float type of the f64 and f32 forms.
trait Real: Element + Copy + Into<f64> + Send {
    /// Read a Python float, rounded as ctypes rounds it to this C type.
    fn read(value: &Bound<'_, PyAny>) -> PyResult<Self>;
}

/// Read a float with `extract`, for each float type.
macro_rules! real {
    ($($t:ty)+) => {$(impl Real for $t {
        fn read(value: &Bound<'_, PyAny>) -> PyResult<Self> { value.extract() }
    })+};
}
real!(f64 f32);

/// `N` numbers of a slice input: a C-contiguous buffer of `T` is read through the buffer protocol;
/// any other object is read as the ctypes layer reads it (each item through `float`). A count
/// other than `N` raises the `ValueError` of the ctypes layer.
fn vector<T: Real, const N: usize>(value: &Bound<'_, PyAny>) -> PyResult<[T; N]> {
    let py = value.py();
    let items: Vec<T> = match PyBuffer::<T>::get(value) {
        Ok(buffer) if buffer.is_c_contiguous() => buffer.to_vec(py)?,
        _ => {
            let float = py.import("builtins")?.getattr("float")?;
            let mut items = value.try_iter()?;
            items.try_fold(Vec::new(), |mut all, item| {
                all.push(T::read(&float.call1((item?,))?)?);
                Ok::<_, PyErr>(all)
            })?
        }
    };
    let message = || format!("expected {N} numbers, got {}", items.len());
    <[T; N]>::try_from(items.as_slice()).map_err(|_| PyValueError::new_err(message()))
}

/// The `revs` check of the ctypes layer: an `int` in `uint32_t` range.
fn revs_of(revs: &Bound<'_, PyAny>) -> PyResult<u32> {
    let value = revs.is_instance_of::<PyInt>().then(|| revs.extract().ok());
    let message = "revs must be an integer in uint32_t range";
    value
        .flatten()
        .ok_or_else(|| PyValueError::new_err(message))
}

/// A core result as the Python value of the ctypes layer.
trait Out {
    /// Convert to a float, a tuple of floats (`flatten`) or a result dataclass.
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

/// A C structure input or output as its six numbers in field order (`build`, `flatten`).
trait Packed<T: Real>: Sized {
    /// Make the value from the numbers in field order.
    fn unpack(x: [T; 6]) -> Self;
    /// List the numbers in field order.
    fn pack(self) -> [T; 6];
}

impl<T: Real> Packed<T> for State<T> {
    fn unpack([a, b, c, d, e, f]: [T; 6]) -> Self {
        let (r, v) = ([a, b, c], [d, e, f]);
        Self { r, v }
    }
    fn pack(self) -> [T; 6] {
        let ([a, b, c], [d, e, f]) = (self.r, self.v);
        [a, b, c, d, e, f]
    }
}

/// `Packed` for an element set of six scalar fields.
macro_rules! packed {
    ($($class:ident: $($field:ident)+;)+) => {$(impl<T: Real> Packed<T> for $class<T> {
        fn unpack([$($field),+]: [T; 6]) -> Self { Self { $($field),+ } }
        fn pack(self) -> [T; 6] { [$(self.$field),+] }
    })+};
}
packed! { Classical: p e i raan argp nu; Equinoctial: p f g h k l; }

/// `Out` for each `Packed` structure: the tuple of `flatten`.
macro_rules! packed_out {
    ($($class:ident)+) => {$(impl<T: Real> Out for $class<T> {
        fn out(self, py: Python<'_>) -> PyResult<Py<PyAny>> { self.pack().out(py) }
    })+};
}
packed_out!(State Classical Equinoctial);

/// A frozen result dataclass of the module (`Hohmann`, `BiElliptic`, `J2Rates`).
fn dataclass(py: Python<'_>, class: &str, fields: &[f64]) -> PyResult<Py<PyAny>> {
    let class = py.import(MODULE)?.getattr(class)?;
    Ok(class.call1(PyTuple::new(py, fields)?)?.unbind())
}

/// The result dataclasses: `Out` for each, and the class and field names for `register`.
macro_rules! results {
    ($($class:ident: $($field:ident)+;)+) => {
        $(impl<T: Real> Out for $class<T> {
            fn out(self, py: Python<'_>) -> PyResult<Py<PyAny>> {
                dataclass(py, stringify!($class), &[$(self.$field.into()),+])
            }
        })+
        /// The class name and the field names of each result dataclass.
        const RESULTS: &[(&str, &[&str])] = &[$((stringify!($class), &[$(stringify!($field)),+])),+];
    };
}
results! { Hohmann: dv1 dv2 tof; BiElliptic: dv1 dv2 dv3 tof; J2Rates: raan_dot argp_dot mean_anomaly_dot; }

/// The Python parameter type of an argument kind: `num`, `vec`, `pack` (slice inputs) or `revs`.
macro_rules! param {
    (num, $t:ident) => { $t };
    ($kind:ident, $t:ident) => { &Bound<'_, PyAny> };
}

/// The core value of an argument of a kind.
macro_rules! convert {
    (num, $t:ident, $arg:ident) => {
        $arg
    };
    (vec, $t:ident, $arg:ident) => {
        vector::<$t, 3>($arg)?
    };
    (pack, $t:ident, $arg:ident) => {
        Packed::unpack(vector::<$t, 6>($arg)?)
    };
    (revs, $t:ident, $arg:ident) => {
        revs_of($arg)?
    };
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
        fn $name(py: Python<'_>, $($arg: param!($kind, $t)),+) -> PyResult<Py<PyAny>> {
            $(let $arg = convert!($kind, $t, $arg);)+
            let table: Table = $table;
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
    tried phasing phasing_f32 mv::phasing => (r num, phase num, revs revs, mu num);
    Ok add add_f32 vc::add => (a vec, b vec);
    Ok sub sub_f32 vc::sub => (a vec, b vec);
    Ok scale scale_f32 vc::scale => (s num, a vec);
    Ok dot dot_f32 vc::dot => (a vec, b vec);
    Ok cross cross_f32 vc::cross => (a vec, b vec);
    Ok norm norm_f32 vc::norm => (a vec);
    tried classical_to_state classical_to_state_f32 ricemath_orbit::classical_to_state => (elements pack, mu num) @ fields("p e i raan argp nu", 0, &[("mu", 1)]);
    tried state_to_classical state_to_classical_f32 ricemath_orbit::state_to_classical => (state pack, mu num) @ fields("r v", 0, &[("mu", 1)]);
    tried equinoctial_to_state equinoctial_to_state_f32 eq::equinoctial_to_state => (elements pack, mu num) @ fields("p f g h k l", 0, &[("mu", 1)]);
    tried state_to_equinoctial state_to_equinoctial_f32 eq::state_to_equinoctial => (state pack, mu num) @ fields("r v", 0, &[("mu", 1)]);
    tried classical_to_equinoctial classical_to_equinoctial_f32 eq::classical_to_equinoctial => (elements pack) @ fields("p e i raan argp nu", 0, &[("mu", 1)]);
    tried equinoctial_to_classical equinoctial_to_classical_f32 eq::equinoctial_to_classical => (elements pack) @ fields("p f g h k l", 0, &[("mu", 1)]);
    tried propagate propagate_f32 ricemath_orbit::propagate => (state pack, dt num, mu num) @ fields("r v", 0, &[("dt", 1), ("mu", 2)]);
}

/// Add the public functions and the result dataclasses to the module.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let make = py.import("dataclasses")?.getattr("make_dataclass")?;
    let kwargs = PyDict::new(py);
    kwargs.set_item("frozen", true)?;
    kwargs.set_item("module", "pyrmorbit")?;
    let float = py.import("builtins")?.getattr("float")?;
    for &(class, fields) in RESULTS {
        let spec: Vec<_> = fields.iter().map(|f| (*f, float.clone())).collect();
        m.add(class, make.call((class, spec), Some(&kwargs))?)?;
    }
    add_functions(m)
}
