"""Table-driven scalar bindings and immutable result values."""

import ctypes as c
from collections.abc import Callable
from dataclasses import dataclass
from enum import IntEnum
from inspect import Parameter, Signature

from ._errors import ERRORS, OrbitError, check
from ._native import DECLARATIONS, PROTOTYPES, ErrorDetail, LibraryNotFoundError


class Direction(IntEnum):
    """C orbit direction codes."""

    PROGRADE = 0
    RETROGRADE = 1


@dataclass(frozen=True)
class Hohmann:
    """Transfer burns and time in L/t and t."""

    dv1: float
    dv2: float
    tof: float


@dataclass(frozen=True)
class BiElliptic:
    """Three transfer burns and time in L/t and t."""

    dv1: float
    dv2: float
    dv3: float
    tof: float


@dataclass(frozen=True)
class J2Rates:
    """Secular rates in radians/t."""

    raan_dot: float
    argp_dot: float
    mean_anomaly_dot: float


RESULTS = {cls.__name__: cls for cls in (Hohmann, BiElliptic, J2Rates)}
FUNCTIONS = {}


def factory(name: str, params: str, result: str) -> Callable:
    """Build a binding with Python argument validation and per-call storage."""
    signature = Signature(
        [
            Parameter(
                param, Parameter.POSITIONAL_OR_KEYWORD, annotation=int if param == "revs" else float
            )
            for param in params.split()
        ],
        return_annotation=RESULTS.get(result, float),
    )
    native, output_type = PROTOTYPES["rm_orbit_" + name]

    def invoke(*args: float, **kwargs: float) -> object:
        bound = signature.bind(*args, **kwargs)
        if "revs" in bound.arguments:
            revs = bound.arguments["revs"]
            if not isinstance(revs, int) or not 0 <= revs <= 0xFFFFFFFF:
                message = "revs must be an integer in uint32_t range"
                raise ValueError(message)
        output, detail = output_type(), ErrorDetail()
        check(native(*bound.arguments.values(), c.byref(output), c.byref(detail)), detail)
        return (
            RESULTS[result](*(getattr(output, field) for field, _ in output._fields_))
            if result in RESULTS
            else output.value
        )

    invoke.__dict__.update(__signature__=signature)
    for attribute, value in {
        "__name__": name,
        "__qualname__": name,
        "__doc__": f"Compute {name}; L, t, radians. Raises OrbitError on C failure.",
        "__annotations__": {p: v.annotation for p, v in signature.parameters.items()}
        | {"return": signature.return_annotation},
    }.items():
        setattr(invoke, attribute, value)
    return invoke


for _name, _params, _kinds, _result in DECLARATIONS:
    if "*" not in _kinds and _name != "universal_anomaly":
        for _suffix in ("", "_f32"):
            FUNCTIONS[_name + _suffix] = factory(_name + _suffix, _params, _result)

EXPORTS = FUNCTIONS | RESULTS | {error.__name__: error for error in ERRORS.values()}
EXPORTS.update(
    Direction=Direction, OrbitError=OrbitError, LibraryNotFoundError=LibraryNotFoundError
)
__all__ = list(EXPORTS)
