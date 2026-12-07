//! The public functions of the ctypes package `pyrmorbit`, with the same names, parameter names
//! and f64 and f32 forms. Each call releases the GIL around the core math (`Python::detach`),
//! catches a panic, and raises the class and fields that the ctypes layer raises for the same C
//! status (`capi/src/lib.rs`: `fault_of`, `mapped_fault`, `boundary`).

use core::panic::AssertUnwindSafe;

use pyo3::buffer::{Element, PyBuffer};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyInt, PyTuple};
use ricemath_orbit::{BiElliptic, Error, Hohmann, J2Rates};

use super::{MODULE, PANIC, status_error};

/// The C status of a core error: an invalid input adds 256 times its C position plus 1 from
/// `names` (argument names in C order), as `mapped_fault` of the C library.
fn status_of(error: &Error, names: &[&str]) -> i32 {
    match error {
        Error::InvalidInput { name, .. } => {
            let position = names.iter().position(|field| field == name);
            1 + position.map_or(0, |k| 256 * (i32::try_from(k).unwrap_or(0) + 1))
        }
        Error::NoValue { .. } => 2,
        Error::NoConvergence { .. } => 3,
        _ => super::UNKNOWN,
    }
}

/// Run `call` without the GIL, and map a core error or a panic to the ctypes exception with the
/// field and reason of `fault_of`.
fn run<T: Send>(
    py: Python<'_>,
    names: &[&str],
    call: impl FnOnce() -> Result<T, Error> + Send,
) -> PyResult<T> {
    match py.detach(|| std::panic::catch_unwind(AssertUnwindSafe(call))) {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(error)) => {
            let (name, reason) = match &error {
                Error::InvalidInput { name, reason } => (*name, *reason),
                Error::NoValue { reason } | Error::NoConvergence { reason } => ("", *reason),
                _ => ("", ""),
            };
            Err(status_error(py, status_of(&error, names), name, reason))
        }
        Err(_) => Err(status_error(
            py,
            PANIC,
            "",
            "the library had an internal error",
        )),
    }
}

/// A float type of the f64 and f32 forms.
trait Real: Element + Copy + Into<f64> + Send {
    /// Round an f64 as ctypes rounds a Python float to this C type.
    fn narrow(value: f64) -> Self;
}

impl Real for f64 {
    fn narrow(value: f64) -> Self {
        value
    }
}

impl Real for f32 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the c_float conversion of ctypes"
    )]
    fn narrow(value: f64) -> Self {
        value as Self
    }
}

/// A 3-vector of a slice input: a C-contiguous buffer of `T` is read through the buffer protocol;
/// any other object is read as the ctypes layer reads it (each item through `float`). A count
/// other than 3 raises the `ValueError` of the ctypes layer.
fn vector<T: Real>(value: &Bound<'_, PyAny>) -> PyResult<[T; 3]> {
    let py = value.py();
    let items: Vec<f64> = match PyBuffer::<T>::get(value) {
        Ok(buffer) if buffer.is_c_contiguous() => {
            buffer.to_vec(py)?.into_iter().map(Into::into).collect()
        }
        _ => {
            let float = py.import("builtins")?.getattr("float")?;
            let items = value.try_iter()?;
            items
                .map(|item| float.call1((item?,))?.extract::<f64>())
                .collect::<PyResult<_>>()?
        }
    };
    <[f64; 3]>::try_from(items.as_slice())
        .map(|v| v.map(T::narrow))
        .map_err(|_| PyValueError::new_err(format!("expected 3 numbers, got {}", items.len())))
}

/// The `revs` check of the ctypes layer: an `int` in `uint32_t` range.
fn revs_of(revs: &Bound<'_, PyAny>) -> PyResult<u32> {
    let message = "revs must be an integer in uint32_t range";
    let value = revs
        .is_instance_of::<PyInt>()
        .then(|| revs.extract::<u32>().ok())
        .flatten();
    value.ok_or_else(|| PyValueError::new_err(message))
}

/// A core result as the Python value of the ctypes layer.
trait Out {
    /// Convert to a float, a tuple of floats (`flatten`) or a result dataclass.
    fn out(self, py: Python<'_>) -> PyResult<Py<PyAny>>;
}

/// A frozen result dataclass of the module (`Hohmann`, `BiElliptic`, `J2Rates`).
fn dataclass(py: Python<'_>, class: &str, fields: &[f64]) -> PyResult<Py<PyAny>> {
    let class = py.import(MODULE)?.getattr(class)?;
    Ok(class.call1(PyTuple::new(py, fields)?)?.unbind())
}

impl<T: Real> Out for T {
    fn out(self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        Ok(self.into().into_pyobject(py)?.into_any().unbind())
    }
}

impl<T: Real> Out for [T; 3] {
    fn out(self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        Ok(PyTuple::new(py, self.map(Into::<f64>::into))?
            .into_any()
            .unbind())
    }
}

impl<T: Real> Out for Hohmann<T> {
    fn out(self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        dataclass(
            py,
            "Hohmann",
            &[self.dv1.into(), self.dv2.into(), self.tof.into()],
        )
    }
}

impl<T: Real> Out for BiElliptic<T> {
    fn out(self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        let fields = [
            self.dv1.into(),
            self.dv2.into(),
            self.dv3.into(),
            self.tof.into(),
        ];
        dataclass(py, "BiElliptic", &fields)
    }
}

impl<T: Real> Out for J2Rates<T> {
    fn out(self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        let fields = [
            self.raan_dot.into(),
            self.argp_dot.into(),
            self.mean_anomaly_dot.into(),
        ];
        dataclass(py, "J2Rates", &fields)
    }
}

/// A core call that cannot fail.
#[expect(
    clippy::unnecessary_wraps,
    reason = "the same form as a core call that can fail"
)]
const fn sure<T>(value: T) -> Result<T, Error> {
    Ok(value)
}

/// A core call that can fail.
const fn tried<T>(value: Result<T, Error>) -> Result<T, Error> {
    value
}

/// The Python parameter type of an argument kind: `num`, `vec` (slice input) or `revs`.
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
        vector::<$t>($arg)?
    };
    (revs, $t:ident, $arg:ident) => {
        revs_of($arg)?
    };
}

/// Each row: `sure` or `tried`, f64 name, f32 name, core path, then the arguments in C order.
macro_rules! functions {
    ($($wrap:ident $f64:ident $f32:ident $core:path => ($($arg:ident $kind:ident),+);)+) => {
        $(
            functions!(@one $wrap $f64 f64 $core => ($($arg $kind),+));
            functions!(@one $wrap $f32 f32 $core => ($($arg $kind),+));
        )+
        /// Add the public functions to the module.
        fn add_functions(m: &Bound<'_, PyModule>) -> PyResult<()> {
            $(
                m.add_function(wrap_pyfunction!($f64, m)?)?;
                m.add_function(wrap_pyfunction!($f32, m)?)?;
            )+
            Ok(())
        }
    };
    (@one $wrap:ident $name:ident $t:ident $core:path => ($($arg:ident $kind:ident),+)) => {
        #[doc = concat!("Compute `", stringify!($name), "`; raises `OrbitError` on C failure.")]
        #[pyfunction]
        fn $name(py: Python<'_>, $($arg: param!($kind, $t)),+) -> PyResult<Py<PyAny>> {
            $(let $arg = convert!($kind, $t, $arg);)+
            let names = [$(stringify!($arg)),+];
            run(py, &names, move || $wrap($core($($arg),+)))?.out(py)
        }
    };
}

use ricemath_orbit::{anomaly as an, classical as cl, equinoctial as eq, j2 as jt, kepler as kp};
use ricemath_orbit::{maneuver as mv, stumpff as st, vector as vc};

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
    sure add add_f32 vc::add => (a vec, b vec);
    sure sub sub_f32 vc::sub => (a vec, b vec);
    sure scale scale_f32 vc::scale => (s num, a vec);
    sure dot dot_f32 vc::dot => (a vec, b vec);
    sure cross cross_f32 vc::cross => (a vec, b vec);
    sure norm norm_f32 vc::norm => (a vec);
}

/// Add the public functions and the result dataclasses to the module.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let make = py.import("dataclasses")?.getattr("make_dataclass")?;
    let kwargs = pyo3::types::PyDict::new(py);
    kwargs.set_item("frozen", true)?;
    kwargs.set_item("module", "pyrmorbit")?;
    let float = py.import("builtins")?.getattr("float")?;
    for (class, fields) in [
        ("Hohmann", &["dv1", "dv2", "tof"][..]),
        ("BiElliptic", &["dv1", "dv2", "dv3", "tof"][..]),
        ("J2Rates", &["raan_dot", "argp_dot", "mean_anomaly_dot"][..]),
    ] {
        let spec: Vec<_> = fields.iter().map(|f| (*f, float.clone())).collect();
        m.add(class, make.call((class, spec), Some(&kwargs))?)?;
    }
    add_functions(m)
}
