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
    value.flatten().ok_or_else(|| PyValueError::new_err(message))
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
}

/// `Packed`, and `Out` as the tuple of `flatten`, for a structure: `[numbers] = {fields}`.
macro_rules! packed {
    ($($class:ident: [$($x:ident)+] = {$($field:ident: $value:tt),+};)+) => {$(
        impl<T: Real> Packed<T> for $class<T> {
            fn unpack([$($x),+]: [T; 6]) -> Self { Self { $($field: $value),+ } }
        }
        impl<T: Real> Out for $class<T> {
            fn out(self, py: Python<'_>) -> PyResult<Py<PyAny>> {
                let Self { $($field),+ } = self;
                let $([$($x),+] = $value;)? ;
                [$($x),+].out(py)
            }
        }
    )+};
}
