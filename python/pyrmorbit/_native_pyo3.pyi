# Stubs of the pyo3 module pyrmorbit._native_pyo3. The public functions, the result dataclasses
# and the exception classes have the names and signatures of pyrmorbit (__init__.pyi); the
# functions that test_pyo3_parity.py lists in PENDING come in a continuation row.

from pyrmorbit import *
from pyrmorbit import OrbitError

ERRORS: dict[int, type[OrbitError]]
ERROR_NAMES: str

def error_class(status: int) -> type[OrbitError]: ...
def raise_rust_error(kind: int, position: int | None = None) -> None: ...
