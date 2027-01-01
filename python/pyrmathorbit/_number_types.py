"""Checked numeric conversions and dispatch over the generated number-form inventory."""

import math
import sys
from collections.abc import Callable, Iterable, Mapping, Sequence
from fractions import Fraction
from functools import wraps
from inspect import signature
from typing import Any, cast

from ._errors import OrbitError
from ._number_forms_generated import FORMS


def checked_float(value: object) -> object:
    """Convert integers only when binary64 represents them exactly; reject booleans."""
    if isinstance(value, bool):
        message = "bool is not a real-number argument"
        raise TypeError(message)
    if isinstance(value, int | Fraction):
        try:
            rounded = float(value)
        except OverflowError as error:
            message = "number is outside the finite float range"
            raise ValueError(message) from error
        if (
            not math.isfinite(rounded)
            or (isinstance(value, int) and int(rounded) != value)
            or (isinstance(value, Fraction) and value.denominator == 1 and int(rounded) != value)
        ):
            message = "integer cannot be represented exactly as a float"
            raise ValueError(message)
        return rounded
    return value


def ratio_parts(value: object) -> tuple[int, int]:
    """Check a Python exact number before constructing the signed 64-bit C ratio."""
    if isinstance(value, bool) or not isinstance(value, int | Fraction):
        message = "ratio arguments must be int or fractions.Fraction, not bool"
        raise TypeError(message)
    fraction = Fraction(value)
    if not -(2**63) <= fraction.numerator < 2**63 or not 0 < fraction.denominator < 2**63:
        message = "ratio numerator and denominator must fit signed 64-bit integers"
        raise ValueError(message)
    return fraction.numerator, fraction.denominator


def checked_integer(value: object) -> int:
    """Check an explicit integer form before ctypes can wrap it modulo 2^64."""
    if isinstance(value, bool) or not isinstance(value, int):
        message = "integer arguments must be int, not bool"
        raise TypeError(message)
    if not -(2**63) <= value < 2**63:
        message = "integer must fit signed 64-bit storage"
        raise ValueError(message)
    return value


def leaves(value: object) -> list[object]:
    """Flatten numeric sequence arguments for type selection, without importing NumPy."""
    if isinstance(value, Sequence) and not isinstance(value, str | bytes | bytearray):
        return [item for part in value for item in leaves(part)]
    # NumPy arrays are not registered as Sequence, but their existing bindings accept them.
    if type(value).__module__.startswith("numpy") and getattr(value, "ndim", 0) > 0:
        return [item for part in cast("Iterable[object]", value) for item in leaves(part)]
    return [value]


def convert_sequence(value: object) -> object:
    """Check the real members of an existing flat sequence binding."""
    parts = leaves(value)
    if not any(isinstance(item, int | Fraction) for item in parts):
        return value
    return [checked_float(item) for item in parts]


def wrap(
    name: str,
    plain: Callable,
    namespace: Mapping[str, Any],
    translate: Callable[[OrbitError], BaseException],
) -> Callable:
    """Select existing C forms while retaining the original backend for plain floats."""
    base = name.removesuffix("_f32")
    row = FORMS[base]
    sig = signature(plain)

    @wraps(plain)
    def call(*args: object, **kwargs: object) -> object:
        bound = sig.bind(*args, **kwargs)
        values = list(bound.arguments.values())
        numeric = [v for i in row["reals"] + row["arrays"] for v in leaves(values[i])]
        if any(isinstance(v, bool) for v in numeric):
            message = "bool is not a real-number argument"
            raise TypeError(message)
        numpy = sys.modules.get("numpy")
        single = getattr(numpy, "float32", ())
        all_single = bool(numeric) and all(isinstance(v, single) for v in numeric)
        target = plain
        if not name.endswith("_f32") and all_single and row["f32"] != "-":
            target = namespace[base + "_f32"]
        elif (
            not name.endswith("_f32")
            and row["ratio"] != "-"
            and any(isinstance(v, int | Fraction) for v in numeric)
            and all(isinstance(v, int | Fraction) for v in numeric)
        ):
            target = namespace[base + "_ratio"]
        else:
            for i in row["reals"]:
                values[i] = checked_float(values[i])
            for i in row["arrays"]:
                values[i] = convert_sequence(values[i])
        try:
            return target(*values)
        except OrbitError as error:
            raise translate(error) from None

    # Preserve the backend introspection contract used by the measured wrapper.
    call.__wrapped__ = getattr(plain, "__wrapped__", plain)
    return call


def install(namespace: dict[str, Any], translate: Callable[[OrbitError], BaseException]) -> None:
    """Install generated forms after backend selection and measured-number support."""
    original = dict(namespace)
    for base, row in FORMS.items():
        for name in (base, base + "_f32") if row["f32"] != "-" else (base,):
            namespace[name] = wrap(name, original[name], original, translate)
