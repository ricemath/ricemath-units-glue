# Copyright (c) 2026 Kevin J. Rice
"""Convert a value together with its standard deviation (ctypes layer over the C library)."""

import ctypes as ct
from collections.abc import Callable
from dataclasses import dataclass
from functools import wraps
from typing import Protocol, cast

from . import _functions
from . import _native as native
from ._errors import check


class _HasMeasure(Protocol):
    """Anything with `nominal` and `std_dev`."""

    nominal: float
    std_dev: float


@dataclass(frozen=True)
class Measured:
    """A value with its standard deviation, in the unit of the value."""

    nominal: float
    std_dev: float


class _Out(ct.Structure):
    _fields_ = [("value", ct.c_double), ("std_dev", ct.c_double)]


def _call(name: str, arguments: list[object], kinds: list[object]) -> Measured:
    function = getattr(native.LIB, "rm_unitsglue_" + name)
    function.argtypes = [*kinds, ct.POINTER(_Out), ct.POINTER(native.Detail)]
    out, detail = _Out(), native.Detail()
    check(function(*arguments, ct.byref(out), ct.byref(detail)), detail)
    return Measured(out.value, out.std_dev)


def convert_text_measured(value: _HasMeasure, from_: str, to: str) -> Measured:
    """Convert an object with `nominal` and `std_dev` between two unit expressions."""
    a, b = from_.encode(), to.encode()
    kinds = [ct.c_double, ct.c_double, ct.c_char_p, ct.c_size_t, ct.c_char_p, ct.c_size_t]
    arguments = [value.nominal, value.std_dev, a, len(a), b, len(b)]
    return _call("convert_text_u", arguments, kinds)


def convert_measured(value: _HasMeasure, from_: object, to: object) -> Measured:
    """Convert an object with `nominal` and `std_dev` between two units."""
    unit = native.PROTOTYPES[0][1][0]
    arguments = [
        value.nominal,
        value.std_dev,
        ct.byref(cast(ct.Structure, _functions.encode(from_, unit._type_))),
        ct.byref(cast(ct.Structure, _functions.encode(to, unit._type_))),
    ]
    return _call("convert_u", arguments, [ct.c_double, ct.c_double, unit, unit])


def accept_measured(
    plain: Callable[..., object], measured: Callable[..., Measured]
) -> Callable[..., object]:
    """Return `plain`, extended to take an object with `nominal` and `std_dev` as the value."""

    @wraps(plain)
    def call(value: _HasMeasure, from_: object, to: object) -> object:
        if hasattr(value, "nominal") and hasattr(value, "std_dev"):
            return measured(value, from_, to)
        return plain(value, from_, to)

    return call
