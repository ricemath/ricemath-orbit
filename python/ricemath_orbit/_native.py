"""C ABI mirrors derived from the repository's generated header."""

import ctypes as c
import os
import re
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The configured library or repository build could not be loaded."""


def load() -> c.CDLL:
    """Load the explicit override, or the repository release build."""
    filename = (
        "ricemath_orbit_capi.dll"
        if sys.platform == "win32"
        else "libricemath_orbit_capi" + (".dylib" if sys.platform == "darwin" else ".so")
    )
    default = Path(__file__).resolve().parents[2] / "target/release" / filename
    override = os.environ.get("RICEMATH_ORBIT_LIB")
    try:
        return c.CDLL(override if override is not None else str(default))
    except OSError as error:
        message = f"Library not found: RICEMATH_ORBIT_LIB={override!r}; repository build={default}"
        raise LibraryNotFoundError(message) from error


# Keep declarations in the header's C export order, including fixed functions.
LIB = load()
TYPES = dict(
    zip(
        ("int32_t", "uint32_t", "uint64_t", "double", "float", "char"),
        (c.c_int32, c.c_uint32, c.c_uint64, c.c_double, c.c_float, c.c_char),
        strict=True,
    )
)
HEADER = (Path(__file__).resolve().parents[2] / "capi/include/ricemath_orbit.h").read_text()
for _body, _name in re.findall(r"typedef struct \{ (.*?) \} (\w+);", HEADER):
    _fields = []
    for _kind, _field, _size in re.findall(r"(\w+) (\w+)(?:\[(\d+)\])?;", _body):
        _fields.append((_field, TYPES[_kind] * int(_size) if _size else TYPES[_kind]))
    TYPES[_name] = type(_name, (c.Structure,), {"_fields_": _fields})
ErrorDetail = TYPES["rm_orbit_error_detail"]
PROTOTYPES = {}
DECLARATIONS = {}
for _return, _name, _args in re.findall(
    r"^(int32_t |const char \*)(rm_orbit_\w+)\((.*?)\);", HEADER, re.MULTILINE
):
    _kinds, _params = [], []
    for _arg in _args.split(", "):
        if _arg == "void":
            continue
        _kind, _param = _arg.removeprefix("const ").rsplit(" ", 1)
        _pointer = _param.startswith("*")
        _kinds.append(c.POINTER(TYPES[_kind]) if _pointer else TYPES[_kind])
        _params.append(_param.lstrip("*"))
    _function = getattr(LIB, _name)
    for _attribute, _value in (
        ("argtypes", _kinds),
        ("restype", c.c_int32 if _return.strip() == "int32_t" else c.c_char_p),
    ):
        setattr(_function, _attribute, _value)
    _output = _kinds[-2]._type_ if _params[-1:] == ["detail"] else None
    PROTOTYPES[_name] = (_function, _output)
    if _output is not None:
        DECLARATIONS[_name.removeprefix("rm_orbit_")] = (_params[:-2], _output)
