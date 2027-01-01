"""C ABI mirrors derived from the repository's generated header."""

import ctypes as c
import importlib
import importlib.util
import os
import re
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The configured library or repository build could not be loaded."""


def _module_file() -> str | None:
    """Return the path of the pyo3 module file, found without importing it."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    return None if spec is None else spec.origin


def load() -> c.CDLL:
    """Load the explicit override, else the wheel's _lib/ copy, else the repository build."""
    suffix = {"win32": ".dll", "darwin": ".dylib"}.get(sys.platform, ".so")
    filename = ("" if sys.platform == "win32" else "lib") + "ricemath_orbit_capi" + suffix
    bundled = Path(__file__).resolve().parent / "_lib" / filename
    default = Path(__file__).resolve().parents[2] / "target/release" / filename
    override = os.environ.get("RICEMATH_ORBIT_LIB")
    # An explicit override is the only candidate, so a wrong path never loads another file.
    candidates = [override] if override is not None else [str(bundled), str(default)]
    module = _module_file()
    if override is None and module is not None:
        # Last place: the pyo3 module file exports the same C functions (no import is needed).
        candidates.append(module)
    failures: list[OSError] = []
    for candidate in candidates:
        try:
            return c.CDLL(candidate)
        except OSError as error:
            failures.append(error)
    message = (
        f"Library not found: RICEMATH_ORBIT_LIB={override!r}; installed wheel={bundled}; "
        f"repository build={default}; pyo3 module file={_module_file()}"
    )
    raise LibraryNotFoundError(message) from failures[-1]


def header() -> str:
    """Read the C header from the wheel's _lib/ copy, else the repository, else the pyo3 module."""
    bundled = Path(__file__).resolve().parent / "_lib/ricemath_orbit.h"
    if bundled.is_file():
        return bundled.read_text()
    repository = Path(__file__).resolve().parents[2] / "capi/include/ricemath_orbit.h"
    if repository.is_file():
        return repository.read_text()
    return importlib.import_module(f"{__package__}._native_pyo3").C_HEADER


# Keep declarations in the header's C export order, including fixed functions.
LIB = load()
TYPES: dict = dict(
    zip(
        ["int32_t", "uint32_t", "uint64_t", "uint8_t", "double", "float", "char"],
        (c.c_int32, c.c_uint32, c.c_uint64, c.c_uint8, c.c_double, c.c_float, c.c_char),
        strict=True,
    )
)
TYPES["int64_t"] = c.c_int64
HEADER = header()
for _body, _name in re.findall(r"typedef struct \{ (.*?) \} (\w+);", HEADER):
    _fields = [
        (field, TYPES[kind] * int(size) if size else TYPES[kind])
        for kind, field, size in re.findall(r"(\w+) (\w+)(?:\[(\d+)\])?;", _body)
    ]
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
    _function.argtypes = _kinds
    for attr, value in (("restype", c.c_int32 if _return.strip() == "int32_t" else c.c_char_p),):
        setattr(_function, attr, value)
    _output = _kinds[-2]._type_ if _params[-1:] == ["detail"] else None
    PROTOTYPES[_name] = (_function, _output)
    if _output is not None:
        DECLARATIONS[_name.removeprefix("rm_orbit_")] = (_params[:-2], _output)
