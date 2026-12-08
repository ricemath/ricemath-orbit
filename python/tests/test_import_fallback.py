"""Given `pyrmorbit._native_pyo3` cannot be imported, `import pyrmorbit` uses the ctypes layer."""

import json
import os
import subprocess
import sys

import pyrmorbit

# A meta path finder that refuses the pyo3 module, as on a platform with no compiled module.
BLOCK = """
import importlib.abc, json, sys
class Block(importlib.abc.MetaPathFinder):
    def find_spec(self, name, path=None, target=None):
        if name == "pyrmorbit._native_pyo3":
            raise ImportError("blocked by test_import_fallback")
sys.meta_path.insert(0, Block())
import pyrmorbit
print(json.dumps([pyrmorbit.BACKEND, pyrmorbit.__all__,
    sorted(n for n in pyrmorbit.__all__ if callable(getattr(pyrmorbit, n))),
    pyrmorbit.stumpff_c2.__module__, pyrmorbit.OrbitError.__module__]))
"""


def blocked_import() -> list:
    """Import pyrmorbit in a child interpreter in which the pyo3 module cannot be imported."""
    child = subprocess.run(
        [sys.executable, "-c", BLOCK], capture_output=True, text=True, env=os.environ, check=True
    )
    return json.loads(child.stdout)


def test_fallback_uses_ctypes_with_same_names() -> None:
    """Given no pyo3 module, when pyrmorbit is imported, then ctypes answers with the same names."""
    backend, names, callables, function_module, error_module = blocked_import()
    assert backend == "ctypes"
    assert function_module == "pyrmorbit._functions"
    assert error_module == "pyrmorbit"
    assert names == pyrmorbit.__all__
    assert callables == sorted(n for n in pyrmorbit.__all__ if callable(getattr(pyrmorbit, n)))


def test_backend_names_the_module_in_use() -> None:
    """Given this interpreter, when BACKEND is read, then it names the module that answers."""
    if pyrmorbit.BACKEND == "ctypes":
        assert "pyrmorbit._native_pyo3" not in sys.modules
    else:
        assert pyrmorbit.BACKEND == "pyrmorbit._native_pyo3"
        assert pyrmorbit.stumpff_c2 is sys.modules["pyrmorbit._native_pyo3"].stumpff_c2
        assert pyrmorbit.OrbitError is sys.modules["pyrmorbit._native_pyo3"].OrbitError
