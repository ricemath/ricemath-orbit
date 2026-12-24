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
REJECTED = [
    "state_to_classical",
    "state_to_equinoctial",
    "classical_to_equinoctial",
    "equinoctial_to_classical",
    "propagate",
    "lambert",
    "lambert_multi",
    "lambert_izzo",
    "lambert_izzo_multi",
    "lambert_min_energy",
    "lambert_parabolic_time",
    "add",
    "sub",
    "scale",
    "dot",
    "cross",
    "norm",
]


class NearLimitWarning(UserWarning):
    """An input is within two standard deviations of a limit; the result is still valid."""


class MeasuredTuple(Sequence):
    """Flat results of a measured call; `unavailable` maps a lost field name to its reason."""

    def __init__(self, values: Sequence[object], unavailable: Mapping[str, str]) -> None:
        """Hold the values and the reasons together."""
        self.values, self.unavailable = tuple(values), dict(unavailable)

    def __getitem__(self, index: int | slice) -> object:
        """Give one value or a slice, as a tuple does."""
        return self.values[index]

    def __len__(self) -> int:
        """Count the values."""
        return len(self.values)

    def __eq__(self, other: object) -> bool:
        """Compare with a tuple or another result by value."""
        return self.values == (other.values if isinstance(other, MeasuredTuple) else other)

    __hash__ = None  # type: ignore[assignment]

    def __repr__(self) -> str:
        """Show the reasons when a field is lost."""
        text = repr(self.values)
        return f"{text} unavailable={self.unavailable}" if self.unavailable else text


def is_number(value: object) -> bool:
    """Tell whether a value is a plain number."""
    return isinstance(value, int | float)


def is_measured(value: object) -> bool:
    """Tell whether a value carries `nominal` and `std_dev` (looked at only after a failure)."""
    return not is_number(value) and hasattr(value, "nominal") and hasattr(value, "std_dev")


def fault(position: int, name: str, reason: str) -> OrbitError:
    """Make the binding's invalid-input error for a caller object that cannot be used."""
    detail = ErrorDetail()
    detail.field, detail.reason = name.encode()[:63], reason.encode()[:127]
    return ERRORS[1](1 + 256 * (position + 1), detail)


def flatten(bound: Mapping[str, Any]) -> tuple[list[object], list[str]]:
    """List scalar arguments in C order, with a name for each; `revs` stays out."""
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


def correlation(items: list[object], sds: list[float]) -> list[float] | None:
    """Row-major correlation of the inputs, or None when they are independent."""
    n = len(items)
    matrix = [1.0 if i == j else 0.0 for i in range(n) for j in range(n)]
    linked = False
    for i in range(n):
        for j in range(i + 1, n):
            a, b = items[i], items[j]
            if not (is_measured(a) and is_measured(b) and sds[i] > 0 and sds[j] > 0):
                continue
            rho = 1.0 if a is b else 0.0
            if a is not b and callable(getattr(a, "covariance", None)):
                rho = float(a.covariance(b) or 0.0) / (sds[i] * sds[j])
            if rho != 0.0:
                matrix[i * n + j] = matrix[j * n + i] = rho
                linked = True
    return matrix if linked else None


def native_propagate(name: str, *, single: bool) -> Callable:
    """Find the C `_propagate` export of a function and set its argument types."""
    base = name.removesuffix("_f32")
    export = getattr(LIB, f"rm_orbit_{base}_propagate{'' if single else '_f32'}")
    pointer = c.POINTER(c.c_double if single else c.c_float)
    revs = [c.c_uint32] if base == "phasing" else []
    export.argtypes = [
        *(pointer, pointer, pointer),
        *revs,
        *(pointer, pointer, c.POINTER(c.c_int32), pointer, c.POINTER(ErrorDetail)),
    ]
    export.restype = c.c_int32
    return export


def numbers_of(
    name: str,
    items: list[object],
    names: list[str],
    translate: Callable[[OrbitError], BaseException],
) -> tuple[list[float], list[float]]:
    """Read the nominal value and deviation of each input."""
    nominals, sds = [], []
    for position, (item, label) in enumerate(zip(items, names, strict=True)):
        try:
            nominals.append(float(item.nominal if is_measured(item) else item))  # type: ignore[attr-defined]
            sds.append(float(item.std_dev) if is_measured(item) else 0.0)  # type: ignore[attr-defined]
        except (TypeError, ValueError):
            message = f"{name}: input {label} is not a number or a measured number"
            raise translate(fault(position, label, message)) from None
    return nominals, sds


def run_native(
    name: str,
    bound: Mapping[str, Any],
    sizes: tuple[int, int],
    data: tuple[list[float], list[float], list[float] | None],
    translate: Callable[[OrbitError], BaseException],
) -> tuple[Any, Any, Any]:
    """Call C once; return the values, notes and gradient rows."""
    single = not name.endswith("_f32")
    kind = c.c_double if single else c.c_float
    n, outputs = sizes
    nominals, sds, corr = data
    out_value, out_sd = (kind * outputs)(), (kind * outputs)()
    out_note, out_grad = (c.c_int32 * outputs)(), (kind * (outputs * n))()
    detail = ErrorDetail()
    args = [(kind * n)(*nominals), (kind * n)(*sds), (kind * (n * n))(*corr) if corr else None]
    if name.removesuffix("_f32") == "phasing":
        args.append(bound["revs"])
    export = native_propagate(name, single=single)
    try:
        check(export(*args, out_value, out_sd, out_note, out_grad, c.byref(detail)), detail)
    except OrbitError as error:
        raise translate(error) from None
    return out_value, out_note, out_grad


def measured_call(
    name: str,
    bound: Mapping[str, Any],
    record: type | None,
    translate: Callable[[OrbitError], BaseException],
) -> object:
    """Evaluate one measured call: C gives value and gradient, caller operators carry the rest."""
    base = name.removesuffix("_f32")
    items, names = flatten(bound)
    nominals, sds = numbers_of(name, items, names, translate)
    n = len(items)
    labels = (
        [f.name for f in fields(record) if f.name != "unavailable"]
        if record
        else list(TUPLES.get(base, (base,)))
    )
    corr = correlation(items, sds)
    value, notes, grad = run_native(name, bound, (n, len(labels)), (nominals, sds, corr), translate)
    result, lost, positions = [], {}, set()
    for k, label in enumerate(labels):
        kind = notes[k] % 256
        if kind == NOTE_NEAR_LIMIT:
            positions.add(notes[k] // 256 - 1)
        if kind == NOTE_UNAVAILABLE:
            lost[label] = LIB.rm_orbit_note_text(notes[k]).decode()
            result.append(None)
            continue
        total: Any = value[k]
        for i, item in enumerate(items):
            if is_measured(item):
                total = total + grad[k * n + i] * (item - item.nominal)  # type: ignore[attr-defined]
        result.append(total)
    for position in sorted(positions):
        message = f"{name}: input {names[position]} is within 2 standard deviations of a limit"
        warnings.warn(message, NearLimitWarning, stacklevel=4)
    if record:
        return record(**dict(zip(labels, result, strict=True)), unavailable=lost)
    return MeasuredTuple(result, lost) if base in TUPLES else result[0]


def with_unavailable(plain: type) -> type:
    """Make a result class like the plain one, with a field `unavailable`."""
    body = {
        "__annotations__": {"unavailable": dict},
        "unavailable": field(default_factory=dict, compare=False),
        "__module__": plain.__module__,
    }
    return dataclass(frozen=True)(type(plain.__name__, (plain,), body))


def wrap(
    name: str,
    plain: Callable,
    records: Mapping[str, type],
    translate: Callable[[OrbitError], BaseException],
) -> Callable:
    """Add the measured path behind a plain function; the plain call itself is unchanged."""
    base = name.removesuffix("_f32")
    sig: Signature = signature(plain)
    record = with_unavailable(records[RECORDS[base]]) if base in RECORDS else None

    @wraps(plain)
    def call(*args: object, **kwargs: object) -> object:
        try:
            return plain(*args, **kwargs)
        except (TypeError, c.ArgumentError) as failure:
            try:
                bound = sig.bind(*args, **kwargs).arguments
            except TypeError:
                raise failure from None
            items, names = flatten(bound)
            hits = [label for item, label in zip(items, names, strict=True) if is_measured(item)]
            if not hits:
                raise failure from None
            if base in REJECTED:
                message = f"{name} takes plain numbers only; {hits[0]} is a measured number"
                raise TypeError(message) from None
            return measured_call(name, bound, record, translate)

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
