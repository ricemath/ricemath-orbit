"""Given `pyrmathorbit._native_pyo3` cannot be imported, `import pyrmathorbit` uses the ctypes layer."""

import importlib
import sys
from types import ModuleType

import pyrmathorbit


def blocked_import() -> ModuleType:
    """Import a fresh pyrmathorbit with the pyo3 module blocked, then restore the old modules."""
    saved = {n: m for n, m in sys.modules.items() if n.split(".")[0] == "pyrmathorbit"}
    for name in saved:
        del sys.modules[name]
    # A None entry in sys.modules makes the import raise ImportError, as on a platform
    # with no compiled module.
    sys.modules["pyrmathorbit._native_pyo3"] = None  # type: ignore[assignment]
    try:
        return importlib.import_module("pyrmathorbit")
    finally:
        for name in [n for n in sys.modules if n.split(".")[0] == "pyrmathorbit"]:
            del sys.modules[name]
        sys.modules.update(saved)


def test_fallback_uses_ctypes_with_same_names() -> None:
    """Given no pyo3 module, when pyrmathorbit is imported, then ctypes answers with the same names."""
    fallback = blocked_import()
    assert fallback.BACKEND == "ctypes"
    assert fallback.stumpff_c2.__module__ == "pyrmathorbit._functions"
    assert fallback.OrbitError.__module__ == "pyrmathorbit._errors"
    assert fallback.__all__ == pyrmathorbit.__all__
    for name in pyrmathorbit.__all__:
        assert callable(getattr(fallback, name)) == callable(getattr(pyrmathorbit, name)), name


def test_backend_names_the_module_in_use() -> None:
    """Given this interpreter, when BACKEND is read, then it names the module that answers."""
    if pyrmathorbit.BACKEND == "ctypes":
        assert "pyrmathorbit._native_pyo3" not in sys.modules
    else:
        assert pyrmathorbit.BACKEND == "pyrmathorbit._native_pyo3"
        assert pyrmathorbit.stumpff_c2 is sys.modules["pyrmathorbit._native_pyo3"].stumpff_c2
        assert pyrmathorbit.OrbitError is sys.modules["pyrmathorbit._native_pyo3"].OrbitError
