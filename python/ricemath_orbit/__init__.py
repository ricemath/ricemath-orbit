"""Pure Python ctypes bindings for ricemath-orbit."""

from ._errors import ERRORS, OrbitError
from ._functions import FUNCTIONS, RESULTS, Direction
from ._native import LIB, LibraryNotFoundError

__version__ = LIB.rm_orbit_version().decode()
__all__ = list(FUNCTIONS) + list(RESULTS) + ["Direction", "OrbitError", "LibraryNotFoundError"]
__all__ += [error.__name__ for error in ERRORS.values()]
globals().update(FUNCTIONS | RESULTS | {error.__name__: error for error in ERRORS.values()})
