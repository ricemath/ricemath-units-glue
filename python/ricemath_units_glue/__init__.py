# Copyright (c) 2026 Kevin J. Rice
"""Standard-library ctypes bindings over the ricemath units C library."""

from . import _errors, _functions
from ._native import LIB, LibraryNotFoundError

__version__ = LIB.rm_unitsglue_version().decode()
_exports = {"LibraryNotFoundError": LibraryNotFoundError, **_errors.EXPORTS, **_functions.EXPORTS}
globals().update(_exports)
__all__ = sorted(_exports)
