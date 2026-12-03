"""Table-driven bindings with immutable results and per-call storage."""

import ast
import ctypes as c
from collections.abc import Callable
from dataclasses import make_dataclass
from enum import IntEnum
from inspect import Parameter, Signature
from pathlib import Path

from ._errors import ERRORS, OrbitError, check
from ._native import DECLARATIONS, PROTOTYPES, ErrorDetail, LibraryNotFoundError

Direction = IntEnum("Direction", {"PROGRADE": 0, "RETROGRADE": 1})
RESULTS = {
    output.__name__.removeprefix("rm_orbit_"): make_dataclass(
        kind,
        [(name, float) for name, _ in output._fields_],
        frozen=True,
        namespace={"__module__": "ricemath_orbit"},
    )
    for kind, output in zip(
        ("Hohmann", "BiElliptic", "J2Rates"),
        (DECLARATIONS[name][1] for name in ("hohmann", "bielliptic", "j2_rates")),
        strict=True,
    )
}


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
            result(*(getattr(output, field) for field, _ in output._fields_))
            if result
            else output.value
        )

    for attribute, value in {
        "__name__": name,
        "__qualname__": name,
        "__doc__": f"Compute {name}; L, t, radians. Raises OrbitError on C failure.",
        "__annotations__": {p: v.annotation for p, v in signature.parameters.items()}
        | {"return": signature.return_annotation},
    }.items():
        setattr(invoke, attribute, value)
    invoke.__dict__.update(__signature__=signature)
    return invoke


PUBLIC = {
    node.name
    for node in ast.parse(Path(__file__).with_name("__init__.pyi").read_text()).body
    if isinstance(node, ast.FunctionDef)
}
FUNCTIONS = {
    name: factory(name, params, output)
    for name, (params, output) in DECLARATIONS.items()
    if name in PUBLIC
}
EXPORTS = (
    FUNCTIONS
    | {cls.__name__: cls for cls in RESULTS.values()}
    | {error.__name__: error for error in ERRORS.values()}
)
EXPORTS.update(
    Direction=Direction, OrbitError=OrbitError, LibraryNotFoundError=LibraryNotFoundError
)
__all__: list[str]
globals()["__all__"] = list(EXPORTS)
