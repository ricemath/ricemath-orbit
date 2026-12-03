"""Table-driven bindings with immutable results and per-call storage."""

import ctypes as c
from collections.abc import Callable
from dataclasses import make_dataclass
from enum import IntEnum
from inspect import Parameter, Signature

from ._errors import ERRORS, OrbitError, check
from ._native import DECLARATIONS, PROTOTYPES, ErrorDetail, LibraryNotFoundError

Direction = IntEnum("Direction", {"PROGRADE": 0, "RETROGRADE": 1})
RESULTS = {
    kind: make_dataclass(kind, [(name, float) for name, _ in output._fields_], frozen=True)
    for kind, output in zip(
        ("Hohmann", "BiElliptic", "J2Rates"),
        (DECLARATIONS[name][1] for name in ("hohmann", "bielliptic", "j2_rates")),
        strict=True,
    )
}


def factory(name: str, params: list[str], output_type: type) -> Callable:
    """Bind scalar inputs in C order, with a fresh output and detail per call."""
    result = next(
        (
            cls
            for cls in RESULTS.values()
            if cls.__name__.lower() in output_type.__name__.replace("_", "")
        ),
        None,
    )
    signature = Signature(
        [
            Parameter(p, Parameter.POSITIONAL_OR_KEYWORD, annotation=int if p == "revs" else float)
            for p in params
        ],
        return_annotation=result or float,
    )

    def invoke(*args: float, **kwargs: float) -> object:
        bound = signature.bind(*args, **kwargs)
        revs = bound.arguments.get("revs", 0)
        if not isinstance(revs, int) or not 0 <= revs <= 0xFFFFFFFF:
            message = "revs must be an integer in uint32_t range"
            raise ValueError(message)
        output, detail = output_type(), ErrorDetail()
        check(
            PROTOTYPES["rm_orbit_" + name][0](
                *bound.arguments.values(), c.byref(output), c.byref(detail)
            ),
            detail,
        )
        return (
            result(*(getattr(output, field) for field, _ in output._fields_))
            if result
            else output.value
        )

    for attribute, value in {
        "__name__": name,
        "__qualname__": name,
        "__doc__": f"Compute {name}; L, t, radians. Raises OrbitError on C failure.",
    }.items():
        setattr(invoke, attribute, value)
    invoke.__dict__.update(__signature__=signature)
    return invoke


FUNCTIONS = {
    name: factory(name, params, output)
    for name, (params, output) in DECLARATIONS.items()
    if name.removesuffix("_f32") not in {"universal_anomaly", "lambert"}
    and all(
        kind in (c.c_double, c.c_float, c.c_uint32)
        for kind in PROTOTYPES["rm_orbit_" + name][0].argtypes[:-2]
    )
}
EXPORTS = FUNCTIONS | RESULTS | {error.__name__: error for error in ERRORS.values()}
EXPORTS.update(
    Direction=Direction, OrbitError=OrbitError, LibraryNotFoundError=LibraryNotFoundError
)
__all__: list[str]
globals()["__all__"] = list(EXPORTS)
