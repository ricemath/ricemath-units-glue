"""Standard-library ctypes bindings over the ricemath units C library."""

from . import _errors, _functions
from ._native import LIB, LibraryNotFoundError

__version__ = LIB.rm_unitsglue_version().decode()
__all__ = ["LibraryNotFoundError", "UnitsGlueError", "ErrorKind", "Rational", "Unit", "Conversion"]
__all__ += [cls.__name__ for cls in _errors.ERRORS.values()]
__all__ += [name + suffix for name, _ in _functions.FUNCTIONS for suffix in ("", "_f32")]
globals().update({name: getattr(_errors, name) for name in __all__[1:3]})
globals().update({cls.__name__: cls for cls in _errors.ERRORS.values()})
globals().update({name: getattr(_functions, name) for name in __all__[3:6] + __all__[16:]})
