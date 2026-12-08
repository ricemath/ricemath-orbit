"""Given `pyrmorbit._native_pyo3` cannot be imported, `import pyrmorbit` uses the ctypes layer."""

import importlib
import importlib.abc
import sys
from types import ModuleType

import pyrmorbit


class Block(importlib.abc.MetaPathFinder):
    """Refuse the pyo3 module, as on a platform with no compiled module."""

    def find_spec(self, name: str, path: object = None, target: object = None) -> None:
        """Raise ImportError for pyrmorbit._native_pyo3; let every other import through."""
        if name == "pyrmorbit._native_pyo3":
            raise ImportError("blocked by test_import_fallback")


def blocked_import() -> ModuleType:
    """Import a fresh pyrmorbit with the pyo3 module blocked, then restore the old modules."""
    saved = {n: m for n, m in sys.modules.items() if n.split(".")[0] == "pyrmorbit"}
    for name in saved:
        del sys.modules[name]
    sys.meta_path.insert(0, Block())
    try:
        return importlib.import_module("pyrmorbit")
    finally:
        del sys.meta_path[0]
        for name in [n for n in sys.modules if n.split(".")[0] == "pyrmorbit"]:
            del sys.modules[name]
        sys.modules.update(saved)


def test_fallback_uses_ctypes_with_same_names() -> None:
    """Given no pyo3 module, when pyrmorbit is imported, then ctypes answers with the same names."""
    fallback = blocked_import()
    assert fallback.BACKEND == "ctypes"
    assert fallback.stumpff_c2.__module__ == "pyrmorbit._functions"
    assert fallback.OrbitError.__module__ == "pyrmorbit"
    assert fallback.__all__ == pyrmorbit.__all__
    for name in pyrmorbit.__all__:
        assert callable(getattr(fallback, name)) == callable(getattr(pyrmorbit, name)), name


def test_backend_names_the_module_in_use() -> None:
    """Given this interpreter, when BACKEND is read, then it names the module that answers."""
    if pyrmorbit.BACKEND == "ctypes":
        assert "pyrmorbit._native_pyo3" not in sys.modules
    else:
        assert pyrmorbit.BACKEND == "pyrmorbit._native_pyo3"
        assert pyrmorbit.stumpff_c2 is sys.modules["pyrmorbit._native_pyo3"].stumpff_c2
        assert pyrmorbit.OrbitError is sys.modules["pyrmorbit._native_pyo3"].OrbitError
