# Copyright (c) 2026 Kevin J. Rice
"""Standard-library ctypes bindings over the ricemath units C library."""

from . import _errors, _functions
from ._native import LIB, LibraryNotFoundError

__version__ = LIB.rm_unitsglue_version().decode()
_exports = {"LibraryNotFoundError": LibraryNotFoundError} | _errors.EXPORTS | _functions.EXPORTS
__all__ = ["AffineInCompoundError", "DimensionMismatchError", "ErrorKind", "InvalidInputError"]
__all__ += ["LibraryNotFoundError", "NoValueError", "NullPointerError", "PanicError"]
__all__ += ["PrefixNotAllowedError", "UnitSyntaxError", "UnitsGlueError", "UnknownErrorError"]
__all__ += ["UnknownUnitError", "conversion", "conversion_f32", "convert", "convert_exact"]
__all__ += ["convert_exact_f32", "convert_f32", "factor_value", "factor_value_f32", "power"]
__all__ += ["power_f32", "product", "product_f32", "quotient", "quotient_f32", "root"]
__all__ += ["root_f32"]


def __getattr__(name: str) -> object:
    """Resolve the public operations and value types from their shared tables."""
    if name in _exports:
        return _exports[name]
    raise AttributeError(name)
