"""Pure Python ctypes bindings for ricemath-orbit."""

from ._errors import ERRORS, OrbitError
from ._functions import FUNCTIONS, RESULTS, Direction
from ._native import LIB, LibraryNotFoundError

__version__ = LIB.rm_orbit_version().decode()
EXPORTS = FUNCTIONS | RESULTS | {error.__name__: error for error in ERRORS.values()}
EXPORTS.update(
    Direction=Direction, OrbitError=OrbitError, LibraryNotFoundError=LibraryNotFoundError
)
__all__ = tuple(EXPORTS)
globals().update(EXPORTS)
