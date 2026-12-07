//! The public functions of the ctypes package `pyrmorbit`, with the same names, parameter names
//! and f64 and f32 forms. Each call releases the GIL around the core math (`Python::detach`),
//! catches a panic, and raises the class and fields that the ctypes layer raises for the same C
//! status (`capi/src/lib.rs`: `fault_of`, `mapped_fault`, `boundary`).

use core::panic::AssertUnwindSafe;

use pyo3::buffer::{Element, PyBuffer};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyInt, PyTuple};
use ricemath_orbit::Error;

use super::{MODULE, PANIC, status_error};

/// The C status of a core error: an invalid input adds 256 times its C position plus 1 from
/// `table` (field name, C position), as `mapped_fault` of the C library.
fn status_of(error: &Error, table: &[(&str, i32)]) -> i32 {
    match error {
        Error::InvalidInput { name, .. } => {
            1 + table
                .iter()
                .find_map(|(field, position)| (field == name).then_some(256 * (position + 1)))
                .unwrap_or(0)
        }
        Error::NoValue { .. } => 2,
        Error::NoConvergence { .. } => 3,
        _ => super::UNKNOWN,
    }
}

/// The Python exception of a core error, with the field and reason of `fault_of`.
fn fault(py: Python<'_>, error: &Error, table: &[(&str, i32)]) -> PyErr {
    let (name, reason) = match error {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } | Error::NoConvergence { reason } => ("", *reason),
        _ => ("", ""),
    };
    status_error(py, status_of(error, table), name, reason)
}

/// Run `call` without the GIL, and map a core error or a panic to the ctypes exception.
fn run<T: Send>(
    py: Python<'_>,
    table: &[(&str, i32)],
    call: impl FnOnce() -> Result<T, Error> + Send,
) -> PyResult<T> {
    match py.detach(|| std::panic::catch_unwind(AssertUnwindSafe(call))) {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(error)) => Err(fault(py, &error, table)),
        Err(_) => Err(status_error(
            py,
            PANIC,
            "",
            "the library had an internal error",
        )),
    }
}

/// The (name, C position) table of plain arguments in C order.
fn positions<'a>(names: &[&'a str]) -> Vec<(&'a str, i32)> {
    (0_i32..)
        .zip(names.iter().copied())
        .map(|(k, n)| (n, k))
        .collect()
}

/// The numbers of a slice input: a C-contiguous buffer of `T` is read through the buffer
/// protocol; any other object is read as the ctypes layer reads it (each item through `float`).
/// A count other than `count` raises the `ValueError` of the ctypes layer.
fn numbers<T: Element + Copy + Into<f64>>(
    value: &Bound<'_, PyAny>,
    count: usize,
) -> PyResult<Vec<f64>> {
    let py = value.py();
    let items: Vec<f64> = match PyBuffer::<T>::get(value) {
        Ok(buffer) if buffer.is_c_contiguous() => {
            buffer.to_vec(py)?.into_iter().map(Into::into).collect()
        }
        _ => {
            let float = py.import("builtins")?.getattr("float")?;
            value
                .try_iter()?
                .map(|item| float.call1((item?,))?.extract::<f64>())
                .collect::<PyResult<_>>()?
        }
    };
    if items.len() != count {
        let message = format!("expected {count} numbers, got {}", items.len());
        return Err(PyValueError::new_err(message));
    }
    Ok(items)
}

/// A 3-vector of f64 from a slice input.
fn vector_f64(value: &Bound<'_, PyAny>) -> PyResult<[f64; 3]> {
    let v = numbers::<f64>(value, 3)?;
    <[f64; 3]>::try_from(v.as_slice()).map_err(|_| PyValueError::new_err("expected 3 numbers"))
}

/// A 3-vector of f32 from a slice input, rounded as ctypes rounds a Python float to `c_float`.
#[expect(
    clippy::cast_possible_truncation,
    reason = "f64 to f32 rounding is the c_float conversion of the ctypes layer"
)]
fn vector_f32(value: &Bound<'_, PyAny>) -> PyResult<[f32; 3]> {
    let v = numbers::<f32>(value, 3)?;
    let v = <[f64; 3]>::try_from(v.as_slice())
        .map_err(|_| PyValueError::new_err("expected 3 numbers"))?;
    Ok(v.map(|x| x as f32))
}

/// The `revs` check of the ctypes layer: an `int` in `uint32_t` range.
fn revs_of(revs: &Bound<'_, PyAny>) -> PyResult<u32> {
    let message = "revs must be an integer in uint32_t range";
    if !revs.is_instance_of::<PyInt>() {
        return Err(PyValueError::new_err(message));
    }
    revs.extract::<u32>()
        .map_err(|_| PyValueError::new_err(message))
}

/// A frozen result dataclass of the module (`Hohmann`, `BiElliptic`, `J2Rates`).
fn result<'py>(py: Python<'py>, class: &str, fields: &[f64]) -> PyResult<Bound<'py, PyAny>> {
    py.import(MODULE)?
        .getattr(class)?
        .call1(PyTuple::new(py, fields)?)
}

/// A tuple of floats, as `flatten` of the ctypes layer.
fn floats<T: Copy + Into<f64>>(py: Python<'_>, values: &[T]) -> PyResult<Py<PyTuple>> {
    Ok(PyTuple::new(py, values.iter().map(|v| (*v).into()))?.unbind())
}

/// Scalar functions in f64 and f32 forms: core path, then the argument names in C order.
macro_rules! scalar {
    ($($f64:ident, $f32:ident, $core:path, ($($arg:ident),+);)+) => {
        $(
            scalar!(@one $f64, f64, $core, $($arg),+);
            scalar!(@one $f32, f32, $core, $($arg),+);
        )+
        /// Add the scalar functions to the module.
        fn add_scalar(m: &Bound<'_, PyModule>) -> PyResult<()> {
            $(
                m.add_function(wrap_pyfunction!($f64, m)?)?;
                m.add_function(wrap_pyfunction!($f32, m)?)?;
            )+
            Ok(())
        }
    };
    (@one $name:ident, $t:ty, $core:path, $($arg:ident),+) => {
        #[doc = concat!("Compute `", stringify!($name), "`; L, t, radians. Raises `OrbitError` on C failure.")]
        #[pyfunction]
        fn $name(py: Python<'_>, $($arg: $t),+) -> PyResult<$t> {
            run(py, &positions(&[$(stringify!($arg)),+]), move || $core($($arg),+))
        }
    };
}

scalar! {
    true_from_eccentric, true_from_eccentric_f32, ricemath_orbit::anomaly::true_from_eccentric, (eccentric_anomaly, e);
    eccentric_from_true, eccentric_from_true_f32, ricemath_orbit::anomaly::eccentric_from_true, (true_anomaly, e);
    mean_from_eccentric, mean_from_eccentric_f32, ricemath_orbit::anomaly::mean_from_eccentric, (eccentric_anomaly, e);
    true_from_hyperbolic, true_from_hyperbolic_f32, ricemath_orbit::anomaly::true_from_hyperbolic, (hyperbolic_anomaly, e);
    hyperbolic_from_true, hyperbolic_from_true_f32, ricemath_orbit::anomaly::hyperbolic_from_true, (true_anomaly, e);
    mean_from_hyperbolic, mean_from_hyperbolic_f32, ricemath_orbit::anomaly::mean_from_hyperbolic, (hyperbolic_anomaly, e);
    eccentric_from_mean, eccentric_from_mean_f32, ricemath_orbit::kepler::eccentric_from_mean, (mean_anomaly, e);
    hyperbolic_from_mean, hyperbolic_from_mean_f32, ricemath_orbit::kepler::hyperbolic_from_mean, (mean_anomaly, e);
    true_from_parabolic_mean, true_from_parabolic_mean_f32, ricemath_orbit::kepler::true_from_parabolic_mean, (mean_anomaly);
    parabolic_mean_from_true, parabolic_mean_from_true_f32, ricemath_orbit::kepler::parabolic_mean_from_true, (true_anomaly);
    true_from_mean, true_from_mean_f32, ricemath_orbit::kepler::true_from_mean, (mean_anomaly, e);
    stumpff_c2, stumpff_c2_f32, ricemath_orbit::stumpff::stumpff_c2, (psi);
    stumpff_c3, stumpff_c3_f32, ricemath_orbit::stumpff::stumpff_c3, (psi);
    plane_change, plane_change_f32, ricemath_orbit::plane_change, (v, angle);
    combined_plane_change, combined_plane_change_f32, ricemath_orbit::combined_plane_change, (v1, v2, angle);
    sun_synchronous_inclination, sun_synchronous_inclination_f32, ricemath_orbit::sun_synchronous_inclination, (a, e, raan_dot, mu, j2, r_eq);
    nodal_period, nodal_period_f32, ricemath_orbit::j2::nodal_period, (a, e, i, mu, j2, r_eq);
    apsidal_period, apsidal_period_f32, ricemath_orbit::j2::apsidal_period, (a, e, i, mu, j2, r_eq);
    sun_synchronous_semi_major_axis, sun_synchronous_semi_major_axis_f32, ricemath_orbit::j2::sun_synchronous_semi_major_axis, (e, i, raan_dot, mu, j2, r_eq);
    time_of_flight, time_of_flight_f32, ricemath_orbit::kepler::time_of_flight, (p, e, nu1, nu2, mu);
    true_at_time, true_at_time_f32, ricemath_orbit::kepler::true_at_time, (p, e, nu0, dt, mu);
    departure_delta_v, departure_delta_v_f32, ricemath_orbit::maneuver::departure_delta_v, (r, v_inf, mu);
    rendezvous_phase_angle, rendezvous_phase_angle_f32, ricemath_orbit::maneuver::rendezvous_phase_angle, (r1, r2, mu);
    flight_path_angle, flight_path_angle_f32, ricemath_orbit::classical::flight_path_angle, (e, nu);
    radius_at_true, radius_at_true_f32, ricemath_orbit::classical::radius_at_true, (p, e, nu);
    speed_at_true, speed_at_true_f32, ricemath_orbit::classical::speed_at_true, (p, e, nu, mu);
    true_at_radius, true_at_radius_f32, ricemath_orbit::classical::true_at_radius, (p, e, r);
    mean_longitude_from_true, mean_longitude_from_true_f32, ricemath_orbit::equinoctial::mean_longitude_from_true, (f, g, true_longitude);
    eccentric_longitude_from_mean, eccentric_longitude_from_mean_f32, ricemath_orbit::equinoctial::eccentric_longitude_from_mean, (f, g, mean_longitude);
    true_longitude_from_mean, true_longitude_from_mean_f32, ricemath_orbit::equinoctial::true_longitude_from_mean, (f, g, mean_longitude);
    universal_anomaly, universal_anomaly_f32, ricemath_orbit::universal_anomaly, (r0, rv0, alpha, dt, mu);
}

/// Functions with a result dataclass, in f64 and f32 forms: class, core path, result fields,
/// then the argument names in C order.
macro_rules! structured {
    ($($f64:ident, $f32:ident, $class:literal, $core:path, ($($field:ident),+), ($($arg:ident),+);)+) => {
        $(
            structured!(@one $f64, f64, $class, $core, ($($field),+), $($arg),+);
            structured!(@one $f32, f32, $class, $core, ($($field),+), $($arg),+);
        )+
        /// Add the functions with a result dataclass to the module.
        fn add_structured(m: &Bound<'_, PyModule>) -> PyResult<()> {
            $(
                m.add_function(wrap_pyfunction!($f64, m)?)?;
                m.add_function(wrap_pyfunction!($f32, m)?)?;
            )+
            Ok(())
        }
    };
    (@one $name:ident, $t:ty, $class:literal, $core:path, ($($field:ident),+), $($arg:ident),+) => {
        #[doc = concat!("Compute `", stringify!($name), "`; L, t, radians. Raises `OrbitError` on C failure.")]
        #[pyfunction]
        fn $name(py: Python<'_>, $($arg: $t),+) -> PyResult<Bound<'_, PyAny>> {
            let value = run(py, &positions(&[$(stringify!($arg)),+]), move || $core($($arg),+))?;
            result(py, $class, &[$(f64::from(value.$field)),+])
        }
    };
}

structured! {
    j2_rates, j2_rates_f32, "J2Rates", ricemath_orbit::j2_rates, (raan_dot, argp_dot, mean_anomaly_dot), (a, e, i, mu, j2, r_eq);
    hohmann, hohmann_f32, "Hohmann", ricemath_orbit::hohmann, (dv1, dv2, tof), (r1, r2, mu);
    bielliptic, bielliptic_f32, "BiElliptic", ricemath_orbit::bielliptic, (dv1, dv2, dv3, tof), (r1, rb, r2, mu);
}

/// Compute `phasing`; L, t, radians. Raises `OrbitError` on C failure.
#[pyfunction]
fn phasing<'py>(
    py: Python<'py>,
    r: f64,
    phase: f64,
    revs: &Bound<'py, PyAny>,
    mu: f64,
) -> PyResult<Bound<'py, PyAny>> {
    let revs = revs_of(revs)?;
    let table = positions(&["r", "phase", "revs", "mu"]);
    let v = run(py, &table, move || {
        ricemath_orbit::maneuver::phasing(r, phase, revs, mu)
    })?;
    result(py, "Hohmann", &[v.dv1, v.dv2, v.tof])
}

/// Compute `phasing_f32`; L, t, radians. Raises `OrbitError` on C failure.
#[pyfunction]
fn phasing_f32<'py>(
    py: Python<'py>,
    r: f32,
    phase: f32,
    revs: &Bound<'py, PyAny>,
    mu: f32,
) -> PyResult<Bound<'py, PyAny>> {
    let revs = revs_of(revs)?;
    let table = positions(&["r", "phase", "revs", "mu"]);
    let v = run(py, &table, move || {
        ricemath_orbit::maneuver::phasing(r, phase, revs, mu)
    })?;
    result(
        py,
        "Hohmann",
        &[f64::from(v.dv1), f64::from(v.dv2), f64::from(v.tof)],
    )
}

/// Vector functions of two 3-vectors in f64 and f32 forms: core path and result kind.
macro_rules! vector_pair {
    ($($f64:ident, $f32:ident, $core:path;)+) => {
        $(
            #[doc = concat!("Compute `", stringify!($f64), "` of two 3-vectors.")]
            #[pyfunction]
            fn $f64(py: Python<'_>, a: &Bound<'_, PyAny>, b: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
                let (a, b) = (vector_f64(a)?, vector_f64(b)?);
                let value = run(py, &[], move || Ok($core(a, b)))?;
                Ok(value.into_pyobject(py)?.into_any().unbind())
            }
            #[doc = concat!("Compute `", stringify!($f32), "` of two 3-vectors.")]
            #[pyfunction]
            fn $f32(py: Python<'_>, a: &Bound<'_, PyAny>, b: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
                let (a, b) = (vector_f32(a)?, vector_f32(b)?);
                let value = run(py, &[], move || Ok($core(a, b)))?;
                Ok(Widen::widen(value).into_pyobject(py)?.into_any().unbind())
            }
        )+
        /// Add the two-vector functions to the module.
        fn add_vector_pair(m: &Bound<'_, PyModule>) -> PyResult<()> {
            $(
                m.add_function(wrap_pyfunction!($f64, m)?)?;
                m.add_function(wrap_pyfunction!($f32, m)?)?;
            )+
            Ok(())
        }
    };
}

/// An f32 result as the f64 values that Python reads from `c_float`.
trait Widen {
    /// The f64 form.
    type Wide;
    /// Widen each f32 to f64.
    fn widen(self) -> Self::Wide;
}

impl Widen for f32 {
    type Wide = f64;
    fn widen(self) -> f64 {
        f64::from(self)
    }
}

impl Widen for [f32; 3] {
    type Wide = [f64; 3];
    fn widen(self) -> [f64; 3] {
        self.map(f64::from)
    }
}

vector_pair! {
    add, add_f32, ricemath_orbit::vector::add;
    sub, sub_f32, ricemath_orbit::vector::sub;
    dot, dot_f32, ricemath_orbit::vector::dot;
    cross, cross_f32, ricemath_orbit::vector::cross;
}

/// Compute `scale` of a 3-vector by `s`.
#[pyfunction]
fn scale(py: Python<'_>, s: f64, a: &Bound<'_, PyAny>) -> PyResult<Py<PyTuple>> {
    let a = vector_f64(a)?;
    let value = run(py, &[], move || Ok(ricemath_orbit::vector::scale(s, a)))?;
    floats(py, &value)
}

/// Compute `scale_f32` of a 3-vector by `s`.
#[pyfunction]
fn scale_f32(py: Python<'_>, s: f32, a: &Bound<'_, PyAny>) -> PyResult<Py<PyTuple>> {
    let a = vector_f32(a)?;
    let value = run(py, &[], move || Ok(ricemath_orbit::vector::scale(s, a)))?;
    floats(py, &value)
}

/// Compute `norm` of a 3-vector.
#[pyfunction]
fn norm(py: Python<'_>, a: &Bound<'_, PyAny>) -> PyResult<f64> {
    let a = vector_f64(a)?;
    run(py, &[], move || Ok(ricemath_orbit::vector::norm(a)))
}

/// Compute `norm_f32` of a 3-vector.
#[pyfunction]
fn norm_f32(py: Python<'_>, a: &Bound<'_, PyAny>) -> PyResult<f64> {
    let a = vector_f32(a)?;
    run(py, &[], move || Ok(ricemath_orbit::vector::norm(a))).map(f64::from)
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
        let spec: Vec<(&str, Bound<'_, PyAny>)> =
            fields.iter().map(|f| (*f, float.clone())).collect();
        m.add(class, make.call((class, spec), Some(&kwargs))?)?;
    }
    add_scalar(m)?;
    add_structured(m)?;
    m.add_function(wrap_pyfunction!(phasing, m)?)?;
    m.add_function(wrap_pyfunction!(phasing_f32, m)?)?;
    add_vector_pair(m)?;
    m.add_function(wrap_pyfunction!(scale, m)?)?;
    m.add_function(wrap_pyfunction!(scale_f32, m)?)?;
    m.add_function(wrap_pyfunction!(norm, m)?)?;
    m.add_function(wrap_pyfunction!(norm_f32, m)?)?;
    Ok(())
}
