"""Table-driven bindings with immutable results and per-call storage."""

import ast
import ctypes as c
from collections.abc import Callable, Sequence
from dataclasses import make_dataclass
from enum import IntEnum
from fractions import Fraction
from inspect import Parameter, Signature
from pathlib import Path
from typing import Any

from ._batch import EXPORTS as BATCH
from ._errors import ERRORS, OrbitError, check
from ._native import DECLARATIONS, PROTOTYPES, ErrorDetail, LibraryNotFoundError
from ._number_types import checked_integer, ratio_parts
from ._tle import CUSTOM, Sgp4, Tle
from ._uncertain import MeasuredTuple, NearLimitWarning

Direction = IntEnum("Direction", {"PROGRADE": 0, "RETROGRADE": 1})

RESULTS = {
    output.__name__.removeprefix("rm_orbit_"): make_dataclass(
        kind, [(name, float) for name, _ in output._fields_], frozen=True
    )
    for kind, output in zip(
        ("Hohmann", "BiElliptic", "J2Rates"),
        (DECLARATIONS[name][1] for name in ("hohmann", "bielliptic", "j2_rates")),
        strict=True,
    )
}


def flatten(value: c.Structure) -> tuple[float, ...]:
    """List every field of a C structure in order, arrays expanded."""
    items: list[float] = []
    for field, kind, *_ in value._fields_:
        item = getattr(value, field)
        items.extend(item) if issubclass(kind, c.Array) else items.append(item)
    return tuple(items)


def build(kind: type, values: Sequence[float]) -> object:
    """Make a C argument from a flat sequence: a 3-array, or a structure in field order."""
    pointee: Any = kind._type_
    flat = list(map(float, values))
    is_struct = issubclass(pointee, c.Structure)
    fields: Any = pointee._fields_ if is_struct else [("", pointee * 3)]
    sizes = [getattr(k, "_length_", 1) for _, k in fields]
    if len(flat) != sum(sizes):
        message = f"expected {sum(sizes)} numbers, got {len(flat)}"
        raise ValueError(message)
    iterator = iter(flat)
    parts = [
        k(*[next(iterator) for _ in range(n)]) if hasattr(k, "_length_") else next(iterator)
        for (_, k), n in zip(fields, sizes, strict=True)
    ]
    return c.byref(pointee(*parts)) if is_struct else parts[0]


COUNTS = {"revs", "days"}


def state_transition(suffix: str) -> Callable:
    """Bind cw_state_transition, which returns 36 numbers, row by row."""
    name = "cw_state_transition" + suffix
    native = PROTOTYPES["rm_orbit_" + name][0]
    kind = c.c_float if suffix else c.c_double

    def invoke(n: float, t: float) -> tuple[float, ...]:
        output, detail = (kind * 36)(), ErrorDetail()
        check(native(n, t, output, c.byref(detail)), detail)
        return tuple(output)

    invoke.__name__ = name
    invoke.__doc__ = f"Compute {name}; L, t, radians. Raises OrbitError on C failure."
    invoke.__annotations__ = {"n": float, "t": float, "return": tuple[float, ...]}
    return invoke


MATRICES = {"cw_state_transition" + suffix: state_transition(suffix) for suffix in ("", "_f32")}


def factory(name: str, params: list[str], output_type: type) -> Callable:
    """Bind inputs in C order, with a fresh output and detail per call."""
    if name in ("cw_state_transition_ratio", "cw_state_transition_i64"):
        output_type = c.c_double * 36
    result = RESULTS.get(output_type.__name__.removeprefix("rm_orbit_").removesuffix("_f32"))
    native = PROTOTYPES["rm_orbit_" + name][0]
    pointers = {
        p
        for p, k in zip(params, native.argtypes, strict=False)
        if isinstance(getattr(k, "_type_", None), type)
    }
    signature = Signature(
        [
            Parameter(
                p,
                Parameter.POSITIONAL_OR_KEYWORD,
                annotation=Sequence[float] if p in pointers else int if p in COUNTS else float,
            )
            for p in params
        ],
        return_annotation=result or float,
    )

    def invoke(*args: float, **kwargs: float) -> object:
        bound = signature.bind(*args, **kwargs)
        for count in COUNTS & bound.arguments.keys():
            value = bound.arguments[count]
            if not isinstance(value, int) or not 0 <= value <= 0xFFFFFFFF:
                message = f"{count} must be an integer in uint32_t range"
                raise ValueError(message)
        values = [
            build(k, v)
            if p in pointers
            else k(*ratio_parts(v))
            if getattr(k, "__name__", "") == "rm_ratio"
            else checked_integer(v)
            if name.endswith("_i64") and k is c.c_int64
            else v
            for (p, v), k in zip(bound.arguments.items(), native.argtypes, strict=False)
        ]
        output: Any = output_type()
        detail = ErrorDetail()
        check(
            native(
                *values, output if isinstance(output, c.Array) else c.byref(output), c.byref(detail)
            ),
            detail,
        )
        if output_type.__name__ == "rm_ratio":
            assert isinstance(output, c.Structure)
            return Fraction(output.num, output.den)
        if result:
            assert isinstance(output, c.Structure)
            return result(*(getattr(output, f) for f, *_ in output._fields_))
        if isinstance(output, c.Array):
            return tuple(output)
        return flatten(output) if hasattr(output, "_fields_") else output.value

    invoke.__name__ = name
    for attr, value in (
        ("__doc__", f"Compute {name}; L, t, radians. Raises OrbitError on C failure."),
    ):
        setattr(invoke, attr, value)
    invoke.__annotations__ = {p: v.annotation for p, v in signature.parameters.items()}
    invoke.__annotations__["return"] = signature.return_annotation
    invoke.__dict__["__signature__"] = signature
    return invoke


PUBLIC = {
    node.name
    for node in ast.parse(Path(__file__).with_name("__init__.pyi").read_text()).body
    if isinstance(node, ast.FunctionDef)
}
EXPORTS = {
    name: factory(name, params, output)
    for name, (params, output) in DECLARATIONS.items()
    if name.removesuffix("_f32") in PUBLIC
    and name not in CUSTOM
    and name not in MATRICES
    and name not in BATCH
}
EXPORTS.update(BATCH)
EXPORTS.update(MATRICES)
EXPORTS.update(CUSTOM)
EXPORTS.update(MeasuredTuple=MeasuredTuple, NearLimitWarning=NearLimitWarning)
EXPORTS.update((cls.__name__, cls) for cls in (*RESULTS.values(), *ERRORS.values(), Tle, Sgp4))
EXPORTS.update(
    Direction=Direction,
    OrbitError=OrbitError,
    LibraryNotFoundError=LibraryNotFoundError,
)
__all__ = list(EXPORTS)  # pyright: ignore[reportUnsupportedDunderAll]
