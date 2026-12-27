"""Typed failures preserving caller-owned C details."""

import ctypes as c

from ._native import LIB


class OrbitError(Exception):
    """Base failure with C status, field, reason, and optional numeric details."""

    status: int
    kind: int
    kind_name: str
    name: str
    reason: str
    position: int | None
    expected: int | None
    found: int | None
    index: int | None
    expected_value: float | None
    found_value: float | None

    def __init__(self, status: int, detail: c.Structure) -> None:
        """Copy error details so subsequent calls cannot alter this exception."""
        self.status, self.kind = status, status & 255
        self.kind_name = LIB.rm_orbit_error_kind_name(status).decode()
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position = (status >> 8) - 1 if status >= 256 else None
        for bit, field in enumerate(
            ("expected", "found", "index", "expected_value", "found_value")
        ):
            setattr(self, field, getattr(detail, field) if detail.set & (1 << bit) else None)
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


ERRORS = {}
ERROR_NAMES = (
    "InvalidInputError NoValueError NoConvergenceError NullPointerError PanicError UnknownError"
)
for _kind, _name in enumerate(ERROR_NAMES.split(), 1):
    _base = ValueError if _kind in (1, 4) else ArithmeticError
    ERRORS[_kind] = type(_name, (OrbitError, _base), {"__module__": "pyrmathorbit"})


def check(code: int, detail: c.Structure) -> None:
    """Raise the matching exception for a nonzero C status."""
    if code:
        raise ERRORS.get(code & 255, ERRORS[6])(code, detail)
