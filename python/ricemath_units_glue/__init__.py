# Copyright (c) 2026 Kevin J. Rice
"""Standard-library ctypes bindings over the ricemath units C library."""

from . import _errors, _functions
from ._native import LIB, LibraryNotFoundError

__version__ = LIB.rm_unitsglue_version().decode()
_exports = {"LibraryNotFoundError": LibraryNotFoundError}
_exports.update({n: getattr(_errors, n) for n in ("UnitsGlueError", "ErrorKind")})
_exports.update({cls.__name__: cls for cls in _errors.ERRORS.values()})
_exports.update({n: getattr(_functions, n) for n in ("Rational", "Unit", "Conversion")})
_exports.update(
    {
        name + suffix: getattr(_functions, name + suffix)
        for name, _ in _functions.FUNCTIONS
        for suffix in ("", "_f32")
    },
)
__all__ = list(_exports)
__all__.sort()
globals().update(_exports)
