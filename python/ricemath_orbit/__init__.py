"""Pure Python ctypes bindings for ricemath-orbit."""

from ._functions import EXPORTS, __all__ as __all__
from ._native import LIB

__version__ = LIB.rm_orbit_version().decode()
globals().update(EXPORTS)
