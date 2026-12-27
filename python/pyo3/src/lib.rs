//! The pyo3 module `pyrmathorbit._native_pyo3`.
//!
//! It defines the exception classes of `python/pyrmathorbit/_errors.py` with the same names, bases,
//! fields and status numbers, and maps each Rust [`Error`] to the class that the ctypes layer
//! raises for the same C status (`capi/src/lib.rs`: 1 invalid input, plus 256 times the
//! position of the input plus 1; 2 no value; 3 no convergence; 4 null pointer; 5 panic;
//! 6 unknown error).

use core::panic::AssertUnwindSafe;

use pyo3::exceptions::{PyArithmeticError, PyException, PyKeyError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple, PyType};
use ricemath_orbit::Error;

mod functions;
mod keep;

/// The module name that Python imports.
const MODULE: &str = "pyrmathorbit._native_pyo3";

/// The class names in status order (status 1 to 6), as `ERROR_NAMES` of `_errors.py`.
const ERROR_NAMES: [&str; 6] = [
    "InvalidInputError",
    "NoValueError",
    "NoConvergenceError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
];

/// The kind names of `rm_orbit_error_kind_name`, for the status kinds 0 to 6.
const KIND_NAMES: [&str; 7] = [
    "ok",
    "invalid_input",
    "no_value",
    "no_convergence",
    "null_pointer",
    "panic",
    "unknown_error",
];

/// The status of a panic, as `RM_ORBIT_PANIC` of the C library.
const PANIC: i32 = 5;

/// The status of an unknown error, as `RM_ORBIT_UNKNOWN_ERROR` of the C library.
const UNKNOWN: i32 = 6;

/// The optional numeric fields of `OrbitError` with their annotation base type.
const NUMERIC_FIELDS: [(&str, &str); 5] = [
    ("expected", "int"),
    ("found", "int"),
    ("index", "int"),
    ("expected_value", "float"),
    ("found_value", "float"),
];

/// The kind name of a status, as `rm_orbit_error_kind_name` of the C library.
fn kind_name(status: i32) -> &'static str {
    usize::try_from(status & 255)
        .ok()
        .and_then(|kind| KIND_NAMES.get(kind))
        .copied()
        .unwrap_or("unknown")
}

/// The C status of a Rust error, as `error_code` of the C library: `inputs` are the argument
/// names in order, and an invalid input adds 256 times its position plus 1.
fn status_of(error: &Error, inputs: &[&str]) -> i32 {
    match error {
        Error::InvalidInput { name, .. } => {
            let offset = inputs
                .iter()
                .position(|input| input == name)
                .and_then(|k| i32::try_from(k).ok())
                .and_then(|k| k.checked_add(1))
                .and_then(|k| k.checked_mul(256))
                .unwrap_or(0);
            1 + offset
        }
        Error::NoValue { .. } => 2,
        Error::NoConvergence { .. } => 3,
        _ => UNKNOWN,
    }
}

/// The class that the ctypes layer raises for `status`: the class of the low byte, or
/// `UnknownError` for a kind without a class.
fn error_class(py: Python<'_>, status: i32) -> PyResult<Bound<'_, PyAny>> {
    let errors = py.import(MODULE)?.getattr("ERRORS")?;
    match errors.get_item(status & 255) {
        Ok(class) => Ok(class),
        Err(error) if error.is_instance_of::<PyKeyError>(py) => errors.get_item(UNKNOWN),
        Err(error) => Err(error),
    }
}

/// The Python exception of a C `status` with the field `name` and `reason`, with the fields
/// that `OrbitError.__init__` of `_errors.py` sets.
fn status_error(py: Python<'_>, status: i32, name: &str, reason: &str) -> PyErr {
    let build = || -> PyResult<PyErr> {
        let class = error_class(py, status)?;
        let kind = kind_name(status);
        let error = class.call1((format!("{kind}: {name}: {reason}"),))?;
        error.setattr("status", status)?;
        error.setattr("kind", status & 255)?;
        error.setattr("kind_name", kind)?;
        error.setattr("name", name)?;
        error.setattr("reason", reason)?;
        let position = if status >= 256 {
            Some((status >> 8) - 1)
        } else {
            None
        };
        error.setattr("position", position)?;
        for (field, _) in NUMERIC_FIELDS {
            error.setattr(field, py.None())?;
        }
        Ok(PyErr::from_value(error))
    };
    build().unwrap_or_else(|error| error)
}

/// The Python exception of a Rust error of a function with the argument names `inputs`.
fn orbit_error(py: Python<'_>, error: &Error, inputs: &[&str]) -> PyErr {
    let (name, reason) = match error {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } | Error::NoConvergence { reason } => ("", *reason),
        _ => ("", "unknown error"),
    };
    status_error(py, status_of(error, inputs), name, reason)
}

/// Raise the class of the C `status` (for the tests and for the bindings that read a status).
#[pyfunction]
#[pyo3(name = "error_class")]
fn py_error_class(py: Python<'_>, status: i32) -> PyResult<Bound<'_, PyAny>> {
    error_class(py, status)
}

/// Make a Rust error of `kind` (1 invalid input of the argument at `position` in the argument
/// list `("a", "b", "c")`, 2 no value, 3 no convergence, 5 a panic) and raise it in Python.
///
/// # Errors
/// Always raises: the exception that the Rust error maps to.
#[pyfunction]
#[pyo3(signature = (kind, position = None))]
fn raise_rust_error(py: Python<'_>, kind: i32, position: Option<usize>) -> PyResult<()> {
    const INPUTS: [&str; 3] = ["a", "b", "c"];
    let run = || -> Result<(), Error> {
        match kind {
            1 => Err(Error::InvalidInput {
                name: position.and_then(|k| INPUTS.get(k)).copied().unwrap_or("x"),
                reason: "test reason",
            }),
            2 => Err(Error::NoValue {
                reason: "test reason",
            }),
            3 => Err(Error::NoConvergence {
                reason: "test reason",
            }),
            _ => std::panic::resume_unwind(Box::new("test panic")),
        }
    };
    match std::panic::catch_unwind(AssertUnwindSafe(run)) {
        Ok(Ok(())) => Ok(()),
        Ok(Err(error)) => Err(orbit_error(py, &error, &INPUTS)),
        Err(_) => Err(status_error(py, PANIC, "", "Rust panic")),
    }
}

/// Make the class `name` with `bases` and `namespace` through the Python built-in `type`.
fn new_class<'py>(
    py: Python<'py>,
    name: &str,
    bases: Bound<'py, PyTuple>,
    namespace: &Bound<'py, PyDict>,
) -> PyResult<Bound<'py, PyAny>> {
    py.get_type::<PyType>().call1((name, bases, namespace))
}

/// The module `pyrmathorbit._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let annotations = PyDict::new(py);
    let union = py.import("operator")?.getattr("or_")?;
    annotations.set_item(
        "position",
        py.import("operator")?
            .getattr("or_")?
            .call1((py.import("builtins")?.getattr("int")?, py.None()))?,
    )?;
    for (field, base) in [
        ("status", "int"),
        ("kind", "int"),
        ("kind_name", "str"),
        ("name", "str"),
        ("reason", "str"),
    ] {
        annotations.set_item(field, py.import("builtins")?.getattr(base)?)?;
    }
    for (field, base) in NUMERIC_FIELDS {
        let builtin = py.import("builtins")?.getattr(base)?;
        annotations.set_item(field, union.call1((builtin, py.None()))?)?;
    }
    let namespace = PyDict::new(py);
    namespace.set_item("__module__", MODULE)?;
    namespace.set_item(
        "__doc__",
        "Base failure with C status, field, reason, and optional numeric details.",
    )?;
    namespace.set_item("__annotations__", annotations)?;
    let base = new_class(
        py,
        "OrbitError",
        PyTuple::new(py, [py.get_type::<PyException>()])?,
        &namespace,
    )?;
    m.add("OrbitError", &base)?;
    let errors = PyDict::new(py);
    for (kind, name) in (1_i32..).zip(ERROR_NAMES) {
        let second = if kind == 1 || kind == 4 {
            py.get_type::<PyValueError>()
        } else {
            py.get_type::<PyArithmeticError>()
        };
        let namespace = PyDict::new(py);
        namespace.set_item("__module__", "pyrmathorbit")?;
        let class = new_class(
            py,
            name,
            PyTuple::new(py, [base.clone(), second.into_any()])?,
            &namespace,
        )?;
        m.add(name, &class)?;
        errors.set_item(kind, class)?;
    }
    m.add("ERRORS", errors)?;
    m.add("C_HEADER", ricemath_orbit_capi::HEADER)?;
    m.add("ERROR_NAMES", ERROR_NAMES.join(" "))?;
    m.add_function(wrap_pyfunction!(py_error_class, m)?)?;
    m.add_function(wrap_pyfunction!(raise_rust_error, m)?)?;
    functions::register(m)?;
    Ok(())
}
