"""Typed failures preserving caller-owned C details."""

from ._native import LIB, ErrorDetail


class OrbitError(Exception):
    """Base failure with C status, field, reason, and optional numeric details."""

    def __init__(self, status: int, detail: ErrorDetail) -> None:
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
for _kind, _name, _base in (
    (1, "InvalidInputError", ValueError),
    (2, "NoValueError", ArithmeticError),
    (3, "NoConvergenceError", ArithmeticError),
    (4, "NullPointerError", ValueError),
    (5, "PanicError", ArithmeticError),
    (6, "UnknownError", ArithmeticError),
):
    ERRORS[_kind] = type(
        _name,
        (OrbitError, _base),
        {"__module__": "ricemath_orbit", "__doc__": f"C {_name} failure."},
    )


def check(code: int, detail: ErrorDetail) -> None:
    """Raise the matching exception for a nonzero C status."""
    if code:
        raise ERRORS.get(code & 255, ERRORS[6])(code, detail)
