"""One native call per table; inputs accept native-double buffers, including read-only views."""

from __future__ import annotations

import ctypes as c
import sys
from inspect import Parameter, Signature
from itertools import chain
from typing import TYPE_CHECKING

from ._errors import check
from ._native import PROTOTYPES, ErrorDetail

if TYPE_CHECKING:
    from collections.abc import Callable

    from _typeshed import ReadableBuffer


def view(value: ReadableBuffer, *, writable: bool = False) -> memoryview[int] | memoryview[float]:
    """Check a one-dimensional native double buffer, preserving strided views."""
    result = memoryview(value)
    native = "<d" if sys.byteorder == "little" else ">d"
    if result.c_contiguous and result.format == native:
        result = result.cast("B").cast("d")
    if result.ndim != 1 or result.itemsize != 8 or result.format not in ("d", "@d", "=d"):
        message = "expected a one-dimensional native double buffer"
        raise TypeError(message)
    if writable and result.readonly:
        message = "the result buffer must be writable"
        raise TypeError(message)
    return result


def factory(name: str, columns: tuple[str, ...]) -> Callable:
    """Bind buffers with fresh storage and error details for each call."""
    native = PROTOTYPES["rm_orbit_" + name][0]
    signature = Signature(
        [Parameter(p, Parameter.POSITIONAL_OR_KEYWORD) for p in (*columns, "out")]
    )

    def invoke(*args: object, **kwargs: object) -> None:
        bound = signature.bind(*args, **kwargs).arguments
        inputs = [view(bound[p]) for p in columns]
        dest = view(bound["out"], writable=True)
        # Copies accept read-only and strided inputs and make input/output aliases safe.
        storage = [(c.c_double * len(v)).from_buffer_copy(v.tobytes()) for v in inputs]
        lengths = [len(v) for v in inputs]
        contiguous = dest.c_contiguous
        output = (
            (c.c_double * len(dest)).from_buffer(dest) if contiguous else (c.c_double * len(dest))()
        )
        detail = ErrorDetail()
        values = list(chain.from_iterable(zip(storage, lengths, strict=True)))
        code = native(*values, output, len(dest), c.byref(detail))
        if not contiguous and all(n == len(dest) for n in lengths):
            for i, value in enumerate(output):
                dest[i] = value
        check(code, detail)

    invoke.__name__ = name
    invoke.__doc__ = "Write scalar f64 rows to out; failures write NaN and raise with index."
    invoke.__dict__["__signature__"] = signature
    return invoke


EXPORTS = {
    "eccentric_from_mean_batch": factory("eccentric_from_mean_batch", ("mean_anomaly", "e")),
    "true_from_mean_batch": factory("true_from_mean_batch", ("mean_anomaly", "e")),
    "stumpff_c2_batch": factory("stumpff_c2_batch", ("psi",)),
    "cr3bp_angular_rate_batch": factory("cr3bp_angular_rate_batch", ("mu_total", "a")),
}
