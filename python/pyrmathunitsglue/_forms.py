# Copyright (c) 2026 Kevin J. Rice
"""Pick the number form of `convert` and `convert_text` from the type of the value.

`float` gives the plain form. `int` and `fractions.Fraction` give the integer and ratio forms of
the C library (the result is rounded to a `float`). `numpy.float32` gives the `f32` form and the
result is a `numpy.float32`; numpy is not imported here, only looked up when the user has loaded it.
`bool` is refused. The C library loads only when an `int` or a `Fraction` arrives.
"""

import ctypes as ct
import importlib
import sys
from collections.abc import Callable
from fractions import Fraction
from functools import wraps
from typing import Any, cast

_INT64 = 1 << 63


def _f32_type() -> type | None:
    """Return `numpy.float32` when the user has imported numpy, else None."""
    numpy = sys.modules.get("numpy")
    return cast("type | None", getattr(numpy, "float32", None))


def _layer(name: str) -> object:
    """Load a ctypes-layer module; the C library loads only on the first exact call."""
    return importlib.import_module("." + name, __package__)


def _exact_call(name: str, value: int | Fraction, arguments: list[Any], kinds: list[Any]) -> float:
    """Call the C `_ratio` (Fraction) or `_i64` (int) form and return the rounded `float`."""
    native, errors = cast("Any", _layer("_native")), cast("Any", _layer("_errors"))
    parts = (value.numerator, value.denominator) if isinstance(value, Fraction) else (value,)
    if not all(-_INT64 <= part < _INT64 for part in parts):
        message = f"{name}: the value does not fit in a 64-bit integer"
        raise OverflowError(message)
    if isinstance(value, Fraction):
        kind = type(
            "Ratio",
            (ct.Structure,),
            {"_fields_": [("num", ct.c_int64), ("den", ct.c_int64)]},
        )
        number, suffix = kind(*parts), "_ratio"
    else:
        kind, number, suffix = ct.c_int64, value, "_i64"
    function = getattr(native.LIB, "rm_unitsglue_" + name + suffix)
    function.restype = ct.c_int32
    function.argtypes = [
        kind,
        *kinds,
        ct.POINTER(ct.c_double),
        ct.POINTER(native.Detail),
    ]
    out, detail = ct.c_double(), native.Detail()
    code = function(number, *arguments, ct.byref(out), ct.byref(detail))
    try:
        errors.check(code, detail)
    except errors.UnitsGlueError as error:
        package = sys.modules[__name__.rpartition(".")[0]]
        error_type = getattr(package, type(error).__name__)
        if isinstance(error, error_type):
            raise
        translated = error_type(str(error))
        vars(translated).update(vars(error))
        translated.kind = package.ErrorKind(error.kind)
        raise translated from None
    return out.value


def _units(from_: object, to: object) -> tuple[list[Any], list[Any]]:
    """Return the C arguments and their types for two `Unit` records."""
    native, functions = (
        cast("Any", _layer("_native")),
        cast("Any", _layer("_functions")),
    )
    unit = native.PROTOTYPES[0][1][0]
    arguments = [
        ct.byref(cast("ct.Structure", functions.encode(from_, unit._type_))),
        ct.byref(cast("ct.Structure", functions.encode(to, unit._type_))),
    ]
    return arguments, [unit, unit]


def _texts(from_: object, to: object) -> tuple[list[Any], list[Any]]:
    """Return the C arguments and their types for two unit texts."""
    a, b = cast("str", from_).encode(), cast("str", to).encode()
    return [a, len(a), b, len(b)], [ct.c_char_p, ct.c_size_t, ct.c_char_p, ct.c_size_t]


def accept_forms(
    plain: Callable[..., object], f32: Callable[..., object], name: str
) -> Callable[..., object]:
    """Return `plain`, extended to take `int`, `Fraction` and `numpy.float32` as the value."""
    prepare = _texts if name.endswith("text") else _units

    @wraps(plain)
    def call(value: object, from_: object, to: object) -> object:
        if isinstance(value, bool):
            message = f"{name}: a bool is not a number here"
            raise TypeError(message)
        single = _f32_type()
        if single is not None and isinstance(value, single):
            return single(f32(cast("float", value), from_, to))
        if isinstance(value, int | Fraction):
            arguments, kinds = prepare(from_, to)
            return _exact_call(name, value, arguments, kinds)
        return plain(value, from_, to)

    return call
