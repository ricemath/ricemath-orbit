"""Measured inputs for the plain functions: used only after the plain call finds a non-number."""

import ctypes as c
import warnings
from collections.abc import Callable, Mapping, Sequence
from dataclasses import dataclass, field, fields
from functools import wraps
from inspect import Signature, signature
from typing import Any

from ._errors import ERRORS, OrbitError, check
from ._native import LIB, ErrorDetail

NOTE_NEAR_LIMIT, NOTE_UNAVAILABLE = 1, 2
LIB.rm_orbit_note_text.argtypes = [c.c_int32]
LIB.rm_orbit_note_text.restype = c.c_char_p

STATE = ("r[0]", "r[1]", "r[2]", "v[0]", "v[1]", "v[2]")
CLASSICAL = ("p", "e", "i", "raan", "argp", "nu")
DELAUNAY = ("big_l", "big_g", "big_h", "l", "g", "h")
TUPLES = {
    "classical_to_state": STATE,
    "equinoctial_to_state": STATE,
    "classical_to_delaunay": DELAUNAY,
    "delaunay_to_classical": CLASSICAL,
    "propagate_j2_secular": CLASSICAL,
}
RECORDS = {
    "hohmann": "Hohmann",
    "phasing": "Hohmann",
    "bielliptic": "BiElliptic",
    "j2_rates": "J2Rates",
}
# Functions that take arrays or records of arrays: they never accept a measured number.
REJECTED = (
    "state_to_classical state_to_equinoctial classical_to_equinoctial equinoctial_to_classical "
    "propagate lambert lambert_multi lambert_izzo lambert_izzo_multi lambert_min_energy "
    "lambert_parabolic_time add sub scale dot cross norm"
).split()


class NearLimitWarning(UserWarning):
    """An input is within two standard deviations of a limit; the result is still valid."""


class MeasuredTuple(tuple):
    """Flat results of a measured call; `unavailable` maps a lost field name to its reason."""

    unavailable: dict[str, str]

    def __new__(cls, values: Sequence[object], unavailable: Mapping[str, str]) -> "MeasuredTuple":
        """Hold the values and the reasons together."""
        self = super().__new__(cls, values)
        self.unavailable = dict(unavailable)
        return self

    def __repr__(self) -> str:
        """Show the reasons when a field is lost."""
        text = super().__repr__()
        return f"{text} unavailable={self.unavailable}" if self.unavailable else text


def _is_number(value: object) -> bool:
    return isinstance(value, int | float)


def _is_measured(value: object) -> bool:
    return not _is_number(value) and hasattr(value, "nominal") and hasattr(value, "std_dev")


def _fault(position: int, name: str, reason: str, kind: int = 1) -> OrbitError:
    """Make the binding's error for a caller object that cannot be used."""
    detail = ErrorDetail()
    detail.field, detail.reason = name.encode()[:63], reason.encode()[:127]
    return ERRORS[kind](kind + 256 * (position + 1), detail)


def _flatten(bound: Mapping[str, Any]) -> tuple[list[object], list[str]]:
    values: list[object] = []
    names: list[str] = []
    for key, value in bound.items():
        if key == "revs":
            continue
        if isinstance(value, Sequence) and not isinstance(value, str):
            values.extend(value)
            names.extend(f"{key}[{k}]" for k in range(len(value)))
        else:
            values.append(value)
            names.append(key)
    return values, names


def _correlation(items: list[object], sds: list[float]) -> list[float] | None:
    """Row-major correlation of the inputs, or None when they are independent."""
    n = len(items)
    matrix = [1.0 if i == j else 0.0 for i in range(n) for j in range(n)]
    linked = False
    for i in range(n):
        for j in range(i + 1, n):
            a, b = items[i], items[j]
            if not (_is_measured(a) and _is_measured(b)):
                continue
            rho = 0.0
            if a is b:
                rho = 1.0 if sds[i] > 0 else 0.0
            elif callable(getattr(a, "covariance", None)) and sds[i] > 0 and sds[j] > 0:
                rho = float(a.covariance(b) or 0.0) / (sds[i] * sds[j])
            if rho != 0.0:
                matrix[i * n + j] = matrix[j * n + i] = rho
                linked = True
    return matrix if linked else None


def native_propagate(name: str, single: bool) -> Callable:
    """The C `_propagate` export for a function name, with its argument types set."""
    base = name.removesuffix("_f32")
    export = getattr(LIB, f"rm_orbit_{base}_propagate{'' if single else '_f32'}")
    kind = c.c_double if single else c.c_float
    pointer = c.POINTER(kind)
    revs = [c.c_uint32] if base == "phasing" else []
    export.argtypes = [
        pointer, pointer, pointer, *revs, pointer, pointer, c.POINTER(c.c_int32), pointer,
        c.POINTER(ErrorDetail),
    ]  # fmt: skip
    export.restype = c.c_int32
    return export


def measured_call(
    name: str,
    sig: Signature,
    bound: Mapping[str, Any],
    record: type | None,
    translate: Callable[[OrbitError], BaseException],
) -> object:
    """Evaluate one measured call: C gives value and gradient, caller operators carry the rest."""
    single = not name.endswith("_f32")
    base = name.removesuffix("_f32")
    items, names = _flatten(bound)
    nominals, sds = [], []
    for position, (item, label) in enumerate(zip(items, names, strict=True)):
        try:
            if _is_number(item):
                nominals.append(float(item))
                sds.append(0.0)
            elif _is_measured(item):
                nominals.append(float(item.nominal))
                sds.append(float(item.std_dev))
            else:
                raise TypeError
        except (TypeError, ValueError):
            message = f"{name}: input {label} is not a number or a measured number"
            raise translate(_fault(position, label, message)) from None
    n = len(items)
    outputs = len(fields(record)) - 1 if record else 6 if base in TUPLES else 1
    kind = c.c_double if single else c.c_float
    corr = _correlation(items, sds)
    export = native_propagate(name, single)
    out_value, out_sd = (kind * outputs)(), (kind * outputs)()
    out_note, out_grad = (c.c_int32 * outputs)(), (kind * (outputs * n))()
    detail = ErrorDetail()
    args = [
        (kind * n)(*nominals), (kind * n)(*sds), (kind * (n * n))(*corr) if corr else None,
    ]  # fmt: skip
    if base == "phasing":
        args.append(bound["revs"])
    try:
        check(
            export(*args, out_value, out_sd, out_note, out_grad, c.byref(detail)),
            detail,
        )
    except OrbitError as error:
        raise translate(error) from None
    labels = (
        [f.name for f in fields(record) if f.name != "unavailable"]
        if record
        else TUPLES.get(base, (base,))
    )
    result, lost, positions = [], {}, set()
    for k in range(outputs):
        note = out_note[k]
        if note % 256 == NOTE_NEAR_LIMIT:
            positions.add(note // 256 - 1)
        if note % 256 == NOTE_UNAVAILABLE:
            lost[labels[k]] = LIB.rm_orbit_note_text(note).decode()
            result.append(None)
            continue
        total: Any = out_value[k]
        for i, item in enumerate(items):
            if _is_measured(item):
                total = total + out_grad[k * n + i] * (item - item.nominal)
        result.append(total)
    for position in sorted(positions):
        message = f"{name}: input {names[position]} is within 2 standard deviations of a limit"
        warnings.warn(message, NearLimitWarning, stacklevel=4)
    if record:
        return record(**dict(zip(labels, result, strict=True)), unavailable=lost)
    if base in TUPLES:
        return MeasuredTuple(result, lost)
    return result[0]


def with_unavailable(plain: type) -> type:
    """A result class like the plain one, with a field `unavailable`."""
    extra = dataclass(frozen=True)(
        type(
            plain.__name__,
            (plain,),
            {
                "__annotations__": {"unavailable": dict},
                "unavailable": field(default_factory=dict, compare=False),
                "__module__": plain.__module__,
            },
        )  # fmt: skip
    )
    return extra


def wrap(
    name: str,
    plain: Callable,
    records: Mapping[str, type],
    translate: Callable[[OrbitError], BaseException],
) -> Callable:
    """Add the measured path behind a plain function; the plain call itself is unchanged."""
    base = name.removesuffix("_f32")
    sig = signature(plain)
    rejects = base in REJECTED
    record = None
    if base in RECORDS:
        record = with_unavailable(records[RECORDS[base]])

    @wraps(plain)
    def call(*args: object, **kwargs: object) -> object:
        try:
            return plain(*args, **kwargs)
        except (TypeError, c.ArgumentError) as failure:
            try:
                bound = sig.bind(*args, **kwargs).arguments
            except TypeError:
                raise failure from None
            items, names = _flatten(bound)
            hits = [label for item, label in zip(items, names, strict=True) if _is_measured(item)]
            if not hits:
                raise failure from None
            if rejects:
                message = f"{name} takes plain numbers only; {hits[0]} is a measured number"
                raise TypeError(message) from None
            return measured_call(name, sig, bound, record, translate)

    return call


def install(
    namespace: dict[str, Any],
    records: Mapping[str, type],
    translate: Callable[[OrbitError], BaseException],
) -> None:
    """Wrap every function that has a `_propagate` export, plus the array functions."""
    for name in list(namespace):
        base = name.removesuffix("_f32")
        if not callable(namespace[name]) or not name.islower():
            continue
        if base in REJECTED or hasattr(LIB, f"rm_orbit_{base}_propagate"):
            namespace[name] = wrap(name, namespace[name], records, translate)


__all__ = ["MeasuredTuple", "NearLimitWarning", "install"]
