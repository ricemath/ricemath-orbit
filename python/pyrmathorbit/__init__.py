"""Two-body orbital mechanics: the compiled pyo3 module when present, else ctypes bindings."""

from collections.abc import Callable
from functools import wraps
from importlib import import_module

from . import _errors
from ._functions import EXPORTS, RESULTS
from ._functions import __all__ as __all__
from ._native import LIB
from ._number_types import install as install_number_types
from ._uncertain import install

try:
    _pyo3 = import_module("._native_pyo3", __name__)
except ImportError:
    _pyo3 = None

__version__ = LIB.rm_orbit_version().decode()
globals().update(EXPORTS)

# The module that answers the public functions: "pyrmathorbit._native_pyo3" or "ctypes".
BACKEND = "ctypes"


def _translated(function: Callable) -> Callable:
    """Wrap a ctypes function so that it raises the pyo3 module's error classes."""

    @wraps(function)
    def call(*args: object, **kwargs: object) -> object:
        try:
            return function(*args, **kwargs)
        except _errors.OrbitError as error:
            kind = getattr(_pyo3, type(error).__name__)
            translated = kind.__new__(kind)
            translated.args = error.args
            translated.__dict__.update(error.__dict__)
            raise translated from None

    return call


def _translate(error: _errors.OrbitError) -> BaseException:
    """Give the error as the class of the active backend."""
    if _pyo3 is None:
        return error
    kind = getattr(_pyo3, type(error).__name__)
    translated = kind.__new__(kind)
    translated.args = error.args
    translated.__dict__.update(error.__dict__)
    return translated


if _pyo3 is not None:
    BACKEND = _pyo3.__name__
    for _name in __all__:
        if hasattr(_pyo3, _name):
            globals()[_name] = getattr(_pyo3, _name)
        elif callable(EXPORTS[_name]) and _name.islower():
            # A function that the pyo3 module does not have yet keeps the ctypes call.
            globals()[_name] = _translated(EXPORTS[_name])

# The plain call runs first; a measured argument is looked at only after it fails on a non-number.
install(globals(), {cls.__name__: cls for cls in RESULTS.values()}, _translate)

install_number_types(globals(), _translate)
