"""Given the pyo3 module, its exception classes equal those of the ctypes layer.

The gate builds `python/pyo3` and sets RICEMATH_ORBIT_PYO3=1, so a missing module fails there.
Without that variable (the plain ctypes pytest step) the tests skip.
"""

import importlib
import os

import pytest
from pyrmathorbit import _errors
from pyrmathorbit._native import ErrorDetail

if os.environ.get("RICEMATH_ORBIT_PYO3") == "1":
    native = importlib.import_module("pyrmathorbit._native_pyo3")
else:
    native = pytest.importorskip("pyrmathorbit._native_pyo3")

FIELDS = (
    "status",
    "kind",
    "kind_name",
    "name",
    "reason",
    "position",
    "expected",
    "found",
    "index",
    "expected_value",
    "found_value",
)
# Kinds 1 to 6, kind 0 (no class) and kinds above 6 with an input position.
STATUSES = (1, 2, 3, 4, 5, 6, 0x0201, 7, 255, 0x0107)


def ctypes_error(status: int, name: str = "", reason: str = "") -> _errors.OrbitError:
    """Return the exception that the ctypes layer raises for a C status."""
    detail = ErrorDetail()
    detail.field, detail.reason = name.encode(), reason.encode()
    with pytest.raises(_errors.OrbitError) as raised:
        _errors.check(status, detail)
    return raised.value


def shape(cls: type) -> tuple:
    """Return the name, module, base names and MRO names of an exception class."""
    return (
        cls.__name__,
        cls.__module__,
        tuple(base.__name__ for base in cls.__bases__),
        tuple(base.__name__ for base in cls.__mro__),
    )


def test_import() -> None:
    """Given the built module, when Python imports it, then the import succeeds."""
    module = importlib.import_module("pyrmathorbit._native_pyo3")
    assert module.__name__ == "pyrmathorbit._native_pyo3"


def test_classes_equal() -> None:
    """Given both layers, then each class has the same name, bases, fields and status."""
    assert native.ERROR_NAMES == _errors.ERROR_NAMES
    assert sorted(native.ERRORS) == sorted(_errors.ERRORS) == [1, 2, 3, 4, 5, 6]
    for status, cls in _errors.ERRORS.items():
        mine = native.ERRORS[status]
        assert shape(mine) == shape(cls)
        assert getattr(native, cls.__name__) is mine
        assert issubclass(mine, native.OrbitError)
    assert native.OrbitError.__bases__ == _errors.OrbitError.__bases__ == (Exception,)
    assert native.OrbitError.__annotations__ == _errors.OrbitError.__annotations__


@pytest.mark.parametrize("status", STATUSES)
def test_error_class_per_status(status: int) -> None:
    """Given a C status, then error_class names the class that the ctypes layer raises."""
    raised = ctypes_error(status, "x", "r")
    assert shape(native.error_class(status)) == shape(type(raised))


@pytest.mark.parametrize(
    ("kind", "position", "status", "name"),
    [
        (1, None, 1, "x"),
        (1, 0, 0x0101, "a"),
        (1, 2, 0x0301, "c"),
        (2, None, 2, ""),
        (3, None, 3, ""),
    ],
)
def test_rust_error_maps_to_ctypes_class(
    kind: int, position: int | None, status: int, name: str
) -> None:
    """Given a Rust error, when it crosses into Python, then the class and fields match."""
    with pytest.raises(native.OrbitError) as raised:
        native.raise_rust_error(kind, position)
    error = raised.value
    expected = ctypes_error(status, name, "test reason")
    assert shape(type(error)) == shape(type(expected))
    assert {f: getattr(error, f) for f in FIELDS} == {f: getattr(expected, f) for f in FIELDS}
    assert str(error) == str(expected)
    assert error.args == expected.args


def test_rust_panic_maps_to_panic_error() -> None:
    """Given a Rust panic, when it crosses into Python, then PanicError with status 5."""
    with pytest.raises(native.PanicError) as raised:
        native.raise_rust_error(5)
    error = raised.value
    assert shape(type(error)) == shape(type(ctypes_error(5)))
    assert (error.status, error.kind_name, error.position) == (5, "panic", None)
    assert isinstance(error, ArithmeticError)
