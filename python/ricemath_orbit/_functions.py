"""Table-driven bindings with immutable results and per-call storage."""

import ast
import ctypes as c
from collections.abc import Callable
from dataclasses import dataclass
from enum import IntEnum
from inspect import Parameter, Signature
from pathlib import Path

from ._errors import ERRORS, OrbitError, check
from ._native import DECLARATIONS, PROTOTYPES, ErrorDetail, LibraryNotFoundError

Direction = IntEnum("Direction", {"PROGRADE": 0, "RETROGRADE": 1})


@dataclass(frozen=True)
class Hohmann:
    """Transfer burns and flight time."""

    dv1: float
    dv2: float
    tof: float


@dataclass(frozen=True)
class BiElliptic(Hohmann):
    """Bi-elliptic transfer burns and flight time."""

    dv3: float


@dataclass(frozen=True)
class J2Rates:
    """Secular angular rates."""

    raan_dot: float
    argp_dot: float
    mean_anomaly_dot: float


RESULTS = dict(
    zip(
        ("hohmann_result", "bielliptic_result", "j2_rates_result"),
        (Hohmann, BiElliptic, J2Rates),
        strict=True,
    )
)


def factory(name: str, params: list[str], output_type: type) -> Callable:
    """Bind scalar inputs in C order, with a fresh output and detail per call."""
    result = RESULTS.get(output_type.__name__.removeprefix("rm_orbit_").removesuffix("_f32"))
    signature = Signature(
        [
            Parameter(p, Parameter.POSITIONAL_OR_KEYWORD, annotation=int if p == "revs" else float)
            for p in params
        ],
        return_annotation=result or float,
    )

    native = PROTOTYPES["rm_orbit_" + name][0]

    def invoke(*args: float, **kwargs: float) -> object:
        bound = signature.bind(*args, **kwargs)
        revs = bound.arguments.get("revs", 0)
        if not isinstance(revs, int) or not 0 <= revs <= 0xFFFFFFFF:
            message = "revs must be an integer in uint32_t range"
            raise ValueError(message)
        output, detail = output_type(), ErrorDetail()
        status = native(*bound.arguments.values(), c.byref(output), c.byref(detail))
        check(status, detail)
        return (
            result(**{field: getattr(output, field) for field, _ in output._fields_})
            if result
            else output.value
        )

    invoke.__name__ = invoke.__qualname__ = name
    invoke.__doc__ = f"Compute {name}; L, t, radians. Raises OrbitError on C failure."
    invoke.__dict__["__signature__"] = signature
    return invoke


PUBLIC = {
    node.name
    for node in ast.parse(Path(__file__).with_name("__init__.pyi").read_text()).body
    if isinstance(node, ast.FunctionDef)
}
EXPORTS = {
    name + suffix: factory(name + suffix, *DECLARATIONS[name + suffix])
    for name in PUBLIC
    for suffix in ("", "_f32")
}
EXPORTS.update((cls.__name__, cls) for cls in (*RESULTS.values(), *ERRORS.values()))
EXPORTS.update(
    Direction=Direction, OrbitError=OrbitError, LibraryNotFoundError=LibraryNotFoundError
)
__all__: list[str]
globals()["__all__"] = list(EXPORTS)
