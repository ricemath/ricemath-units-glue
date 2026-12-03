# Copyright (c) 2026 Kevin J. Rice
"""Standard-library ctypes bindings over the ricemath units C library."""

from . import _errors, _functions
from ._native import LIB, LibraryNotFoundError

__version__ = LIB.rm_unitsglue_version().decode()
__all__ = ["LibraryNotFoundError"]
for _exports in (_errors.EXPORTS, _functions.EXPORTS):
    globals().update(_exports)
    __all__ += list(_exports)
__all__.sort()
